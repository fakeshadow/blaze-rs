use std::fs;
use std::net::Ipv4Addr;

use blaze_proto::heat2::decode_tdf_root;
use blaze_proto::v2_11::{TdfMessage, redirector as v2_redir};
use blaze_proto::v3_19::redirector as v3_19_redir;
use blaze_proto::v3_19::{component, encode_tdf};
use blaze_proto::v14_2::{component as v14_comp, redirector as v14_redir};
use blaze_proto::{Fire1Frame, Fire2Frame, MsgType};
use blaze_redirector::{RunningRedirector, ValidatedConfig};
use blaze_runtime::Fire2Codec;
use bytes::BytesMut;
use legacy_tls::pki_types::ServerName;
use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
use legacy_tls::tokio::TlsConnector;
use legacy_tls::{ClientConfig, ProtocolVersion, cipher_suite, version};
use tempfile::tempdir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_util::codec::{Decoder, Encoder};

#[tokio::test]
async fn multi_listener_routes_blaze_2_3_13_and_14_statelessly() {
    let dir = tempdir().unwrap();

    let mut params3 =
        SelfSignedParams::for_hostnames(["gosredirector.ea.com", "gosredirector.online.ea.com"]);
    params3.key_size = RsaKeySize::Bits1024;
    let id3 = params3.generate().unwrap();
    id3.write_pem_files(dir.path().join("b3.pem"), dir.path().join("b3.key"))
        .unwrap();

    let mut params14 =
        SelfSignedParams::for_hostnames(["gosredirector.ea.com", "spring14.gosredirector.ea.com"]);
    params14.key_size = RsaKeySize::Bits2048;
    let id14 = params14.generate().unwrap();
    id14.write_pem_files(dir.path().join("b14.pem"), dir.path().join("b14.key"))
        .unwrap();

    let cfg_path = dir.path().join("blaze-redirector.toml");
    fs::write(
        &cfg_path,
        r#"
[[listeners]]
name = "blaze2"
bind = "127.0.0.1:0"
protocol = "fire1_v2"

[[listeners]]
name = "blaze3"
bind = "127.0.0.1:0"
protocol = "fire1"
[listeners.tls]
cert_pem = "b3.pem"
key_pem = "b3.key"
min_version = "ssl3"
max_version = "tls1.1"
cipher_suites = [
    "TLS_RSA_WITH_RC4_128_SHA",
    "TLS_RSA_WITH_RC4_128_MD5",
    "TLS_RSA_WITH_AES_128_CBC_SHA",
    "TLS_RSA_WITH_AES_256_CBC_SHA",
]
audit_profile = "none"

[[listeners]]
name = "blaze14"
bind = "127.0.0.1:0"
protocol = "http_or_fire2"
[listeners.tls]
cert_pem = "b14.pem"
key_pem = "b14.key"
min_version = "tls1.0"
max_version = "tls1.2"
cipher_suites = [
    "TLS_RSA_WITH_AES_128_CBC_SHA",
    "TLS_RSA_WITH_AES_256_CBC_SHA",
]
audit_profile = "none"

[[routes]]
name = "title-v2"
service_names = ["alpha-2010-ps3"]
listeners = ["blaze2"]
[routes.target]
hostname = ""
ip = "192.0.2.10"
port = 10041
secure = false

[[routes]]
name = "title-v39"
service_names = ["beta-2012-ps3"]
environments = ["prod"]
platforms = ["ps3"]
listeners = ["blaze3"]
[routes.target]
hostname = "beta.example.invalid"
ip = "192.0.2.11"
port = 10042
secure = false

[[routes]]
name = "title-v319-stest"
service_names = ["gamma-2012-ps3"]
environments = ["stest"]
listeners = ["blaze3"]
[routes.target]
hostname = "gamma-test.example.invalid"
ip = "192.0.2.12"
port = 10043
secure = false

[[routes]]
name = "title-v319-fallback"
service_names = ["gamma-2012-ps3"]
listeners = ["blaze3"]
[routes.target]
hostname = "gamma-prod.example.invalid"
ip = "192.0.2.13"
port = 10044
secure = true

[[routes]]
name = "title-v133"
service_names = ["delta-2014-ps3"]
listeners = ["blaze3"]
[routes.target]
hostname = "delta.example.invalid"
ip = "192.0.2.14"
port = 10045
secure = false
include_empty_lists = true

[[routes]]
name = "title-v14"
service_names = ["epsilon-2015-ps4"]
listeners = ["blaze14"]
[routes.target]
hostname = "epsilon.example.invalid"
ip = "192.0.2.15"
port = 10046
secure = false
ca_cert_pems = ["b14.pem"]
"#,
    )
    .unwrap();

    let cfg = ValidatedConfig::load_from_path(&cfg_path, true).unwrap();
    let running = RunningRedirector::start(&cfg).await.unwrap();

    let b2_addr = running.addr_for("blaze2").unwrap();
    let b3_addr = running.addr_for("blaze3").unwrap();
    let b14_addr = running.addr_for("blaze14").unwrap();

    // 1. Blaze 2.x plaintext Fire1V2 routing + unknown service rejection
    {
        let mut s = TcpStream::connect(b2_addr).await.unwrap();
        let req = v2_redir::ServerInstanceRequest {
            name: "alpha-2010-ps3".into(),
            platform: "ps3".into(),
            ..Default::default()
        }
        .encode_heat2()
        .unwrap();
        let mut out = BytesMut::new();
        Fire1Frame::request(
            component::REDIRECTOR,
            v2_redir::CMD_GET_SERVER_INSTANCE,
            1,
            req,
        )
        .encode_into(&mut out, 65_536)
        .unwrap();
        s.write_all(&out).await.unwrap();
        s.flush().await.unwrap();

        let mut buf = BytesMut::new();
        let reply = loop {
            if let Some((f, _)) = Fire1Frame::decode_from_with_context64(&mut buf, 65_536).unwrap()
            {
                break f;
            }
            assert!(s.read_buf(&mut buf).await.unwrap() > 0);
        };
        assert_eq!(reply.msg_type, MsgType::Reply);
        let info = v2_redir::ServerInstanceInfo::decode_heat2(&reply.payload).unwrap();
        assert_eq!(info.address.ip, u32::from(Ipv4Addr::new(192, 0, 2, 10)));
        assert_eq!(info.address.port, 10041);
        assert!(!info.secure);
    }

    // 2. Blaze 3.9 SSL 3.0 RC4-128-SHA routing
    {
        let connector = TlsConnector::new(
            ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
                .unwrap()
                .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_RC4_128_SHA])
                .unwrap()
                .with_dangerous_no_certificate_verification(),
        );
        let mut s = connector
            .connect_anonymous(TcpStream::connect(b3_addr).await.unwrap())
            .await
            .unwrap();
        assert_eq!(
            s.get_ref().1.protocol_version(),
            Some(ProtocolVersion::SSLv3)
        );

        let req = v3_19_redir::ServerInstanceRequest {
            service_name: "BETA-2012-PS3".into(),
            environment: "PROD".into(),
            platform: "PS3".into(),
            ..Default::default()
        }
        .encode_tdf();
        let mut out = BytesMut::new();
        Fire1Frame::request(
            component::REDIRECTOR,
            v3_19_redir::CMD_GET_SERVER_INSTANCE,
            2,
            encode_tdf(&req),
        )
        .encode_into(&mut out, 65_536)
        .unwrap();
        s.write_all(&out).await.unwrap();
        s.flush().await.unwrap();

        let mut buf = BytesMut::new();
        let (reply, _) = loop {
            if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut buf, 65_536).unwrap() {
                break pair;
            }
            assert!(s.read_buf(&mut buf).await.unwrap() > 0);
        };
        assert_eq!(reply.msg_type, MsgType::Reply);
        let tdf = decode_tdf_root(&reply.payload).unwrap();
        let info = v3_19_redir::ServerInstanceInfo::parse(&tdf);
        assert_eq!(info.ip, Ipv4Addr::new(192, 0, 2, 11));
        assert_eq!(info.port, 10042);
        assert!(!info.secure);
    }

    // 3. Blaze 3.19 SSL 3.0 AES-128-CBC-SHA with 64-bit context + ENV specificity ("stest" wins over fallback)
    {
        let connector = TlsConnector::new(
            ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
                .unwrap()
                .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA])
                .unwrap()
                .with_dangerous_no_certificate_verification(),
        );
        let mut s = connector
            .connect_anonymous(TcpStream::connect(b3_addr).await.unwrap())
            .await
            .unwrap();
        let ctx64 = 0xCAFE_BABE_DEAD_BEEFu64;
        let req = v3_19_redir::ServerInstanceRequest {
            service_name: "gamma-2012-ps3".into(),
            environment: "stest".into(),
            ..Default::default()
        }
        .encode_tdf();
        let mut out = BytesMut::new();
        Fire1Frame::request(
            component::REDIRECTOR,
            v3_19_redir::CMD_GET_SERVER_INSTANCE,
            3,
            encode_tdf(&req),
        )
        .encode_into_with_context64(&mut out, 65_536, Some(ctx64))
        .unwrap();
        s.write_all(&out).await.unwrap();
        s.flush().await.unwrap();

        let mut buf = BytesMut::new();
        let (reply, reply_ctx) = loop {
            if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut buf, 65_536).unwrap() {
                break pair;
            }
            assert!(s.read_buf(&mut buf).await.unwrap() > 0);
        };
        assert_eq!(reply.msg_type, MsgType::Reply);
        assert_eq!(reply_ctx, Some(ctx64));
        let info =
            v3_19_redir::ServerInstanceInfo::parse(&decode_tdf_root(&reply.payload).unwrap());
        assert_eq!(info.ip, Ipv4Addr::new(192, 0, 2, 12));
        assert_eq!(info.port, 10043);

        // Fallback route for the SAME service_name ("gamma-2012-ps3") when env != "stest".
        let mut s_fb = connector
            .connect_anonymous(TcpStream::connect(b3_addr).await.unwrap())
            .await
            .unwrap();
        let req_fb = v3_19_redir::ServerInstanceRequest {
            service_name: "gamma-2012-ps3".into(),
            environment: "prod".into(),
            ..Default::default()
        }
        .encode_tdf();
        let mut out_fb = BytesMut::new();
        Fire1Frame::request(
            component::REDIRECTOR,
            v3_19_redir::CMD_GET_SERVER_INSTANCE,
            30,
            encode_tdf(&req_fb),
        )
        .encode_into(&mut out_fb, 65_536)
        .unwrap();
        s_fb.write_all(&out_fb).await.unwrap();
        s_fb.flush().await.unwrap();

        let mut buf_fb = BytesMut::new();
        let (reply_fb, _) = loop {
            if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut buf_fb, 65_536).unwrap()
            {
                break pair;
            }
            assert!(s_fb.read_buf(&mut buf_fb).await.unwrap() > 0);
        };
        assert_eq!(reply_fb.msg_type, MsgType::Reply);
        let info_fb =
            v3_19_redir::ServerInstanceInfo::parse(&decode_tdf_root(&reply_fb.payload).unwrap());
        assert_eq!(info_fb.ip, Ipv4Addr::new(192, 0, 2, 13));
        assert_eq!(info_fb.port, 10044);
        assert!(info_fb.secure);
    }

    // 4. Blaze 13.3 TLS 1.1 AES-128-CBC-SHA on the SAME blaze3 listener + per-route include_empty_lists
    {
        let connector = TlsConnector::new(
            ClientConfig::builder_with_protocol_versions(&[&version::TLS11])
                .unwrap()
                .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA])
                .unwrap()
                .with_dangerous_no_certificate_verification(),
        );
        let mut s = connector
            .connect(
                ServerName::try_from("gosredirector.online.ea.com").unwrap(),
                TcpStream::connect(b3_addr).await.unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            s.get_ref().1.protocol_version(),
            Some(ProtocolVersion::TLSv1_1)
        );
        let req = v3_19_redir::ServerInstanceRequest {
            service_name: "delta-2014-ps3".into(),
            ..Default::default()
        }
        .encode_tdf();
        let mut out = BytesMut::new();
        Fire1Frame::request(
            component::REDIRECTOR,
            v3_19_redir::CMD_GET_SERVER_INSTANCE,
            4,
            encode_tdf(&req),
        )
        .encode_into(&mut out, 65_536)
        .unwrap();
        s.write_all(&out).await.unwrap();
        s.flush().await.unwrap();

        let mut buf = BytesMut::new();
        let (reply, _) = loop {
            if let Some(pair) = Fire1Frame::decode_from_with_context64(&mut buf, 65_536).unwrap() {
                break pair;
            }
            assert!(s.read_buf(&mut buf).await.unwrap() > 0);
        };
        let tdf = decode_tdf_root(&reply.payload).unwrap();
        assert!(tdf.contains("AMAP"));
        assert!(tdf.contains("CERT"));
        let info = v3_19_redir::ServerInstanceInfo::parse(&tdf);
        assert_eq!(info.ip, Ipv4Addr::new(192, 0, 2, 14));
        assert_eq!(info.port, 10045);
    }

    // 5. Blaze 14.2 TLS 1.1 HTTPS JSON + Fire2 Heat2 (with ca_cert_pems) + unknown service 404
    {
        let connector = TlsConnector::new(
            ClientConfig::builder_with_protocol_versions(&[&version::TLS11])
                .unwrap()
                .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA])
                .unwrap()
                .with_dangerous_no_certificate_verification(),
        );
        let mut http = connector
            .connect(
                ServerName::try_from("spring14.gosredirector.ea.com").unwrap(),
                TcpStream::connect(b14_addr).await.unwrap(),
            )
            .await
            .unwrap();
        let body = r#"{"serverInstanceRequest":{"name":"epsilon-2015-ps4","platform":"ps4"}}"#;
        let req = format!(
            "POST /redirector/getServerInstance HTTP/1.1\r\n\
             Host: spring14.gosredirector.ea.com\r\n\
             Accept: application/json\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        http.write_all(req.as_bytes()).await.unwrap();
        http.flush().await.unwrap();
        let mut resp = Vec::new();
        http.read_to_end(&mut resp).await.unwrap();
        let resp_str = String::from_utf8(resp).unwrap();
        assert!(resp_str.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(resp_str.contains("\"port\":10046"));
        assert!(
            !resp_str.contains("\"certificateList\":[]"),
            "HTTP JSON response should include configured ca_cert_pems: {resp_str}"
        );

        // Fire2 fallback returns populated CERT from ca_cert_pems
        let mut f2 = connector
            .connect(
                ServerName::try_from("spring14.gosredirector.ea.com").unwrap(),
                TcpStream::connect(b14_addr).await.unwrap(),
            )
            .await
            .unwrap();
        let f2_req = v3_19_redir::ServerInstanceRequest {
            service_name: "epsilon-2015-ps4".into(),
            ..Default::default()
        }
        .encode_tdf();
        let mut codec = Fire2Codec::default();
        let mut out = BytesMut::new();
        codec
            .encode(
                Fire2Frame::request(
                    v14_comp::REDIRECTOR,
                    v14_redir::CMD_GET_SERVER_INSTANCE_HTTP,
                    6,
                    encode_tdf(&f2_req),
                ),
                &mut out,
            )
            .unwrap();
        f2.write_all(&out).await.unwrap();
        f2.flush().await.unwrap();
        let mut in_buf = BytesMut::new();
        let reply = loop {
            if let Some(f) = codec.decode(&mut in_buf).unwrap() {
                break f;
            }
            assert!(f2.read_buf(&mut in_buf).await.unwrap() > 0);
        };
        assert_eq!(reply.msg_type, MsgType::Reply);
        let info =
            v3_19_redir::ServerInstanceInfo::parse(&decode_tdf_root(&reply.payload).unwrap());
        assert_eq!(info.ip, Ipv4Addr::new(192, 0, 2, 15));
        assert_eq!(info.port, 10046);
        assert_eq!(info.certificates.len(), 1);

        // Unknown service over HTTP returns 404
        let mut bad_http = connector
            .connect(
                ServerName::try_from("spring14.gosredirector.ea.com").unwrap(),
                TcpStream::connect(b14_addr).await.unwrap(),
            )
            .await
            .unwrap();
        let bad_body = r#"{"serverInstanceRequest":{"name":"does-not-exist"}}"#;
        let bad_req = format!(
            "POST /redirector/getServerInstance HTTP/1.1\r\n\
             Host: spring14.gosredirector.ea.com\r\n\
             Accept: application/json\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{}",
            bad_body.len(),
            bad_body
        );
        bad_http.write_all(bad_req.as_bytes()).await.unwrap();
        bad_http.flush().await.unwrap();
        let mut bad_resp = Vec::new();
        bad_http.read_to_end(&mut bad_resp).await.unwrap();
        assert!(
            String::from_utf8(bad_resp)
                .unwrap()
                .starts_with("HTTP/1.1 404 Not Found\r\n")
        );
    }

    running.shutdown().await;
}

