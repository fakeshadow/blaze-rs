use tokio::io::AsyncReadExt;

use super::*;

#[test]
fn qos_legacy_and_compact_xml_formats() {
    let ip = Ipv4Addr::new(192, 0, 2, 50);
    let ip_u32 = u32::from(ip);

    // /qos/firewall emits decimal u32 IPs (`XmlGetInteger`) and clamps nint to 1..=2 (default 2).
    let (status, _, ct, body) = build_qos_xml_response(
        "/qos/firewall?vers=1&nint=2&rqid=42&rqsc=987654",
        ip,
        17502,
        QosXmlStyle::LegacyPaths,
    );
    assert_eq!(status, 200);
    assert_eq!(ct, "text/xml");
    assert!(body.contains("<numinterfaces>2</numinterfaces>"));
    assert!(body.contains(&format!(
        "<ips><ips>{ip_u32}</ips><ips>{ip_u32}</ips></ips>"
    )));
    assert!(body.contains("<ports><ports>17502</ports><ports>17502</ports></ports>"));
    assert!(body.contains("<requestid>42</requestid>"));
    assert!(body.contains("<reqsecret>987654</reqsecret>"));
    assert!(!body.contains("192.0.2.50"));

    // Legacy /qos/qos distinguishes qtyp=1 (latency, reqid < 2) vs qtyp=2 (bandwidth, reqid >= 2).
    let (s_lat, _, _, lat_body) = build_qos_xml_response(
        "/qos/qos?vers=1&qtyp=1&prpt=3659&rqsc=77",
        ip,
        17502,
        QosXmlStyle::LegacyPaths,
    );
    assert_eq!(s_lat, 200);
    assert!(lat_body.contains("<requestid>1</requestid>"));
    assert!(lat_body.contains("<numprobes>2</numprobes>"));
    assert!(lat_body.contains("<probesize>64</probesize>"));
    assert!(lat_body.contains("<probesrv>192.0.2.50</probesrv>"));

    let (s_bw, _, _, bw_body) = build_qos_xml_response(
        "/qos/qos?vers=1&qtyp=2&prpt=3659&rqsc=88",
        ip,
        17502,
        QosXmlStyle::LegacyPaths,
    );
    assert_eq!(s_bw, 200);
    assert!(bw_body.contains("<requestid>2</requestid>"));
    assert!(bw_body.contains("<numprobes>4</numprobes>"));
    assert!(bw_body.contains("<probesize>1200</probesize>"));

    let (status404, _, _, _) =
        build_qos_xml_response("/unknown", ip, 17502, QosXmlStyle::LegacyPaths);
    assert_eq!(status404, 404);

    let (status2, _, _, body2) = build_qos_xml_response(
        "/qos/qos?vers=2&rqid=7&rqsc=1234",
        ip,
        17502,
        QosXmlStyle::CompactQosIp,
    );
    assert_eq!(status2, 200);
    assert!(body2.contains(&format!("<qosip>{ip_u32}</qosip>")));
    assert!(body2.contains("<probesrv>192.0.2.50</probesrv>"));
    assert!(body2.contains("<qosport>17502</qosport>"));
    assert!(body2.contains("<requestid>7</requestid>"));
    assert!(body2.contains("<reqsecret>1234</reqsecret>"));

    // DirtySDK 14.x CompactQosIp must still route /qos/firewall and /qos/firetype cleanly.
    let (fw_status, _, _, fw_body) = build_qos_xml_response(
        "/qos/firewall?vers=2&rqid=9&rqsc=55",
        ip,
        17502,
        QosXmlStyle::CompactQosIp,
    );
    assert_eq!(fw_status, 200);
    assert!(fw_body.contains("<firewall>"));
    assert!(fw_body.contains("<requestid>9</requestid>"));
    assert!(fw_body.contains("<reqsecret>55</reqsecret>"));

    let (ft_status, _, _, ft_body) =
        build_qos_xml_response("/qos/firetype?vers=2", ip, 17502, QosXmlStyle::CompactQosIp);
    assert_eq!(ft_status, 200);
    assert!(ft_body.contains("<firetype><firetype>1</firetype></firetype>"));

    let (nf_status, _, _, _) =
        build_qos_xml_response("/unknown", ip, 17502, QosXmlStyle::CompactQosIp);
    assert_eq!(nf_status, 404);
}

