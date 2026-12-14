use super::*;
use crate::Fire1Codec;
use blaze_proto::heat2::decode_tdf_root;
use tokio::sync::watch;

fn spawn_redirector<P: RedirectorTargetProvider>(
    listener: TcpListener,
    config: RedirectorConfig,
    provider: Arc<P>,
) -> (
    watch::Sender<bool>,
    tokio::task::JoinHandle<Result<(), RedirectError>>,
) {
    let (tx, mut rx) = watch::channel(false);
    let task = tokio::spawn(async move {
        tokio::select! {
            res = run_redirector_listener(listener, config, provider) => res,
            _ = rx.wait_for(|&stopped| stopped) => Ok(()),
        }
    });
    (tx, task)
}

struct CertProvider {
    target: RedirectorTarget,
    certs: Vec<Vec<u8>>,
}

impl RedirectorTargetProvider for CertProvider {
    fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
        self.target.clone()
    }

    fn ca_certificates(&self, _request: &ParsedServerInstanceRequest<'_>) -> Vec<Vec<u8>> {
        self.certs.clone()
    }
}

#[tokio::test]
async fn redirector_handles_fragmented_http_json_and_fire2_ping_plus_cert() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(CertProvider {
        target: RedirectorTarget {
            hostname: "blaze14.example.invalid".to_string(),
            ip: Ipv4Addr::new(192, 0, 2, 20),
            port: 10071,
            secure: true,
        },
        certs: vec![b"CERT-DATA".to_vec()],
    });
    let (tx, task) = spawn_redirector(listener, RedirectorConfig::blaze_14_2(None), provider);

    // 1. Fragmented HTTP POST with Accept: */* and Content-Type: application/json
    let mut http_client = TcpStream::connect(addr).await.unwrap();
    let body = r#"{"serverInstanceRequest":{"name":"demo","platform":"ps3"}}"#;
    let req = format!(
        "POST /redirector/getServerInstance HTTP/1.1\r\n\
         Host: localhost\r\n\
         Accept: */*\r\n\
         Content-Type: application/json\r\n\
         X-BLAZE-METHOD: POST\r\n\
         Content-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    // Send first 2 bytes separately to exercise short-read HTTP detection.
    http_client.write_all(&req.as_bytes()[..2]).await.unwrap();
    http_client.flush().await.unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await;
    http_client.write_all(&req.as_bytes()[2..]).await.unwrap();
    http_client.flush().await.unwrap();

    let mut resp = Vec::new();
    http_client.read_to_end(&mut resp).await.unwrap();
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.contains("Content-Type: application/json"));
    assert!(resp_str.contains("\"port\":10071"));

    // 2. Fire2 Ping followed by Redirector::getServerInstance (0x0005:1)
    let mut f2_client = TcpStream::connect(addr).await.unwrap();
    let mut codec = Fire2Codec::default();
    let mut out = BytesMut::new();
    codec.encode(Fire2Frame::ping(1), &mut out).unwrap();
    codec
        .encode(
            Fire2Frame::request(
                v14_comp::REDIRECTOR,
                v14_redir::CMD_GET_SERVER_INSTANCE,
                2,
                Bytes::new(),
            ),
            &mut out,
        )
        .unwrap();
    f2_client.write_all(&out).await.unwrap();
    f2_client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let mut frames = Vec::new();
    while frames.len() < 2 {
        while let Some(f) = codec.decode(&mut in_buf).unwrap() {
            frames.push(f);
        }
        if frames.len() < 2 {
            assert!(f2_client.read_buf(&mut in_buf).await.unwrap() > 0);
        }
    }
    assert_eq!(frames[0].msg_type, MsgType::PingReply);
    assert_eq!(frames[0].msg_num, 1);
    assert_eq!(frames[1].msg_type, MsgType::Reply);
    assert_eq!(frames[1].msg_num, 2);
    let decoded = decode_tdf_root(&frames[1].payload).unwrap();
    assert_eq!(decoded.get_bool("SECU"), Some(true));
    assert_eq!(decoded.get_list("CERT").map(|l| l.len()), Some(1));

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn fire1_redirector_handles_ping_before_get_server_instance() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(StaticRedirectorTarget(RedirectorTarget {
        hostname: "blaze3.example.invalid".to_string(),
        ip: Ipv4Addr::new(192, 0, 2, 10),
        port: 10041,
        secure: true,
    }));
    let (tx, task) = spawn_redirector(listener, RedirectorConfig::blaze_3_15(None), provider);

    let mut client = TcpStream::connect(addr).await.unwrap();
    let mut codec = Fire1Codec::default();
    let mut out = BytesMut::new();
    codec.encode(Fire1Frame::ping(1), &mut out).unwrap();
    codec
        .encode(
            Fire1Frame::request(
                component::REDIRECTOR,
                v3_redir::CMD_GET_SERVER_INSTANCE,
                2,
                Bytes::new(),
            ),
            &mut out,
        )
        .unwrap();
    client.write_all(&out).await.unwrap();
    client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let mut frames = Vec::new();
    while frames.len() < 2 {
        while let Some(f) = codec.decode(&mut in_buf).unwrap() {
            frames.push(f);
        }
        if frames.len() < 2 {
            assert!(client.read_buf(&mut in_buf).await.unwrap() > 0);
        }
    }
    assert_eq!(frames[0].msg_type, MsgType::PingReply);
    assert_eq!(frames[0].msg_num, 1);
    assert_eq!(frames[1].msg_type, MsgType::Reply);
    assert_eq!(frames[1].msg_num, 2);
    let decoded = decode_tdf_root(&frames[1].payload).unwrap();
    assert_eq!(decoded.get_bool("SECU"), Some(true));

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn redirector_serves_ssl3_fire1_and_tls12_https() {
    use legacy_tls::pki_types::ServerName;
    use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
    use legacy_tls::tokio::TlsConnector;
    use legacy_tls::{ClientConfig, ProtocolVersion, cipher_suite, version};

    let mut params = SelfSignedParams::for_hostnames(["redirector.example.invalid"]);
    params.key_size = RsaKeySize::Bits1024;
    let cert = Arc::new(params.generate().unwrap().into_certified_key().unwrap());

    // 1. Fire1 Redirector over SSL 3.0
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(StaticRedirectorTarget(RedirectorTarget {
        hostname: "blaze3.example.invalid".to_string(),
        ip: Ipv4Addr::new(192, 0, 2, 10),
        port: 10041,
        secure: true,
    }));
    let acceptor = crate::tls::ssl3_old_protossl_acceptor(Arc::clone(&cert));
    let (tx, task) = spawn_redirector(
        listener,
        RedirectorConfig::blaze_3_15(Some(acceptor)),
        provider,
    );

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
    let mut codec = Fire1Codec::default();
    let mut out = BytesMut::new();
    codec
        .encode(
            Fire1Frame::request(
                component::REDIRECTOR,
                v3_redir::CMD_GET_SERVER_INSTANCE,
                1,
                Bytes::new(),
            ),
            &mut out,
        )
        .unwrap();
    client.write_all(&out).await.unwrap();
    client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let reply = loop {
        if let Some(f) = codec.decode(&mut in_buf).unwrap() {
            break f;
        }
        assert!(client.read_buf(&mut in_buf).await.unwrap() > 0);
    };
    assert_eq!(reply.msg_type, MsgType::Reply);
    let decoded = decode_tdf_root(&reply.payload).unwrap();
    assert_eq!(decoded.get_bool("SECU"), Some(true));

    let _ = tx.send(true);
    let _ = task.await;

    // 2. Blaze 14.2 HTTPS JSON Redirector over TLS 1.2 (including clean close_notify EOF)
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(StaticRedirectorTarget(RedirectorTarget {
        hostname: "blaze14.example.invalid".to_string(),
        ip: Ipv4Addr::new(192, 0, 2, 20),
        port: 10071,
        secure: true,
    }));
    let acceptor = crate::tls::tls10_12_aes_cbc_acceptor(cert);
    let (tx, task) = spawn_redirector(
        listener,
        RedirectorConfig::blaze_14_2(Some(acceptor)),
        provider,
    );

    let tls12_connector = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(&[&version::TLS12])
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut https_client = tls12_connector
        .connect(
            ServerName::try_from("redirector.example.invalid").unwrap(),
            tcp,
        )
        .await
        .unwrap();
    let body = r#"{"serverInstanceRequest":{"name":"demo","platform":"ps3"}}"#;
    let req = format!(
        "POST /redirector/getServerInstance HTTP/1.1\r\n\
         Host: redirector.example.invalid\r\n\
         Accept: application/json\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    https_client.write_all(req.as_bytes()).await.unwrap();
    https_client.flush().await.unwrap();

    let mut resp = Vec::new();
    https_client.read_to_end(&mut resp).await.unwrap();
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp_str.contains("Content-Type: application/json"));
    assert!(resp_str.contains("\"port\":10071"));

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn fire1_redirector_passes_peer_and_raw_fpid_and_redacts_debug() {
    use std::sync::Mutex;

    #[derive(Default)]
    struct Captured {
        hook_peer: Option<SocketAddr>,
        hook_fpid: Option<TdfValue>,
        ctx_peer: Option<SocketAddr>,
        ctx_np_id: Option<Vec<u8>>,
        ctx_debug: Option<String>,
    }

    struct InspectingProvider {
        target: RedirectorTarget,
        captured: Mutex<Captured>,
    }

    impl RedirectorTargetProvider for InspectingProvider {
        fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
            self.target.clone()
        }

        fn on_fire1_request(
            &self,
            peer: SocketAddr,
            request: &v3_redir::ServerInstanceRequest<'_>,
        ) {
            let mut cap = self.captured.lock().unwrap();
            cap.hook_peer = Some(peer);
            cap.hook_fpid = Some(request.first_party_id.as_ref().clone());
        }

        fn target_with_context(&self, ctx: &RedirectorContext<'_>) -> RedirectorTarget {
            let mut cap = self.captured.lock().unwrap();
            cap.ctx_peer = Some(ctx.peer);
            cap.ctx_np_id = ctx.ps3_np_id_bytes().map(<[u8]>::to_vec);
            cap.ctx_debug = Some(format!("{ctx:?}"));
            self.target.clone()
        }
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(InspectingProvider {
        target: RedirectorTarget {
            hostname: "blaze39.example.invalid".to_string(),
            ip: Ipv4Addr::new(192, 0, 2, 39),
            port: 10041,
            secure: false,
        },
        captured: Mutex::new(Captured::default()),
    });
    let prov_ref = Arc::clone(&provider);
    let (tx, task) = spawn_redirector(listener, RedirectorConfig::blaze_3_9(None), prov_ref);

    let mut np_id = [0u8; 36];
    np_id[..10].copy_from_slice(b"PSN_SECRET");
    np_id[35] = 0x5A;
    let fpid_val = TdfValue::Union {
        active: 0,
        value: Some(Box::new(TdfValue::Blob(np_id.to_vec()))),
    };
    let req_tdf = v3_redir::ServerInstanceRequest {
        service_name: "demo-ps3".into(),
        platform: "ps3".into(),
        environment: "prod".into(),
        first_party_id: std::borrow::Cow::Borrowed(&fpid_val),
        ..v3_redir::ServerInstanceRequest::default()
    }
    .encode_tdf();
    let payload = blaze_proto::v3_9::encode_tdf(&req_tdf);

    let mut client = TcpStream::connect(addr).await.unwrap();
    let client_local = client.local_addr().unwrap();
    let mut codec = Fire1Codec::default();
    let mut out = BytesMut::new();
    codec
        .encode(
            Fire1Frame::request(
                component::REDIRECTOR,
                v3_redir::CMD_GET_SERVER_INSTANCE,
                7,
                payload,
            ),
            &mut out,
        )
        .unwrap();
    client.write_all(&out).await.unwrap();
    client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let reply = loop {
        if let Some(f) = codec.decode(&mut in_buf).unwrap() {
            break f;
        }
        assert!(client.read_buf(&mut in_buf).await.unwrap() > 0);
    };
    assert_eq!(reply.msg_type, MsgType::Reply);
    assert_eq!(reply.msg_num, 7);

    {
        let cap = provider.captured.lock().unwrap();
        assert_eq!(cap.hook_peer, Some(client_local));
        assert_eq!(cap.ctx_peer, Some(client_local));
        assert_eq!(cap.hook_fpid, Some(fpid_val));
        assert_eq!(cap.ctx_np_id.as_deref(), Some(np_id.as_slice()));
        let dbg = cap.ctx_debug.as_deref().unwrap();
        assert!(dbg.contains("<redacted>"));
        assert!(!dbg.contains("PSN_SECRET"));
        assert!(!dbg.contains("80, 83, 78"));
    }

    // Also verify ps3_np_id_bytes() handles struct-wrapped NPID blob in member 0.
    let wrapped_fpid =
        TdfValue::union_struct(0, TdfStruct::new().with_blob("NPID", np_id.to_vec()));
    let parsed = ParsedServerInstanceRequest {
        first_party_id_present: true,
        ..ParsedServerInstanceRequest::default()
    };
    let ctx_wrapped = RedirectorContext {
        peer: client_local,
        parsed: &parsed,
        first_party_id: Some(&wrapped_fpid),
    };
    assert_eq!(ctx_wrapped.ps3_np_id_bytes(), Some(np_id.as_slice()));
    assert!(format!("{ctx_wrapped:?}").contains("<redacted>"));

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn fire1_v2_redirector_handles_keepalive_valid_and_rejected_service() {
    struct FilteringV2Provider {
        allowed: &'static str,
        target: RedirectorTarget,
    }

    impl RedirectorTargetProvider for FilteringV2Provider {
        fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
            self.target.clone()
        }

        fn try_target_with_context(
            &self,
            ctx: &RedirectorContext<'_>,
        ) -> Result<RedirectorTarget, u16> {
            match ctx.parsed.service_name.as_deref() {
                Some(name) if !name.is_empty() && name != self.allowed => {
                    Err(v2_redir::ERR_REDIRECTOR_NO_MATCHING_INSTANCE)
                }
                _ => Ok(self.target.clone()),
            }
        }
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(FilteringV2Provider {
        allowed: "demo-2010-ps3",
        target: RedirectorTarget {
            hostname: String::new(),
            ip: Ipv4Addr::new(192, 0, 2, 11),
            port: 10041,
            secure: false,
        },
    });
    let (tx, task) = spawn_redirector(listener, RedirectorConfig::blaze_2_11(None), provider);

    // 1. All-zero Blaze 2.x keepalive followed by valid Blaze 2.11 getServerInstance.
    let mut client = TcpStream::connect(addr).await.unwrap();
    let mut codec = Fire1Codec::default();
    let req_bytes = v2_redir::ServerInstanceRequest {
        name: "demo-2010-ps3".into(),
        platform: "ps3".into(),
        blaze_sdk_version: "2.11.5.2".into(),
        ..Default::default()
    }
    .encode_heat2()
    .unwrap();
    let mut out = BytesMut::new();
    codec
        .encode(Fire1Frame::keepalive_zero(), &mut out)
        .unwrap();
    codec
        .encode(
            Fire1Frame::request(
                component::REDIRECTOR,
                v2_redir::CMD_GET_SERVER_INSTANCE,
                3,
                req_bytes,
            ),
            &mut out,
        )
        .unwrap();
    client.write_all(&out).await.unwrap();
    client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let mut frames = Vec::new();
    while frames.len() < 2 {
        while let Some(f) = codec.decode(&mut in_buf).unwrap() {
            frames.push(f);
        }
        if frames.len() < 2 {
            assert!(client.read_buf(&mut in_buf).await.unwrap() > 0);
        }
    }
    assert!(frames[0].is_keepalive_zero());
    assert_eq!(frames[1].msg_type, MsgType::Reply);
    assert_eq!(frames[1].msg_num, 3);
    let info = v2_redir::ServerInstanceInfo::decode_heat2(&frames[1].payload).unwrap();
    assert!(!info.secure);
    assert_eq!(info.address.ip, u32::from(Ipv4Addr::new(192, 0, 2, 11)));
    assert_eq!(info.address.port, 10041);

    // 2. Rejected service name returns REDIRECTOR_ERR_NO_MATCHING_INSTANCE (0x0003).
    let mut bad_client = TcpStream::connect(addr).await.unwrap();
    let bad_req = v2_redir::ServerInstanceRequest {
        name: "unknown-service".into(),
        ..Default::default()
    }
    .encode_heat2()
    .unwrap();
    let mut bad_out = BytesMut::new();
    codec
        .encode(
            Fire1Frame::request(
                component::REDIRECTOR,
                v2_redir::CMD_GET_SERVER_INSTANCE,
                4,
                bad_req,
            ),
            &mut bad_out,
        )
        .unwrap();
    bad_client.write_all(&bad_out).await.unwrap();
    bad_client.flush().await.unwrap();

    let mut bad_in = BytesMut::new();
    let err_reply = loop {
        if let Some(f) = codec.decode(&mut bad_in).unwrap() {
            break f;
        }
        assert!(bad_client.read_buf(&mut bad_in).await.unwrap() > 0);
    };
    assert_eq!(err_reply.msg_type, MsgType::ErrorReply);
    assert_eq!(
        err_reply.error_code,
        v2_redir::ERR_REDIRECTOR_NO_MATCHING_INSTANCE
    );

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn fire1_redirector_preserves_context64_handles_aux_cmds_and_error_msgs() {
    struct RoutingProvider;

    impl RedirectorTargetProvider for RoutingProvider {
        fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
            unreachable!("try_target_with_context overrides")
        }

        fn try_target_with_context(
            &self,
            ctx: &RedirectorContext<'_>,
        ) -> Result<RedirectorTarget, u16> {
            match ctx.parsed.service_name.as_deref() {
                Some("example-2013-ps3") => Ok(RedirectorTarget {
                    hostname: "core.example.invalid".to_owned(),
                    ip: Ipv4Addr::new(192, 0, 2, 19),
                    port: 10041,
                    secure: false,
                }),
                _ => Err(v3_redir::ERR_REDIRECTOR_NO_MATCHING_INSTANCE),
            }
        }

        fn error_messages_for_context(
            &self,
            ctx: &RedirectorContext<'_>,
            _err_code: u16,
        ) -> Vec<String> {
            vec![format!(
                "unknown service {:?}",
                ctx.parsed.service_name.as_deref().unwrap_or("")
            )]
        }
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, task) = spawn_redirector(
        listener,
        RedirectorConfig::blaze_3_19(None),
        Arc::new(RoutingProvider),
    );

    // 1. Fire1 64-bit word-swapped context roundtrip on getServerInstance
    let ctx64 = 0x1122_3344_5566_7788u64;
    let req_tdf = v3_19_redir::ServerInstanceRequest {
        service_name: "example-2013-ps3".into(),
        ..Default::default()
    }
    .encode_tdf();
    let req_frame = Fire1Frame::request(
        component::REDIRECTOR,
        v3_redir::CMD_GET_SERVER_INSTANCE,
        11,
        blaze_proto::v3_19::encode_tdf(&req_tdf),
    );
    let mut out = BytesMut::new();
    req_frame
        .encode_into_with_context64(&mut out, 65_536, Some(ctx64))
        .unwrap();

    let mut client = TcpStream::connect(addr).await.unwrap();
    client.write_all(&out).await.unwrap();
    client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let (reply, reply_ctx64) = loop {
        if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut in_buf, 65_536).unwrap() {
            break pair;
        }
        assert!(client.read_buf(&mut in_buf).await.unwrap() > 0);
    };
    assert_eq!(reply.msg_type, MsgType::Reply);
    assert_eq!(reply_ctx64, Some(ctx64));
    let decoded = decode_tdf_root(&reply.payload).unwrap();
    assert_eq!(decoded.get_bool("SECU"), Some(false));

    // 2. Auxiliary Fire1 command (getCACertificates = 9) returns empty Reply with context64
    let mut aux_client = TcpStream::connect(addr).await.unwrap();
    let aux_frame = Fire1Frame::request(
        component::REDIRECTOR,
        v3_19_redir::CMD_GET_CA_CERTIFICATES,
        12,
        Bytes::new(),
    );
    let mut aux_out = BytesMut::new();
    aux_frame
        .encode_into_with_context64(&mut aux_out, 65_536, Some(ctx64))
        .unwrap();
    aux_client.write_all(&aux_out).await.unwrap();
    aux_client.flush().await.unwrap();

    let mut aux_in = BytesMut::new();
    let (aux_reply, aux_ctx64) = loop {
        if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut aux_in, 65_536).unwrap() {
            break pair;
        }
        assert!(aux_client.read_buf(&mut aux_in).await.unwrap() > 0);
    };
    assert_eq!(aux_reply.msg_type, MsgType::Reply);
    assert!(aux_reply.payload.is_empty());
    assert_eq!(aux_ctx64, Some(ctx64));

    // 3. Rejected service returns ErrorReply with ServerInstanceError.MSGS
    let bad_req = v3_19_redir::ServerInstanceRequest {
        service_name: "unknown-title".into(),
        ..Default::default()
    }
    .encode_tdf();
    let bad_frame = Fire1Frame::request(
        component::REDIRECTOR,
        v3_redir::CMD_GET_SERVER_INSTANCE,
        13,
        blaze_proto::v3_19::encode_tdf(&bad_req),
    );
    let mut bad_out = BytesMut::new();
    bad_frame.encode_into(&mut bad_out, 65_536).unwrap();

    let mut bad_client = TcpStream::connect(addr).await.unwrap();
    bad_client.write_all(&bad_out).await.unwrap();
    bad_client.flush().await.unwrap();

    let mut bad_in = BytesMut::new();
    let (bad_reply, _) = loop {
        if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut bad_in, 65_536).unwrap() {
            break pair;
        }
        assert!(bad_client.read_buf(&mut bad_in).await.unwrap() > 0);
    };
    assert_eq!(bad_reply.msg_type, MsgType::ErrorReply);
    assert_eq!(
        bad_reply.error_code,
        v3_redir::ERR_REDIRECTOR_NO_MATCHING_INSTANCE
    );
    let err_tdf = decode_tdf_root(&bad_reply.payload).unwrap();
    assert_eq!(
        err_tdf.get_str_list("MSGS"),
        vec!["unknown service \"unknown-title\""]
    );

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[tokio::test]
async fn http_and_fire2_redirector_reject_unmatched_services() {
    struct RejectingProvider;

    impl RedirectorTargetProvider for RejectingProvider {
        fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
            unreachable!()
        }

        fn try_target_with_context(
            &self,
            _ctx: &RedirectorContext<'_>,
        ) -> Result<RedirectorTarget, u16> {
            Err(v3_redir::ERR_REDIRECTOR_NO_MATCHING_INSTANCE)
        }

        fn error_messages_for_context(
            &self,
            _ctx: &RedirectorContext<'_>,
            _err_code: u16,
        ) -> Vec<String> {
            vec!["no matching instance".to_owned()]
        }
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, task) = spawn_redirector(
        listener,
        RedirectorConfig::blaze_14_2(None),
        Arc::new(RejectingProvider),
    );

    // HTTP JSON rejection -> 404 with serverInstanceError
    let mut http_client = TcpStream::connect(addr).await.unwrap();
    let body = r#"{"serverInstanceRequest":{"name":"unknown-title"}}"#;
    let req = format!(
        "POST /redirector/getServerInstance HTTP/1.1\r\n\
         Host: localhost\r\n\
         Accept: application/json\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    http_client.write_all(req.as_bytes()).await.unwrap();
    http_client.flush().await.unwrap();
    let mut resp = Vec::new();
    http_client.read_to_end(&mut resp).await.unwrap();
    let resp_str = String::from_utf8(resp).unwrap();
    assert!(resp_str.starts_with("HTTP/1.1 404 Not Found\r\n"));
    assert!(resp_str.contains("no matching instance"));

    // Fire2 command 17 rejection -> ErrorReply 0x0003_0005 with MSGS
    let mut f2_client = TcpStream::connect(addr).await.unwrap();
    let mut codec = Fire2Codec::default();
    let mut out = BytesMut::new();
    codec
        .encode(
            Fire2Frame::request(
                v14_comp::REDIRECTOR,
                v14_redir::CMD_GET_SERVER_INSTANCE_HTTP,
                5,
                Bytes::new(),
            ),
            &mut out,
        )
        .unwrap();
    f2_client.write_all(&out).await.unwrap();
    f2_client.flush().await.unwrap();

    let mut in_buf = BytesMut::new();
    let err_frame = loop {
        if let Some(f) = codec.decode(&mut in_buf).unwrap() {
            break f;
        }
        assert!(f2_client.read_buf(&mut in_buf).await.unwrap() > 0);
    };
    assert_eq!(err_frame.msg_type, MsgType::ErrorReply);
    assert_eq!(err_frame.metadata.error_code, Some(0x0003_0005));
    let err_tdf = decode_tdf_root(&err_frame.payload).unwrap();
    assert_eq!(err_tdf.get_str_list("MSGS"), vec!["no matching instance"]);

    let _ = tx.send(true);
    task.await.unwrap().unwrap();
}

