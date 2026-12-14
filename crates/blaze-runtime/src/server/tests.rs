use super::*;
use blaze_proto::{Fire1Dialect, Fire1Frame, Fire2Dialect, Fire2Frame, TdfStruct};
use bytes::Bytes;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

struct EchoHandler<D: BlazeDialect>(PhantomData<fn() -> D>);

impl<D: BlazeDialect> BlazeHandler<D> for EchoHandler<D> {
    type ConnState = Option<mpsc::UnboundedSender<D::Frame>>;

    fn on_connect(&self, _peer: SocketAddr) -> (Self::ConnState, NotifReceiver<D::Frame>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Some(tx), NotifReceiver::unbounded(rx))
    }

    async fn handle_frame(
        &self,
        state: &mut Self::ConnState,
        frame: D::Frame,
    ) -> DispatchOutput<D::Frame> {
        let reply = frame
            .reply(&TdfStruct::new().with_i64("STIM", 123456))
            .unwrap();
        if let Some(tx) = state.as_ref() {
            let _ = tx.send(D::Frame::notification_raw(
                0x7802,
                1,
                Bytes::from_static(b"ok"),
            ));
        }
        DispatchOutput::single(reply)
    }

    fn on_disconnect(&self, _state: Self::ConnState) {}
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
            client.read_buf(rbuf).await.unwrap();
        }
    }
    out
}

#[tokio::test]
async fn blaze_server_handles_fire1_ping_rpc_and_async_push() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = watch::channel(false);

    let server = BlazeServer::<Fire1Dialect>::new(BlazeServerConfig::default());
    let handler = Arc::new(EchoHandler::<Fire1Dialect>(PhantomData));
    let task = tokio::spawn(async move { server.serve(listener, handler, Some(rx)).await });

    let mut client = TcpStream::connect(addr).await.unwrap();
    let mut codec = DialectCodec::<Fire1Dialect>::default();
    let mut rbuf = BytesMut::new();

    // Ping -> PingReply
    let ping = Fire1Frame {
        msg_type: MsgType::Ping,
        ..Fire1Frame::request(0, 0, 1, Bytes::new())
    };
    send_client_frame(&mut client, &mut codec, ping).await;
    let pong = recv_client_frames(&mut client, &mut codec, &mut rbuf, 1)
        .await
        .pop()
        .unwrap();
    assert_eq!(pong.msg_type, MsgType::PingReply);
    assert_eq!(pong.msg_num, 1);

    // Request -> Reply + pushed notification
    send_client_frame(
        &mut client,
        &mut codec,
        Fire1Frame::request(0x0009, 0x0002, 2, Bytes::new()),
    )
    .await;
    let received = recv_client_frames(&mut client, &mut codec, &mut rbuf, 2).await;
    assert_eq!(received[0].msg_type, MsgType::Reply);
    assert_eq!(
        received[0].decode_body().unwrap().get_i64("STIM"),
        Some(123456)
    );
    assert_eq!(received[1].msg_type, MsgType::Notification);
    assert_eq!(received[1].component_id, 0x7802);

    let _ = tx.send(true);
    drop(client);
    let _ = task.await;
}

#[tokio::test]
async fn blaze_server_handles_fire2_ping_and_rpc() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = watch::channel(false);

    let server = BlazeServer::<Fire2Dialect>::new(BlazeServerConfig::blaze_14_2(None));
    assert_eq!(server.config().max_frame_bytes, 0x80000);
    let handler = Arc::new(EchoHandler::<Fire2Dialect>(PhantomData));
    let task = tokio::spawn(async move { server.serve(listener, handler, Some(rx)).await });

    let mut client = TcpStream::connect(addr).await.unwrap();
    let mut codec = DialectCodec::<Fire2Dialect>::default();
    let mut rbuf = BytesMut::new();

    // Wire-level Fire2 Ping (type 4) -> PingReply (type 5)
    send_client_frame(
        &mut client,
        &mut codec,
        Fire2Frame::ping(3).with_user_index(2),
    )
    .await;
    let pong = recv_client_frames(&mut client, &mut codec, &mut rbuf, 1)
        .await
        .pop()
        .unwrap();
    assert_eq!(pong.msg_type, MsgType::PingReply);
    assert_eq!(pong.msg_num, 3);
    assert_eq!(pong.user_index, 2);

    send_client_frame(
        &mut client,
        &mut codec,
        Fire2Frame::request(0x0009, 0x0002, 7, Bytes::new()),
    )
    .await;
    let received = recv_client_frames(&mut client, &mut codec, &mut rbuf, 2).await;
    assert_eq!(received[0].msg_type, MsgType::Reply);
    assert_eq!(received[0].msg_num, 7);
    assert_eq!(received[1].msg_type, MsgType::Notification);

    let _ = tx.send(true);
    drop(client);
    let _ = task.await;
}