#[test]
fn legacy_qos_udp_handles_latency_30b_bandwidth_and_non_echo_firewall_burst() {
    let peer: SocketAddr = "198.51.100.20:3659".parse().unwrap();

    // 1. 8-byte firewall burst MUST NOT be echoed.
    let fw_pkt = [0, 0, 0, 42, 0, 0, 0x03, 0xE8];
    assert!(build_legacy_qos_udp_reply(&fw_pkt, peer).is_none());

    // 2. 20-byte latency probe (reqid = 1 < 2) MUST return 30-byte reply with external ip/port.
    let mut lat_pkt = Vec::new();
    lat_pkt.extend_from_slice(&0x1122_3344u32.to_be_bytes());
    lat_pkt.extend_from_slice(&1u32.to_be_bytes());
    lat_pkt.extend_from_slice(&0x5566_7788u32.to_be_bytes());
    lat_pkt.extend_from_slice(&0u32.to_be_bytes());
    lat_pkt.extend_from_slice(&0x0001_2345u32.to_be_bytes());
    assert_eq!(lat_pkt.len(), 20);
    let lat_reply = build_legacy_qos_udp_reply(&lat_pkt, peer).expect("30B latency reply");
    assert_eq!(lat_reply.len(), 30);
    assert_eq!(&lat_reply[..20], &lat_pkt[..]);
    assert_eq!(&lat_reply[20..24], &[198, 51, 100, 20]);
    assert_eq!(&lat_reply[24..26], &3659u16.to_be_bytes());
    assert_eq!(&lat_reply[26..30], &0u32.to_be_bytes());

    // Optional service data is capped at 256 bytes.
    let oversized_extra = [0xABu8; 300];
    let with_extra = build_legacy_qos_udp_reply_with_options(
        &lat_pkt,
        peer,
        &oversized_extra,
        DEFAULT_QOS_BANDWIDTH_UP_BPS,
    )
    .expect("latency reply with extra");
    assert_eq!(with_extra.len(), 30 + 256);
    assert_eq!(&with_extra[26..30], &256u32.to_be_bytes());

    // 3. Bandwidth burst (reqid = 2 >= 2): convert 0-based 0..4 to 1-based 1..=4 + up_bps.
    for sent_idx in 0u32..4 {
        let mut bw_pkt = vec![0u8; 1200];
        bw_pkt[0..4].copy_from_slice(&0xAABB_CCDDu32.to_be_bytes());
        bw_pkt[4..8].copy_from_slice(&2u32.to_be_bytes());
        bw_pkt[8..12].copy_from_slice(&0x9988_7766u32.to_be_bytes());
        bw_pkt[12..16].copy_from_slice(&sent_idx.to_be_bytes());
        bw_pkt[16..20].copy_from_slice(&4u32.to_be_bytes());
        let bw_reply = build_legacy_qos_udp_reply(&bw_pkt, peer).expect("bandwidth reply");
        assert_eq!(bw_reply.len(), 1200);
        assert_eq!(&bw_reply[0..12], &bw_pkt[0..12]);
        assert_eq!(&bw_reply[12..16], &(sent_idx + 1).to_be_bytes());
        assert_eq!(&bw_reply[16..20], &4u32.to_be_bytes());
        assert_eq!(
            u32::from_be_bytes([bw_reply[20], bw_reply[21], bw_reply[22], bw_reply[23]]),
            DEFAULT_QOS_BANDWIDTH_UP_BPS
        );
    }

    // Defensive clamp: zero total -> 1, out-of-range seq -> total.
    let mut zero_total_pkt = vec![0u8; 30];
    zero_total_pkt[4..8].copy_from_slice(&2u32.to_be_bytes());
    let zero_total_reply = build_legacy_qos_udp_reply(&zero_total_pkt, peer).expect("zero total");
    assert_eq!(&zero_total_reply[12..16], &1u32.to_be_bytes());
    assert_eq!(&zero_total_reply[16..20], &1u32.to_be_bytes());
}

