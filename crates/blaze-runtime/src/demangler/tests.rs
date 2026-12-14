use blaze_proto::http::parse_http_head;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;

async fn send_http_get(addr: SocketAddr, req: &str) -> String {
    let mut stream = TcpStream::connect(addr).await.expect("connect demangler");
    stream.write_all(req.as_bytes()).await.expect("write req");
    stream.flush().await.expect("flush req");
    let mut resp = Vec::new();
    stream.read_to_end(&mut resp).await.expect("read resp");
    String::from_utf8(resp).expect("utf8 resp")
}

#[tokio::test]
async fn two_peer_concurrent_rendezvous_exchanges_endpoints() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let shutdown = CancellationToken::new();
    let cfg = DemanglerConfig {
        rendezvous_timeout: Duration::from_secs(2),
        ..DemanglerConfig::default()
    };
    let state = Arc::new(DemanglerState::new(cfg));
    let srv = tokio::spawn(run_demangler_listener_with_state(
        listener,
        Arc::clone(&state),
        shutdown.clone(),
    ));

    let req_a = "GET /getPeerAddress?myIP=192.0.2.10&myPort=3659&version=1.0 HTTP/1.1\r\n\
                 Host: demangler.example.invalid\r\n\
                 Cookie: sessionID=00000001-00000002\r\n\
                 \r\n";
    let req_b = "GET /getPeerAddress?myIP=192.0.2.20&myPort=3660&version=1.0 HTTP/1.1\r\n\
                 Host: demangler.example.invalid\r\n\
                 Cookie: foo=bar; sessionID=00000001-00000002\r\n\
                 \r\n";

    let (resp_a, resp_b) = tokio::join!(send_http_get(addr, req_a), send_http_get(addr, req_b));

    assert!(
        resp_a.starts_with("HTTP/1.1 200 OK\r\n"),
        "resp_a={resp_a:?}"
    );
    assert!(
        resp_a.ends_with("\r\n\r\nstatus=success\npeerIP=192.0.2.20\npeerPort=3660\n"),
        "resp_a={resp_a:?}"
    );
    assert!(
        resp_b.starts_with("HTTP/1.1 200 OK\r\n"),
        "resp_b={resp_b:?}"
    );
    assert!(
        resp_b.ends_with("\r\n\r\nstatus=success\npeerIP=192.0.2.10\npeerPort=3659\n"),
        "resp_b={resp_b:?}"
    );
    assert_eq!(state.active_sessions(), 1);

    // Retry from peer A within TTL returns peer B immediately.
    let retry_a = send_http_get(addr, req_a).await;
    assert!(
        retry_a.ends_with("\r\n\r\nstatus=success\npeerIP=192.0.2.20\npeerPort=3660\n"),
        "retry_a={retry_a:?}"
    );

    shutdown.cancel();
    srv.await.unwrap();
}

#[tokio::test]
async fn unmatched_peer_times_out_with_status_failure() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let shutdown = CancellationToken::new();
    let cfg = DemanglerConfig {
        rendezvous_timeout: Duration::from_millis(80),
        ..DemanglerConfig::default()
    };
    let srv = tokio::spawn(run_demangler_listener(listener, cfg, shutdown.clone()));

    let req = "GET /getPeerAddress?myIP=192.0.2.10&myPort=3659&version=1.0 HTTP/1.1\r\n\
               Cookie: sessionID=solo-session\r\n\
               \r\n";
    let resp = send_http_get(addr, req).await;
    assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(resp.ends_with("\r\n\r\nstatus=failure\n"), "resp={resp:?}");

    shutdown.cancel();
    srv.await.unwrap();
}

#[test]
fn session_ttl_eviction() {
    let cfg = DemanglerConfig {
        session_ttl: Duration::from_secs(60),
        ..DemanglerConfig::default()
    };
    let state = DemanglerState::new(cfg);
    let t0 = Instant::now();
    let ep1 = PeerEndpoint {
        ip: Ipv4Addr::new(192, 0, 2, 1),
        port: 3659,
    };
    let ep2 = PeerEndpoint {
        ip: Ipv4Addr::new(192, 0, 2, 2),
        port: 3660,
    };

    assert!(matches!(
        state.register_peer("s1", ep1, t0),
        RegisterOutcome::WaitForPeer(_)
    ));
    assert!(matches!(
        state.register_peer("s2", ep2, t0),
        RegisterOutcome::WaitForPeer(_)
    ));
    assert_eq!(state.active_sessions(), 2);

    assert_eq!(state.evict_expired(t0 + Duration::from_secs(59)), 0);
    assert_eq!(state.evict_expired(t0 + Duration::from_secs(60)), 2);
    assert_eq!(state.active_sessions(), 0);
}

#[test]
fn parse_and_endpoint_resolution_rules() {
    let parse_raw = |raw: &[u8]| {
        let (req, _) = parse_http_head(raw).unwrap().unwrap();
        parse_demangler_request(&req)
    };

    // Non-loopback observed TCP IP overrides reported private myIP (NAT traversal).
    let ep = resolve_peer_endpoint(
        SocketAddr::from(([198, 51, 100, 7], 54321)),
        Some(Ipv4Addr::new(192, 168, 1, 50)),
        3659,
    )
    .unwrap();
    assert_eq!(ep.ip, Ipv4Addr::new(198, 51, 100, 7));
    assert_eq!(ep.port, 3659);

    assert_eq!(
        parse_raw(b"POST /getPeerAddress HTTP/1.1\r\n\r\n"),
        Err((405, "Method Not Allowed"))
    );
    assert_eq!(
        parse_raw(b"GET /other HTTP/1.1\r\n\r\n"),
        Err((404, "Not Found"))
    );
    assert_eq!(
        parse_raw(b"GET /getPeerAddress?myPort=3659 HTTP/1.1\r\n\r\n"),
        Err((200, "OK"))
    );
    assert_eq!(
        parse_raw(b"GET /getPeerAddress?myPort=0 HTTP/1.1\r\nCookie: sessionID=abc\r\n\r\n"),
        Err((200, "OK"))
    );
    assert_eq!(
        format_get_peer_address_url(
            "demangler.example.invalid",
            17502,
            Ipv4Addr::new(192, 0, 2, 10),
            3659
        ),
        "http://demangler.example.invalid:17502/getPeerAddress?myIP=192.0.2.10&myPort=3659&version=1.0"
    );
}

#[tokio::test]
async fn post_connection_status_returns_200_ok() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let shutdown = CancellationToken::new();
    let srv = tokio::spawn(run_demangler_listener(
        listener,
        DemanglerConfig::default(),
        shutdown.clone(),
    ));

    let body = "sessionID=00000001-00000002&status=success";
    let req = format!(
        "POST /connectionStatus HTTP/1.1\r\n\
         Host: demangler.example.invalid\r\n\
         Cookie: sessionID=00000001-00000002\r\n\
         Content-Length: {}\r\n\
         \r\n\
         {}",
        body.len(),
        body
    );
    let resp = send_http_get(addr, &req).await;
    assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"), "resp={resp:?}");
    assert!(resp.ends_with("\r\n\r\nstatus=success\n"), "resp={resp:?}");

    shutdown.cancel();
    srv.await.unwrap();
}