#[tokio::test]
async fn blaze_server_handles_ssl3_and_tls12_connections() {
    use legacy_tls::pki_types::ServerName;
    use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
    use legacy_tls::tokio::TlsConnector;
    use legacy_tls::{ClientConfig, ClientConnection, ProtocolVersion, cipher_suite, version};

    let mut params = SelfSignedParams::for_hostnames(["core.example.invalid"]);
    params.key_size = RsaKeySize::Bits1024;
    let cert = Arc::new(params.generate().unwrap().into_certified_key().unwrap());

    // 1. Fire1 over SSL 3.0 (`ssl3_old_protossl_acceptor`)
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = watch::channel(false);
    let server = BlazeServer::<Fire1Dialect>::new(BlazeServerConfig::blaze_3_15(Some(
        crate::tls::ssl3_old_protossl_acceptor(Arc::clone(&cert)),
    )));
    let handler = Arc::new(EchoHandler::<Fire1Dialect>(PhantomData));
    let task = tokio::spawn(async move { server.serve(listener, handler, Some(rx)).await });

    let ssl3_connector = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_RC4_128_SHA])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut client = ssl3_connector.connect_anonymous(tcp).await.unwrap();
    assert_eq!(
        client.get_ref().1.protocol_version(),
        Some(ProtocolVersion::SSLv3)
    );
    let mut codec = DialectCodec::<Fire1Dialect>::default();
    let mut rbuf = BytesMut::new();
    send_client_frame(
        &mut client,
        &mut codec,
        Fire1Frame::request(0x0009, 0x0002, 5, Bytes::new()),
    )
    .await;
    let received = recv_client_frames(&mut client, &mut codec, &mut rbuf, 2).await;
    assert_eq!(received[0].msg_type, MsgType::Reply);
    assert_eq!(received[0].msg_num, 5);
    assert_eq!(received[1].msg_type, MsgType::Notification);

    // Drop without close_notify to verify server handles legacy unclean EOF gracefully
    // via `legacy-tls`'s `allow_unclean_eof = true`.
    drop(client);
    let _ = tx.send(true);
    let _ = task.await;

    // 2. Fire2 over TLS 1.2 (`tls10_12_aes_cbc_acceptor`), including post-ServerHelloDone
    //    cert rejection and mid-record wire truncation without stalling subsequent clients.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = watch::channel(false);
    let server = BlazeServer::<Fire2Dialect>::new(BlazeServerConfig::blaze_14_2(Some(
        crate::tls::tls10_12_aes_cbc_acceptor(cert),
    )));
    let handler = Arc::new(EchoHandler::<Fire2Dialect>(PhantomData));
    let task = tokio::spawn(async move { server.serve(listener, handler, Some(rx)).await });

    // 2a. Peer sends ClientHello, receives ServerHello..ServerHelloDone, then drops (cert rejection).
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

    // 2b. Established TLS 1.2 client injects a truncated TLS record before dropping.
    let tls12_connector = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(&[&version::TLS12])
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let tcp = TcpStream::connect(addr).await.unwrap();
    let trunc_client = tls12_connector
        .connect(ServerName::try_from("core.example.invalid").unwrap(), tcp)
        .await
        .unwrap();
    let (mut raw_tcp, _conn) = trunc_client.into_inner();
    raw_tcp
        .write_all(&[0x17, 0x03, 0x03, 0x00, 0x20, 0xaa, 0xbb])
        .await
        .unwrap();
    raw_tcp.flush().await.unwrap();
    drop(raw_tcp);

    // 2c. Normal TLS 1.2 Fire2 client succeeds cleanly after both abnormal peers.
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut client = tls12_connector
        .connect(ServerName::try_from("core.example.invalid").unwrap(), tcp)
        .await
        .unwrap();
    assert_eq!(
        client.get_ref().1.protocol_version(),
        Some(ProtocolVersion::TLSv1_2)
    );
    let mut codec = DialectCodec::<Fire2Dialect>::default();
    let mut rbuf = BytesMut::new();
    send_client_frame(
        &mut client,
        &mut codec,
        Fire2Frame::request(0x0009, 0x0002, 9, Bytes::new()),
    )
    .await;
    let received = recv_client_frames(&mut client, &mut codec, &mut rbuf, 2).await;
    assert_eq!(received[0].msg_type, MsgType::Reply);
    assert_eq!(received[0].msg_num, 9);
    assert_eq!(received[1].msg_type, MsgType::Notification);

    client.shutdown().await.unwrap();
    let _ = tx.send(true);
    let _ = task.await;
}