#[tokio::test]
async fn qos_http_listener_autodetects_tls12_sslv2_hello_and_plaintext_http() {
    use std::io::{Read as _, Write as _};

    use legacy_tls::pki_types::ServerName;
    use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
    use legacy_tls::tokio::TlsConnector;
    use legacy_tls::{ClientConfig, ClientConnection, ServerConfig, cipher_suite, version};

    let mut params = SelfSignedParams::for_hostnames(["qos.example.invalid"]);
    params.key_size = RsaKeySize::Bits1024;
    let cert = Arc::new(params.generate().unwrap().into_certified_key().unwrap());
    let server_cfg = ServerConfig::builder()
        .with_no_client_auth()
        .with_certified_key(cert);
    let acceptor = TlsAcceptor::new(server_cfg);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = watch::channel(false);
    let cfg = Arc::new(QosServerConfig::compact_http_or_tls(
        Ipv4Addr::new(192, 0, 2, 50),
        17502,
        Some(acceptor),
    ));
    let task = tokio::spawn(run_qos_http_listener(listener, cfg, Some(rx)));

    // 1. Standard TLS 1.2 (0x16 ClientHello)
    let tls12_connector = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(&[&version::TLS12])
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut tls12 = tls12_connector
        .connect(ServerName::try_from("qos.example.invalid").unwrap(), tcp)
        .await
        .unwrap();
    tls12
        .write_all(b"GET /qos/qos?vers=2&rqid=7&rqsc=1234 HTTP/1.1\r\nHost: qos\r\n\r\n")
        .await
        .unwrap();
    tls12.flush().await.unwrap();
    let mut resp1 = Vec::new();
    tls12.read_to_end(&mut resp1).await.unwrap();
    let resp1_str = String::from_utf8(resp1).unwrap();
    assert!(resp1_str.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp1_str.contains("<requestid>7</requestid>"));
    assert!(resp1_str.contains("<probesrv>192.0.2.50</probesrv>"));

    // 2. SSL 3.0 with SSLv2-compatible ClientHello (0x80.. first byte)
    let mut sslv2_cfg = ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
        .unwrap()
        .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_RC4_128_SHA])
        .unwrap()
        .with_dangerous_no_certificate_verification();
    sslv2_cfg.sslv2_client_hello = true;
    let sslv2_connector = TlsConnector::new(sslv2_cfg);
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut ssl3 = sslv2_connector.connect_anonymous(tcp).await.unwrap();
    ssl3.write_all(b"GET /qos/firewall?vers=2&rqid=9&rqsc=55 HTTP/1.1\r\nHost: qos\r\n\r\n")
        .await
        .unwrap();
    ssl3.flush().await.unwrap();
    let mut resp2 = Vec::new();
    ssl3.read_to_end(&mut resp2).await.unwrap();
    let resp2_str = String::from_utf8(resp2).unwrap();
    assert!(resp2_str.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp2_str.contains("<firewall>"));
    assert!(resp2_str.contains("<requestid>9</requestid>"));

    // 3. Plaintext HTTP on the same listener
    let mut plain = TcpStream::connect(addr).await.unwrap();
    plain
        .write_all(b"GET /qos/firetype?vers=2 HTTP/1.1\r\nHost: qos\r\n\r\n")
        .await
        .unwrap();
    plain.flush().await.unwrap();
    let mut resp3 = Vec::new();
    plain.read_to_end(&mut resp3).await.unwrap();
    let resp3_str = String::from_utf8(resp3).unwrap();
    assert!(resp3_str.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp3_str.contains("<firetype><firetype>1</firetype></firetype>"));

    // 4. Fragmented TLS 1.2 ClientHello (first 2 bytes sent separately) still upgrades cleanly.
    let frag_cfg = Arc::new(
        ClientConfig::builder_with_protocol_versions(&[&version::TLS12])
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let mut frag_conn = ClientConnection::new(
        frag_cfg,
        ServerName::try_from("qos.example.invalid").unwrap(),
    )
    .unwrap();
    let mut ch_wire = Vec::new();
    while frag_conn.wants_write() {
        frag_conn.write_tls(&mut ch_wire).unwrap();
    }
    let mut frag_tcp = TcpStream::connect(addr).await.unwrap();
    frag_tcp.set_nodelay(true).unwrap();
    frag_tcp.write_all(&ch_wire[..2]).await.unwrap();
    frag_tcp.flush().await.unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await;
    frag_tcp.write_all(&ch_wire[2..]).await.unwrap();
    frag_tcp.flush().await.unwrap();
    let mut rbuf = [0u8; 4096];
    while frag_conn.is_handshaking() {
        while frag_conn.wants_write() {
            let mut out = Vec::new();
            frag_conn.write_tls(&mut out).unwrap();
            frag_tcp.write_all(&out).await.unwrap();
            frag_tcp.flush().await.unwrap();
        }
        if frag_conn.wants_read() {
            let n = frag_tcp.read(&mut rbuf).await.unwrap();
            assert!(n > 0);
            frag_conn.read_tls_bytes(&rbuf[..n]);
            frag_conn.process_new_packets().unwrap();
        }
    }
    frag_conn
        .writer()
        .write_all(b"GET /qos/firetype?vers=2 HTTP/1.1\r\nHost: qos\r\n\r\n")
        .unwrap();
    while frag_conn.wants_write() {
        let mut out = Vec::new();
        frag_conn.write_tls(&mut out).unwrap();
        frag_tcp.write_all(&out).await.unwrap();
        frag_tcp.flush().await.unwrap();
    }
    let mut resp4 = Vec::new();
    loop {
        let n = frag_tcp.read(&mut rbuf).await.unwrap();
        if n == 0 {
            let _ = frag_conn.read_tls(&mut io::empty());
            break;
        }
        frag_conn.read_tls_bytes(&rbuf[..n]);
        frag_conn.process_new_packets().unwrap();
        let mut plain_chunk = [0u8; 1024];
        loop {
            match frag_conn.reader().read(&mut plain_chunk) {
                Ok(0) => break,
                Ok(m) => resp4.extend_from_slice(&plain_chunk[..m]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => panic!("unexpected fragmented TLS read error: {e}"),
            }
        }
    }
    let resp4_str = String::from_utf8(resp4).unwrap();
    assert!(resp4_str.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp4_str.contains("<firetype><firetype>1</firetype></firetype>"));

    // 5. Non-ClientHello binary prefix starting with 0x16 is NOT misclassified as TLS.
    let mut non_tls = TcpStream::connect(addr).await.unwrap();
    non_tls
        .write_all(&[0x16, 0x00, 0x00, 0x01, 0x00, 0x02])
        .await
        .unwrap();
    non_tls.shutdown().await.unwrap();
    let mut resp5 = Vec::new();
    timeout(Duration::from_secs(2), non_tls.read_to_end(&mut resp5))
        .await
        .expect("non-ClientHello 0x16 prefix must not stall")
        .unwrap();
    let resp5_str = String::from_utf8(resp5).unwrap();
    assert!(resp5_str.starts_with("HTTP/1.1 400 Bad Request\r\n"));

    let _ = tx.send(true);
    let _ = task.await;
}
