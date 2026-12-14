use std::error::Error as StdError;
use std::sync::Arc;
use std::time::Duration;

use blaze_proto::{
    BlazeDialect, BlazeFrame, Fire1Dialect, Fire1Frame, Fire2Dialect, Fire2Frame, MsgType,
    TdfStruct, WireError,
};
use bytes::{Bytes, BytesMut};
use parking_lot::Mutex;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio_util::codec::{Decoder, Encoder};

use super::*;

fn assert_send<T: Send>() {}
fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn types_are_send_and_sync() {
    assert_send_sync::<BlazeListener<Fire1Dialect>>();
    assert_send_sync::<BlazeListener<Fire2Dialect>>();
    assert_send::<BlazeHandshake<Fire1Dialect>>();
    assert_send::<BlazeHandshake<Fire2Dialect>>();
    assert_send_sync::<BlazeSession<Fire1Dialect>>();
    assert_send_sync::<BlazeSession<Fire2Dialect>>();
    assert_send_sync::<Arc<(Mutex<u64>, BlazeSession<Fire1Dialect>)>>();
    assert_send_sync::<BlazeError>();
}

async fn send_client_frame<D: BlazeDialect, S: AsyncWrite + Unpin>(
    client: &mut S,
    codec: &mut DialectCodec<D>,
    frame: D::Frame,
) {
    let mut buf = BytesMut::new();
    codec.encode(frame, &mut buf).unwrap();
    client.write_all(&buf).await.unwrap();
    client.flush().await.unwrap();
}

async fn recv_client_frames<D: BlazeDialect, S: AsyncRead + Unpin>(
    client: &mut S,
    codec: &mut DialectCodec<D>,
    rbuf: &mut BytesMut,
    count: usize,
) -> Vec<D::Frame> {
    let mut out = Vec::with_capacity(count);
    while out.len() < count {
        while let Some(f) = codec.decode(rbuf).unwrap() {
            out.push(f);
        }
        if out.len() < count {
            let n = client.read_buf(rbuf).await.unwrap();
            assert!(
                n > 0,
                "unexpected EOF waiting for {count} frames, got {}",
                out.len()
            );
        }
    }
    out
}

#[tokio::test]
async fn fire1_plaintext_accept_handshake_pong_and_send_many() {
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let listener = BlazeListener::<Fire1Dialect>::bind("127.0.0.1:0", BlazeServerConfig::default())
        .await
        .unwrap()
        .with_shutdown(shutdown_rx);
    let addr = listener.local_addr().unwrap();

    let server_task = tokio::spawn(async move {
        let mut sessions_handled = 0usize;
        while let Some(hs) = listener.accept().await.unwrap() {
            assert!(!hs.is_tls());
            sessions_handled += 1;
            tokio::spawn(async move {
                let session = hs.handshake().await.unwrap();
                assert!(!session.is_tls());
                assert!(session.tls_info().is_none());

                while let Some(frame) = session.recv().await.unwrap() {
                    match frame.msg_type() {
                        MsgType::Ping => session.pong(&frame).await.unwrap(),
                        MsgType::Message => {
                            let reply = frame
                                .reply(&TdfStruct::new().with_i64("STIM", 4242))
                                .unwrap();
                            let notif = <Fire1Frame as BlazeFrame>::notification(
                                0x7802,
                                1,
                                &TdfStruct::new().with_str("NOTE", "hi"),
                            )
                            .unwrap();
                            session.send_many([reply, notif]).await.unwrap();
                        }
                        _ => {}
                    }
                }
            });
        }
        sessions_handled
    });

    let mut client = TcpStream::connect(addr).await.unwrap();
    let mut codec = DialectCodec::<Fire1Dialect>::default();
    let mut rbuf = BytesMut::new();

    // Explicit Ping -> session.pong(&frame)
    let ping = Fire1Frame {
        msg_type: MsgType::Ping,
        user_index: 3,
        ..Fire1Frame::request(0, 0, 11, Bytes::new())
    };
    send_client_frame(&mut client, &mut codec, ping).await;
    let pong = recv_client_frames(&mut client, &mut codec, &mut rbuf, 1)
        .await
        .pop()
        .unwrap();
    assert_eq!(pong.msg_type, MsgType::PingReply);
    assert_eq!(pong.msg_num, 11);
    assert_eq!(pong.user_index, 3);

    // RPC -> atomic send_many([reply, notif])
    send_client_frame(
        &mut client,
        &mut codec,
        Fire1Frame::request(0x0009, 0x0002, 12, Bytes::new()),
    )
    .await;
    let frames = recv_client_frames(&mut client, &mut codec, &mut rbuf, 2).await;
    assert_eq!(frames[0].msg_type, MsgType::Reply);
    assert_eq!(frames[0].msg_num, 12);
    assert_eq!(frames[0].decode_body().unwrap().get_i64("STIM"), Some(4242));
    assert_eq!(frames[1].msg_type, MsgType::Notification);
    assert_eq!(frames[1].component_id, 0x7802);

    drop(client);
    let _ = shutdown_tx.send(true);
    let handled = server_task.await.unwrap();
    assert_eq!(handled, 1);
}

