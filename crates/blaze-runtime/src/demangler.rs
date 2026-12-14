//! DirtySDK `ProtoMangle` plaintext HTTP NAT-traversal rendezvous responder.
//!
//! Legacy DirtySDK 8.x (`ProtoMangle`) peers behind NAT exchange their observed UDP endpoints by
//! issuing concurrent plaintext HTTP `GET` requests to `/getPeerAddress`:
//!
//! ```text
//! GET /getPeerAddress?myIP=192.0.2.10&myPort=3659&version=1.0 HTTP/1.1
//! Host: demangler.example.invalid
//! Cookie: sessionID=00000001-00000002
//! ```
//!
//! Both peers share the same `Cookie: sessionID=...` token. Once both endpoints arrive within the
//! rendezvous window, each receives:
//!
//! ```text
//! status=success
//! peerIP=<other_peer_ipv4>
//! peerPort=<other_peer_udp_port>
//! ```
//!
//! If no peer arrives before timeout or parameters are invalid, the server responds with
//! `status=failure\n`.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use blaze_proto::http::HttpHead;
use parking_lot::Mutex;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::time::{MissedTickBehavior, timeout};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info, warn};

use crate::http::{read_http_request, write_http_response};
use crate::util::{
    ACCEPT_ERROR_BACKOFF, AcceptErrorAction, classify_accept_error, display_local_addr,
};

const MAX_HTTP_HEADER_BYTES: usize = 8 * 1024;
const MAX_SESSION_ID_BYTES: usize = 128;

const DEFAULT_DEMANGLER_SESSION_TTL: Duration = Duration::from_secs(60);
const DEFAULT_DEMANGLER_RENDEZVOUS_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_DEMANGLER_IO_TIMEOUT: Duration = Duration::from_secs(5);
const FAILURE_BODY: &str = "status=failure\n";

/// Configuration for [`run_demangler_listener`].
#[derive(Debug, Clone)]
pub struct DemanglerConfig {
    /// Time-to-live after the last update before a session entry is evicted (`60s` default).
    pub session_ttl: Duration,
    /// Maximum time the first peer waits for its counterpart before receiving `status=failure`.
    pub rendezvous_timeout: Duration,
    /// Socket read/write timeout for HTTP headers and response writes.
    pub io_timeout: Duration,
}

impl Default for DemanglerConfig {
    fn default() -> Self {
        Self {
            session_ttl: DEFAULT_DEMANGLER_SESSION_TTL,
            rendezvous_timeout: DEFAULT_DEMANGLER_RENDEZVOUS_TIMEOUT,
            io_timeout: DEFAULT_DEMANGLER_IO_TIMEOUT,
        }
    }
}

/// Resolved UDP endpoint advertised to the remote peer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PeerEndpoint {
    pub ip: Ipv4Addr,
    pub port: u16,
}

struct SessionEntry {
    updated_at: Instant,
    peer_a: PeerEndpoint,
    peer_b: Option<PeerEndpoint>,
    peer_b_tx: watch::Sender<Option<PeerEndpoint>>,
}

enum RegisterOutcome {
    MatchedImmediately(PeerEndpoint),
    WaitForPeer(watch::Receiver<Option<PeerEndpoint>>),
}

/// Thread-safe, TTL-evicting rendezvous table for DirtySDK `ProtoMangle` peers.
pub(crate) struct DemanglerState {
    config: DemanglerConfig,
    sessions: Mutex<HashMap<String, SessionEntry>>,
}