#[test]
fn accept_error_classification_separates_transient_backoff_and_fatal() {
    assert_eq!(
        classify_accept_error(&io::Error::from(io::ErrorKind::ConnectionAborted)),
        AcceptErrorAction::RetryNow
    );
    assert_eq!(
        classify_accept_error(&io::Error::from(io::ErrorKind::Interrupted)),
        AcceptErrorAction::RetryNow
    );
    assert_eq!(
        classify_accept_error(&io::Error::from(io::ErrorKind::OutOfMemory)),
        AcceptErrorAction::Backoff
    );
    assert_eq!(
        classify_accept_error(&io::Error::from(io::ErrorKind::InvalidInput)),
        AcceptErrorAction::Fatal
    );
    assert_eq!(
        classify_accept_error(&io::Error::from(io::ErrorKind::PermissionDenied)),
        AcceptErrorAction::Fatal
    );
}

#[tokio::test]
async fn redirector_bounds_pings_rejects_corrupt_tdf_and_hardens_http() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let provider = Arc::new(StaticRedirectorTarget(RedirectorTarget {
        hostname: "blaze3.example.invalid".to_owned(),
        ip: Ipv4Addr::new(192, 0, 2, 10),
        port: 10041,
        secure: false,
    }));
    let (tx, task) = spawn_redirector(listener, RedirectorConfig::blaze_3_15(None), provider);

    // 1. Excessive Fire1 pings (> MAX_PRE_REQUEST_PINGS) must terminate the connection.
    {
        let mut client = TcpStream::connect(addr).await.unwrap();
        let mut codec = Fire1Codec::default();
        let mut out = BytesMut::new();
        for i in 1..=(MAX_PRE_REQUEST_PINGS as u32 + 2) {
            codec.encode(Fire1Frame::ping(i), &mut out).unwrap();
        }
        client.write_all(&out).await.unwrap();
        client.flush().await.unwrap();

        let mut in_buf = BytesMut::new();
        let mut pongs = 0usize;
        loop {
            while let Some(f) = codec.decode(&mut in_buf).unwrap() {
                assert_eq!(f.msg_type, MsgType::PingReply);
                pongs += 1;
            }
            if client.read_buf(&mut in_buf).await.unwrap() == 0 {
                break;
            }
        }
        assert_eq!(pongs, MAX_PRE_REQUEST_PINGS);
    }

    // 2. Corrupt Blaze 3.x Fire1 Heat2 payload returns BLAZE_ERR_SYSTEM instead of defaulting.
    {
        let mut client = TcpStream::connect(addr).await.unwrap();
        let mut codec = Fire1Codec::default();
        let mut out = BytesMut::new();
        codec
            .encode(
                Fire1Frame::request(
                    component::REDIRECTOR,
                    v3_redir::CMD_GET_SERVER_INSTANCE,
                    9,
                    Bytes::from_static(&[0xda, 0x1b, 0x35, 0x1e, 0x00]),
                ),
                &mut out,
            )
            .unwrap();
        client.write_all(&out).await.unwrap();
        client.flush().await.unwrap();

        let mut in_buf = BytesMut::new();
        let reply = loop {
            if let Some(f) = codec.decode(&mut in_buf).unwrap() {
                break f;
            }
            assert!(client.read_buf(&mut in_buf).await.unwrap() > 0);
        };
        assert_eq!(reply.msg_type, MsgType::ErrorReply);
        assert_eq!(reply.error_code, v3_err::BLAZE_ERR_SYSTEM);
    }

    let _ = tx.send(true);
    task.await.unwrap().unwrap();

    // 3. HTTP hardening: 405 on GET, 400 on bad Content-Length / chunk overflow, 413 on oversized,
    //    and full certificateList + defaultDnsAddress in HTTP JSON/XML.
    struct FullMetaProvider;
    impl RedirectorTargetProvider for FullMetaProvider {
        fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
            RedirectorTarget {
                hostname: "blaze14.example.invalid".to_owned(),
                ip: Ipv4Addr::new(192, 0, 2, 20),
                port: 10071,
                secure: true,
            }
        }
        fn ca_certificates(&self, _request: &ParsedServerInstanceRequest<'_>) -> Vec<Vec<u8>> {
            vec![b"CERT-A".to_vec()]
        }
        fn default_dns_address_for_context(&self, _ctx: &RedirectorContext<'_>) -> u32 {
            0x0101_0101
        }
    }

    let listener14 = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr14 = listener14.local_addr().unwrap();
    let mut cfg14 = RedirectorConfig::blaze_14_2(None);
    cfg14.max_frame_bytes = 4096;
    let (tx14, task14) = spawn_redirector(listener14, cfg14, Arc::new(FullMetaProvider));

    async fn exchange_http(addr: SocketAddr, req: &str) -> String {
        let mut s = TcpStream::connect(addr).await.unwrap();
        s.write_all(req.as_bytes()).await.unwrap();
        s.flush().await.unwrap();
        let mut resp = Vec::new();
        s.read_to_end(&mut resp).await.unwrap();
        String::from_utf8(resp).unwrap()
    }

    // 405 on GET /redirector/getServerInstance
    let resp_405 = exchange_http(
        addr14,
        "GET /redirector/getServerInstance HTTP/1.1\r\nHost: localhost\r\n\r\n",
    )
    .await;
    assert!(resp_405.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"));

    // 400 on invalid Content-Length
    let resp_bad_cl = exchange_http(
        addr14,
        "POST /redirector/getServerInstance HTTP/1.1\r\nHost: localhost\r\nContent-Length: nope\r\n\r\n",
    )
    .await;
    assert!(resp_bad_cl.starts_with("HTTP/1.1 400 Bad Request\r\n"));

    // 413 on oversized Content-Length (> max_frame_bytes = 4096)
    let resp_413 = exchange_http(
        addr14,
        "POST /redirector/getServerInstance HTTP/1.1\r\nHost: localhost\r\nContent-Length: 999999\r\n\r\n",
    )
    .await;
    assert!(resp_413.starts_with("HTTP/1.1 413 Payload Too Large\r\n"));

    // 400 (no panic!) on overflowing chunked size
    let resp_chunk = exchange_http(
        addr14,
        "POST /redirector/getServerInstance HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\n",
    )
    .await;
    assert!(resp_chunk.starts_with("HTTP/1.1 400 Bad Request\r\n"));

    // HTTP JSON includes certificateList and defaultDnsAddress
    let body = r#"{"serverInstanceRequest":{"name":"demo"}}"#;
    let resp_json = exchange_http(
        addr14,
        &format!(
            "POST /redirector/getServerInstance HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        ),
    )
    .await;
    assert!(resp_json.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp_json.contains("\"defaultDnsAddress\":16843009"));
    assert!(resp_json.contains("\"certificateList\":[\"Q0VSVC1B\"]"));

    // HTTP XML includes certificateList and defaultDnsAddress
    let resp_xml = exchange_http(
        addr14,
        &format!(
            "POST /redirector/getServerInstance HTTP/1.1\r\nHost: localhost\r\nAccept: application/xml\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        ),
    )
    .await;
    assert!(resp_xml.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp_xml.contains("<defaultdnsaddress>16843009</defaultdnsaddress>"));
    assert!(resp_xml.contains("<member enc=\"base64\" count=\"6\">Q0VSVC1B</member>"));

    let _ = tx14.send(true);
    task14.await.unwrap().unwrap();
}