#[tokio::test]
async fn fire2_arc_session_concurrent_send_and_cancel_safe_recv() {
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let listener =
        BlazeListener::<Fire2Dialect>::bind("127.0.0.1:0", BlazeServerConfig::blaze_14_2(None))
            .await
            .unwrap()
            .with_shutdown(shutdown_rx);
    let addr = listener.local_addr().unwrap();

    let (push_trigger_tx, mut push_trigger_rx) = mpsc::channel::<()>(4);
    let (cancel_done_tx, mut cancel_done_rx) = mpsc::channel::<()>(4);

    let server_task = tokio::spawn(async move {
        let hs = listener.accept().await.unwrap().unwrap();
        let session = hs.handshake().await.unwrap();
        // User-opted Arc<(Mutex<State>, BlazeSession<D>)> pattern!
        let shared = Arc::new((Mutex::new(0u64), session));

        // Concurrent pusher task using &session directly while the main task awaits recv().
        let pusher = Arc::clone(&shared);
        let push_task = tokio::spawn(async move {
            for seq in 1..=3i64 {
                let _ = push_trigger_rx.recv().await;
                *pusher.0.lock() += 1;
                let notif = <Fire2Frame as BlazeFrame>::notification(
                    0x7802,
                    1,
                    &TdfStruct::new().with_i64("SEQ", seq),
                )
                .unwrap();
                pusher.1.send(notif).await.unwrap();
                let _ = cancel_done_tx.send(()).await;
            }
        });

        let (select_tx, mut select_rx) = mpsc::channel::<i64>(4);
        // Trigger a select! wakeup while recv() is mid-frame to prove cancel-safety.
        let select_tx_clone = select_tx.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            let _ = select_tx_clone.send(999).await;
        });

        let mut received_reqs = 0usize;
        loop {
            tokio::select! {
                Some(marker) = select_rx.recv() => {
                    // Send a notification on the other select! branch after cancelling recv().
                    let notif = <Fire2Frame as BlazeFrame>::notification(
                        0x7802,
                        2,
                        &TdfStruct::new().with_i64("MARK", marker),
                    )
                    .unwrap();
                    shared.1.send(notif).await.unwrap();
                }
                res = shared.1.recv() => {
                    match res.unwrap() {
                        Some(frame) if frame.msg_type() == MsgType::Ping => {
                            shared.1.pong(&frame).await.unwrap();
                        }
                        Some(frame) => {
                            received_reqs += 1;
                            let count = *shared.0.lock() as i64;
                            let reply = frame
                                .reply(&TdfStruct::new().with_i64("PUSH", count))
                                .unwrap();
                            shared.1.send(reply).await.unwrap();
                        }
                        None => break,
                    }
                }
            }
        }
        push_task.await.unwrap();
        assert_eq!(received_reqs, 1);
    });

    let mut client = TcpStream::connect(addr).await.unwrap();
    let mut codec = DialectCodec::<Fire2Dialect>::default();
    let mut rbuf = BytesMut::new();

    // Send ONLY the first 8 bytes of a Fire2 request frame so server's recv() buffers them,
    // then gets cancelled by the select_rx branch and concurrently receives pushed notifications!
    let req = Fire2Frame::request(0x0009, 0x0002, 77, Bytes::from_static(b"hello-fire2"));
    let mut encoded = BytesMut::new();
    codec.encode(req, &mut encoded).unwrap();
    client.write_all(&encoded[..8]).await.unwrap();
    client.flush().await.unwrap();

    // Trigger 3 concurrent pushes from the sibling Arc task while recv() is active.
    for _ in 0..3 {
        push_trigger_tx.send(()).await.unwrap();
        cancel_done_rx.recv().await.unwrap();
    }

    // Receive the 3 pushed notifications + the select!-branch notification (4 total).
    let notifs = recv_client_frames(&mut client, &mut codec, &mut rbuf, 4).await;
    let mut seqs: Vec<i64> = notifs
        .iter()
        .filter_map(|f| f.decode_body().unwrap().get_i64("SEQ"))
        .collect();
    seqs.sort();
    assert_eq!(seqs, vec![1, 2, 3]);
    assert!(
        notifs
            .iter()
            .any(|f| f.decode_body().unwrap().get_i64("MARK") == Some(999))
    );

    // Now send the remaining bytes of the fragmented Fire2 request: zero bytes were lost on cancel!
    client.write_all(&encoded[8..]).await.unwrap();
    client.flush().await.unwrap();
    let reply = recv_client_frames(&mut client, &mut codec, &mut rbuf, 1)
        .await
        .pop()
        .unwrap();
    assert_eq!(reply.msg_type, MsgType::Reply);
    assert_eq!(reply.msg_num, 77);
    assert_eq!(reply.decode_body().unwrap().get_i64("PUSH"), Some(3));

    drop(client);
    let _ = shutdown_tx.send(true);
    server_task.await.unwrap();
}