impl DemanglerState {
    pub(crate) fn new(config: DemanglerConfig) -> Self {
        Self {
            config,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    #[cfg(test)]
    pub(crate) fn active_sessions(&self) -> usize {
        self.sessions.lock().len()
    }

    pub(crate) fn evict_expired(&self, now: Instant) -> usize {
        let ttl = self.config.session_ttl;
        let mut map = self.sessions.lock();
        let before = map.len();
        map.retain(|_, entry| now.saturating_duration_since(entry.updated_at) < ttl);
        before - map.len()
    }

    fn register_peer(&self, session_id: &str, mine: PeerEndpoint, now: Instant) -> RegisterOutcome {
        let ttl = self.config.session_ttl;
        let mut map = self.sessions.lock();
        map.retain(|_, entry| now.saturating_duration_since(entry.updated_at) < ttl);

        if let Some(entry) = map.get_mut(session_id) {
            entry.updated_at = now;
            if let Some(peer_b) = entry.peer_b {
                if mine == entry.peer_a {
                    return RegisterOutcome::MatchedImmediately(peer_b);
                }
                return RegisterOutcome::MatchedImmediately(entry.peer_a);
            }
            if mine == entry.peer_a {
                return RegisterOutcome::WaitForPeer(entry.peer_b_tx.subscribe());
            }
            entry.peer_b = Some(mine);
            let _ = entry.peer_b_tx.send(Some(mine));
            return RegisterOutcome::MatchedImmediately(entry.peer_a);
        }

        let (peer_b_tx, peer_b_rx) = watch::channel(None);
        map.insert(
            session_id.to_owned(),
            SessionEntry {
                updated_at: now,
                peer_a: mine,
                peer_b: None,
                peer_b_tx,
            },
        );
        RegisterOutcome::WaitForPeer(peer_b_rx)
    }

    async fn rendezvous(
        &self,
        session_id: &str,
        mine: PeerEndpoint,
        shutdown: &CancellationToken,
    ) -> Option<PeerEndpoint> {
        let mut rx = match self.register_peer(session_id, mine, Instant::now()) {
            RegisterOutcome::MatchedImmediately(peer) => return Some(peer),
            RegisterOutcome::WaitForPeer(rx) => rx,
        };

        tokio::select! {
            _ = shutdown.cancelled() => None,
            res = timeout(self.config.rendezvous_timeout, rx.wait_for(|v| v.is_some())) => {
                match res {
                    Ok(Ok(guard)) => *guard,
                    _ => None,
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedDemanglerRequest {
    pub session_id: String,
    pub reported_ip: Option<Ipv4Addr>,
    pub port: u16,
    pub version: Option<String>,
}

/// Format a DirtySDK `ProtoMangle` `/getPeerAddress` URL for tests or diagnostics.
pub fn format_get_peer_address_url(
    host: &str,
    http_port: u16,
    my_ip: Ipv4Addr,
    my_port: u16,
) -> String {
    format!("http://{host}:{http_port}/getPeerAddress?myIP={my_ip}&myPort={my_port}&version=1.0")
}

fn format_success_body(peer: PeerEndpoint) -> String {
    format!(
        "status=success\npeerIP={}\npeerPort={}\n",
        peer.ip, peer.port
    )
}

pub(crate) fn resolve_peer_endpoint(
    tcp_peer: SocketAddr,
    reported_ip: Option<Ipv4Addr>,
    port: u16,
) -> Option<PeerEndpoint> {
    if port == 0 {
        return None;
    }
    let observed_v4 = match tcp_peer.ip() {
        IpAddr::V4(v4) => Some(v4),
        IpAddr::V6(v6) => v6.to_ipv4_mapped(),
    };
    let ip = match observed_v4 {
        Some(v4) if !v4.is_loopback() && !v4.is_unspecified() => v4,
        other => reported_ip
            .filter(|ip| !ip.is_unspecified())
            .or(other)
            .unwrap_or(Ipv4Addr::LOCALHOST),
    };
    Some(PeerEndpoint { ip, port })
}

pub(crate) fn parse_demangler_request(
    req: &HttpHead,
) -> Result<ParsedDemanglerRequest, (u16, &'static str)> {
    if !req.method.eq_ignore_ascii_case("GET") {
        return Err((405, "Method Not Allowed"));
    }

    let (path, query) = req.target.split_once('?').unwrap_or((&req.target, ""));
    if !path.eq_ignore_ascii_case("/getPeerAddress") {
        return Err((404, "Not Found"));
    }

    let mut reported_ip: Option<Ipv4Addr> = None;
    let mut port: u16 = 0;
    let mut version: Option<String> = None;
    let mut query_session_id: Option<String> = None;

    for (k, v) in query.split('&').filter_map(|p| p.split_once('=')) {
        if k.eq_ignore_ascii_case("myIP") {
            if let Ok(ip) = v.parse::<Ipv4Addr>() {
                reported_ip = Some(ip);
            }
        } else if k.eq_ignore_ascii_case("myPort") {
            if let Ok(p) = v.parse::<u16>() {
                port = p;
            }
        } else if k.eq_ignore_ascii_case("version") {
            version = Some(v.to_owned());
        } else if k.eq_ignore_ascii_case("sessionID") && !v.is_empty() {
            query_session_id = Some(v.to_owned());
        }
    }

    let cookie_session_id = req.headers_named("cookie").find_map(|val| {
        val.split(';').find_map(|pair| {
            let (ck, cv) = pair.trim().split_once('=')?;
            if ck.trim().eq_ignore_ascii_case("sessionID") {
                let trimmed = cv.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_owned())
            } else {
                None
            }
        })
    });

    let session_id = cookie_session_id
        .or(query_session_id)
        .filter(|id| is_valid_session_id(id))
        .ok_or((200, "OK"))?;

    if port == 0 {
        return Err((200, "OK"));
    }

    Ok(ParsedDemanglerRequest {
        session_id,
        reported_ip,
        port,
        version,
    })
}

fn is_valid_session_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_SESSION_ID_BYTES && id.bytes().all(|b| b.is_ascii_graphic())
}

/// Run the DirtySDK `ProtoMangle` plaintext HTTP rendezvous listener until `shutdown` is cancelled.
pub async fn run_demangler_listener(
    listener: TcpListener,
    config: DemanglerConfig,
    shutdown: CancellationToken,
) {
    let state = Arc::new(DemanglerState::new(config));
    run_demangler_listener_with_state(listener, state, shutdown).await;
}

pub(crate) async fn run_demangler_listener_with_state(
    listener: TcpListener,
    state: Arc<DemanglerState>,
    shutdown: CancellationToken,
) {
    info!(
        role = "demangler_http",
        listen = %display_local_addr(listener.local_addr()),
        session_ttl_secs = state.config.session_ttl.as_secs(),
        "DirtySDK ProtoMangle HTTP demangler listener ready"
    );

    let sweep_period =
        (state.config.session_ttl / 2).clamp(Duration::from_secs(1), Duration::from_secs(30));
    let mut sweep_interval = tokio::time::interval(sweep_period);
    sweep_interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
    sweep_interval.tick().await;

    loop {
        tokio::select! {
            _ = shutdown.cancelled() => {
                info!(role = "demangler_http", "DirtySDK ProtoMangle HTTP demangler shutting down");
                break;
            }
            _ = sweep_interval.tick() => {
                let evicted = state.evict_expired(Instant::now());
                if evicted > 0 {
                    debug!(role = "demangler_http", evicted, "Evicted expired demangler sessions");
                }
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, peer)) => {
                        let st = Arc::clone(&state);
                        let tok = shutdown.clone();
                        tokio::spawn(async move {
                            handle_demangler_conn(stream, peer, st, tok).await;
                        });
                    }
                    Err(e) => match classify_accept_error(&e) {
                        AcceptErrorAction::RetryNow => {
                            debug!(role = "demangler_http", error = %e, "transient Demangler HTTP accept error");
                        }
                        AcceptErrorAction::Backoff => {
                            warn!(role = "demangler_http", error = %e, "Demangler HTTP accept resource limit reached; backing off");
                            tokio::select! {
                                _ = shutdown.cancelled() => break,
                                () = tokio::time::sleep(ACCEPT_ERROR_BACKOFF) => {}
                            }
                        }
                        AcceptErrorAction::Fatal => {
                            error!(role = "demangler_http", error = %e, "fatal Demangler HTTP accept error; stopping listener");
                            break;
                        }
                    },
                }
            }
        }
    }
}

async fn handle_demangler_conn(
    mut stream: TcpStream,
    peer: SocketAddr,
    state: Arc<DemanglerState>,
    shutdown: CancellationToken,
) {
    let _ = stream.set_nodelay(true);
    serve_demangler_http(&mut stream, peer, &state, &shutdown).await;
}

pub(crate) fn is_connection_status_post(req: &HttpHead) -> bool {
    let (path, _) = req.target.split_once('?').unwrap_or((&req.target, ""));
    req.method.eq_ignore_ascii_case("POST") && path.eq_ignore_ascii_case("/connectionStatus")
}

async fn serve_demangler_http<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    peer: SocketAddr,
    state: &DemanglerState,
    shutdown: &CancellationToken,
) {
    let read_res = tokio::select! {
        _ = shutdown.cancelled() => return,
        res = read_http_request(
            stream,
            Vec::new(),
            MAX_HTTP_HEADER_BYTES,
            true,
            state.config.io_timeout,
        ) => res,
    };

    let Ok(Some(http_req)) = read_res else {
        return;
    };

    let (status, reason, body) = if is_connection_status_post(&http_req.head) {
        debug!(
            role = "demangler_http",
            %peer,
            body_bytes = http_req.body.len(),
            "DEMANGLER_CONNECTION_STATUS_ACK"
        );
        (200, "OK", "status=success\n".to_owned())
    } else {
        match parse_demangler_request(&http_req.head) {
            Ok(req) => match resolve_peer_endpoint(peer, req.reported_ip, req.port) {
                Some(mine) => {
                    debug!(
                        role = "demangler_http",
                        %peer,
                        session_id = %req.session_id,
                        my_ip = %mine.ip,
                        my_port = mine.port,
                        "DEMANGLER_RENDEZVOUS_BEGIN"
                    );
                    match state.rendezvous(&req.session_id, mine, shutdown).await {
                        Some(other) => {
                            debug!(
                                role = "demangler_http",
                                %peer,
                                session_id = %req.session_id,
                                peer_ip = %other.ip,
                                peer_port = other.port,
                                "DEMANGLER_RENDEZVOUS_MATCHED"
                            );
                            (200, "OK", format_success_body(other))
                        }
                        None => (200, "OK", FAILURE_BODY.to_owned()),
                    }
                }
                None => (200, "OK", FAILURE_BODY.to_owned()),
            },
            Err((code, reason)) => (code, reason, FAILURE_BODY.to_owned()),
        }
    };

    let _ = write_http_response(
        stream,
        status,
        reason,
        "text/plain",
        body.as_bytes(),
        state.config.io_timeout,
        "demangler HTTP write timeout",
    )
    .await;
}

#[cfg(test)]
mod tests;