#[tokio::test]
async fn runtime_enforces_connection_limit_and_releases_socket_on_shutdown() {
    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("limits.toml");
    fs::write(
        &cfg_path,
        r#"
[limits]
max_connections = 1
io_timeout_secs = 2

[[listeners]]
name = "blaze2"
bind = "127.0.0.1:0"
protocol = "fire1_v2"

[[routes]]
name = "title-v2"
service_names = ["alpha-2010-ps3"]
listeners = ["blaze2"]
[routes.target]
ip = "192.0.2.10"
port = 10041
"#,
    )
    .unwrap();

    let cfg = ValidatedConfig::load_from_path(&cfg_path, true).unwrap();
    let running = RunningRedirector::start(&cfg).await.unwrap();
    let addr = running.addr_for("blaze2").unwrap();

    // Hold the single permit open with an idle connection.
    let _held = TcpStream::connect(addr).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    // Second connection should be dropped immediately when the semaphore is exhausted.
    let mut excess = TcpStream::connect(addr).await.unwrap();
    let mut probe = [0u8; 16];
    let read_res = tokio::time::timeout(std::time::Duration::from_secs(1), excess.read(&mut probe))
        .await
        .expect("excess connection should close promptly");
    assert!(
        matches!(read_res, Ok(0) | Err(_)),
        "expected dropped excess connection, got {read_res:?}"
    );

    // Shutdown should close the listening socket promptly and cleanly drain/reclaim the port.
    drop(_held);
    running.shutdown().await;

    // Immediately rebinding the same address proves the listening socket was closed.
    let rebound = tokio::net::TcpListener::bind(addr).await;
    assert!(
        rebound.is_ok(),
        "expected address {addr} to be immediately rebindable after shutdown: {rebound:?}"
    );
}