#[tokio::test]
async fn ssl3_and_tls12_handshakes_large_frames_and_structured_errors() {
    use legacy_tls::pki_types::ServerName;
    use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
    use legacy_tls::tokio::TlsConnector;
    use legacy_tls::{ClientConfig, ClientConnection, ProtocolVersion, cipher_suite, version};

    let mut params = SelfSignedParams::for_hostnames(["core.example.invalid"]);
    params.key_size = RsaKeySize::Bits1024;
    let cert = Arc::new(params.generate().unwrap().into_certified_key().unwrap());

    // 1. Fire1 over SSL 3.0: large multi-record frame + explicit pong + legacy unclean EOF.
    let (tx, rx) = watch::channel(false);
    let listener = BlazeListener::<Fire1Dialect>::bind(
        "127.0.0.1:0",
        BlazeServerConfig::blaze_3_15(Some(crate::tls::ssl3_old_protossl_acceptor(Arc::clone(
            &cert,
        )))),
    )
    .await
    .unwrap()
    .with_shutdown(rx);
    let addr = listener.local_addr().unwrap();

    let ssl3_srv = tokio::spawn(async move {
        let hs = listener.accept().await.unwrap().unwrap();
        assert!(hs.is_tls());
        let session = hs.handshake().await.unwrap();
        assert!(session.is_tls());
        assert_eq!(
            session.tls_info().and_then(|i| i.protocol_version),
            Some(ProtocolVersion::SSLv3)
        );

        while let Some(frame) = session.recv().await.unwrap() {
            match frame.msg_type() {
                MsgType::Ping => session.pong(&frame).await.unwrap(),
                MsgType::Message => {
                    // Echo back a large (> 32 KiB) payload spanning multiple 16 KiB TLS records.
                    let reply = frame.reply_raw(Bytes::from(vec![0x5a; 40_000]));
                    session.send(reply).await.unwrap();
                }
                _ => {}
            }
        }
    });

    let ssl3_connector = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_RC4_128_SHA])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut client = ssl3_connector.connect_anonymous(tcp).await.unwrap();
    let mut codec = DialectCodec::<Fire1Dialect>::default();
    let mut rbuf = BytesMut::new();

    send_client_frame(
        &mut client,
        &mut codec,
        Fire1Frame::request(0x0009, 0x0002, 5, Bytes::from(vec![0xab; 24_000])),
    )
    .await;
    let reply = recv_client_frames(&mut client, &mut codec, &mut rbuf, 1)
        .await
        .pop()
        .unwrap();
    assert_eq!(reply.msg_type, MsgType::Reply);
    assert_eq!(reply.msg_num, 5);
    assert_eq!(reply.payload.len(), 40_000);
    assert!(reply.payload.iter().all(|&b| b == 0x5a));

    // Legacy unclean EOF (drop without close_notify) must yield clean Ok(None).
    drop(client);
    let _ = tx.send(true);
    ssl3_srv.await.unwrap();

    // 2. Fire2 over TLS 1.2: structured errors for cert rejection, handshake close, timeout,
    //    truncated TLS record, clean close(), and normal exchange.
    let mut cfg = BlazeServerConfig::blaze_14_2(Some(crate::tls::tls10_12_aes_cbc_acceptor(cert)));
    cfg.handshake_timeout = Duration::from_millis(120);
    let listener = BlazeListener::<Fire2Dialect>::bind("127.0.0.1:0", cfg)
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();

    // 2a. Client rejects certificate after ServerHelloDone -> ClientRejectedCertificate
    let accept_task = tokio::spawn(async move {
        let mut rej_cli = ClientConnection::new_anonymous(Arc::new(
            ClientConfig::builder_with_protocol_versions(&[&version::TLS12])
                .unwrap()
                .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256])
                .unwrap()
                .with_dangerous_no_certificate_verification(),
        ))
        .unwrap();
        let mut ch_bytes = Vec::new();
        while rej_cli.wants_write() {
            rej_cli.write_tls(&mut ch_bytes).unwrap();
        }
        let mut rej_tcp = TcpStream::connect(addr).await.unwrap();
        rej_tcp.write_all(&ch_bytes).await.unwrap();
        rej_tcp.flush().await.unwrap();
        let mut sh_buf = [0u8; 256];
        let _ = rej_tcp.read(&mut sh_buf).await.unwrap();
        drop(rej_tcp);
    });
    let hs = listener.accept().await.unwrap().unwrap();
    let err = hs.handshake().await.unwrap_err();
    accept_task.await.unwrap();
    assert!(matches!(
        err,
        BlazeError::Handshake(HandshakeError::ClientRejectedCertificate { .. })
    ));
    assert!(err.peer().is_some());
    assert!(err.source().is_some());

    // 2b. Peer closes before sending ClientHello -> HandshakeError::Closed
    let c = TcpStream::connect(addr).await.unwrap();
    let hs = listener.accept().await.unwrap().unwrap();
    drop(c);
    let err = hs.handshake().await.unwrap_err();
    assert!(matches!(
        err,
        BlazeError::Handshake(HandshakeError::Closed { .. })
    ));

    // 2c. Peer stalls without sending ClientHello -> TimeoutError::Handshake
    let _stalled = TcpStream::connect(addr).await.unwrap();
    let hs = listener.accept().await.unwrap().unwrap();
    let err = hs.handshake().await.unwrap_err();
    assert!(matches!(
        err,
        BlazeError::Timeout(TimeoutError::Handshake { .. })
    ));
    drop(_stalled);

    // 2d. Established TLS 1.2 session receives truncated TLS record -> TruncatedTlsRecord
    let tls12_connector = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(&[&version::TLS12])
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let cli_task = tokio::spawn({
        let conn = tls12_connector.clone();
        async move {
            let tcp = TcpStream::connect(addr).await.unwrap();
            let tls = conn
                .connect(ServerName::try_from("core.example.invalid").unwrap(), tcp)
                .await
                .unwrap();
            let (mut raw_tcp, _) = tls.into_inner();
            raw_tcp
                .write_all(&[0x17, 0x03, 0x03, 0x00, 0x20, 0xaa, 0xbb])
                .await
                .unwrap();
            raw_tcp.flush().await.unwrap();
            drop(raw_tcp);
        }
    });
    let hs = listener.accept().await.unwrap().unwrap();
    let session = hs.handshake().await.unwrap();
    assert_eq!(
        session.tls_info().and_then(|i| i.server_name.as_deref()),
        Some("core.example.invalid")
    );
    let err = session.recv().await.unwrap_err();
    cli_task.await.unwrap();
    assert!(matches!(
        err,
        BlazeError::Protocol(ProtocolError::TruncatedTlsRecord { .. })
    ));

    // 2e. Clean TLS 1.2 session + close() rejects subsequent sends with BlazeError::Closed.
    let cli_task = tokio::spawn(async move {
        let tcp = TcpStream::connect(addr).await.unwrap();
        let mut client = tls12_connector
            .connect(ServerName::try_from("core.example.invalid").unwrap(), tcp)
            .await
            .unwrap();
        let mut codec = DialectCodec::<Fire2Dialect>::default();
        let mut rbuf = BytesMut::new();
        send_client_frame(
            &mut client,
            &mut codec,
            Fire2Frame::request(0x0009, 0x0002, 9, Bytes::new()),
        )
        .await;
        let reply = recv_client_frames(&mut client, &mut codec, &mut rbuf, 1)
            .await
            .pop()
            .unwrap();
        assert_eq!(reply.msg_type, MsgType::Reply);
        assert_eq!(reply.msg_num, 9);
        client.shutdown().await.unwrap();
    });
    let hs = listener.accept().await.unwrap().unwrap();
    let session = hs.handshake().await.unwrap();
    let req = session.recv().await.unwrap().unwrap();
    session.send(req.empty_reply()).await.unwrap();
    assert!(session.recv().await.unwrap().is_none());
    session.close().await.unwrap();
    let closed_err = session.send(req.empty_reply()).await.unwrap_err();
    assert!(matches!(closed_err, BlazeError::Closed { .. }));
    cli_task.await.unwrap();
}

#[tokio::test]
async fn structured_errors_for_timeouts_and_framing() {
    let cfg = BlazeServerConfig {
        max_frame_bytes: 64,
        inactivity_timeout: Duration::from_millis(80),
        ..BlazeServerConfig::default()
    };
    let listener = BlazeListener::<Fire1Dialect>::bind("127.0.0.1:0", cfg)
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();

    // 1. ProtocolError::FrameEncode when outbound payload exceeds max_frame_bytes (64).
    let c1 = TcpStream::connect(addr).await.unwrap();
    let s1 = listener
        .accept()
        .await
        .unwrap()
        .unwrap()
        .handshake()
        .await
        .unwrap();
    let oversized = Fire1Frame::notification_raw(1, 1, Bytes::from(vec![0u8; 128]));
    let enc_err = s1.send(oversized).await.unwrap_err();
    assert!(matches!(
        enc_err,
        BlazeError::Protocol(ProtocolError::FrameEncode {
            source: WireError::FrameTooLarge { .. },
            ..
        })
    ));

    // 2. TimeoutError::Inactivity when client stays silent past 80ms.
    let idle_err = s1.recv().await.unwrap_err();
    assert!(matches!(
        idle_err,
        BlazeError::Timeout(TimeoutError::Inactivity { .. })
    ));
    drop(s1);
    drop(c1);

    // 3. ProtocolError::IncompleteFrame when client sends partial Fire1 header and disconnects.
    let mut c2 = TcpStream::connect(addr).await.unwrap();
    let s2 = listener
        .accept()
        .await
        .unwrap()
        .unwrap()
        .handshake()
        .await
        .unwrap();
    c2.write_all(&[0x00, 0x10, 0x00, 0x09, 0x00]).await.unwrap();
    drop(c2);
    let inc_err = s2.recv().await.unwrap_err();
    assert!(matches!(
        inc_err,
        BlazeError::Protocol(ProtocolError::IncompleteFrame {
            buffered_bytes: 5,
            ..
        })
    ));
    drop(s2);

    // 4. ProtocolError::FrameDecode when inbound Fire1 frame declares payload > max_frame_bytes (64).
    let mut c3 = TcpStream::connect(addr).await.unwrap();
    let s3 = listener
        .accept()
        .await
        .unwrap()
        .unwrap()
        .handshake()
        .await
        .unwrap();
    // 12-byte Fire1 header declaring payload length 512 (> 64).
    c3.write_all(&[
        0x02, 0x00, 0x00, 0x09, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
    ])
    .await
    .unwrap();
    c3.flush().await.unwrap();
    let dec_err = s3.recv().await.unwrap_err();
    assert!(matches!(
        dec_err,
        BlazeError::Protocol(ProtocolError::FrameDecode {
            source: WireError::FrameTooLarge { .. },
            ..
        })
    ));
}
