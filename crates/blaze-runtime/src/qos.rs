//! DirtySDK QoS HTTP/HTTPS and UDP probe responders.
//!
//! Supports both:
//! - Blaze 3.x path-routed XML (`/qos/qos`, `/qos/firewall`, `/qos/firetype`)
//! - Blaze 14.x compact `<qos>` XML with automatic TLS `ClientHello` detection on the HTTP port
//!   via [`legacy_tls::is_client_hello_prefix`].

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use legacy_tls::tokio::TlsAcceptor;
use legacy_tls::{CLIENT_HELLO_PEEK_LEN, is_client_hello_prefix};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::watch;
use tokio::time::{Instant, timeout};
use tracing::{debug, error, info, warn};

use crate::http::{HttpReadError, read_http_request, write_http_response};
use crate::util::{
    ACCEPT_ERROR_BACKOFF, AcceptErrorAction, classify_accept_error, display_local_addr,
    select_or_shutdown,
};

const MAX_HTTP_HEADER_BYTES: usize = 8 * 1024;
const MAX_UDP_PACKET_BYTES: usize = 2048;

/// Default upload bandwidth (bits/sec) reported in legacy DirtySDK QoS UDP bandwidth replies.
pub(crate) const DEFAULT_QOS_BANDWIDTH_UP_BPS: u32 = 1_000_000;

/// UDP probe handling mode for [`run_qos_udp_listener_with_mode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QosUdpMode {
    /// Blaze 3.x / DirtySDK 8.x `QosApi`:
    /// - 8-byte firewall burst (`[reqid, reqsecret]`): recorded without echoing.
    /// - 20-byte latency probe (`reqid < 2`): 30-byte reply appending external IPv4 (4B),
    ///   external port (2B BE), and service data length `0` (4B BE) so `QosApi` does not
    ///   drop a 20-byte reply as an incoming peer request.
    /// - Bandwidth probe (`len >= 20`, `reqid >= 2`): 1-based sequence conversion + upload bps.
    LegacyDirtySdk,
    /// Blaze 14.x DirtySDK `QosApi`: packets of length `12..=1394` echo back with the peer's
    /// observed IPv4 address (4 bytes) and big-endian port (2 bytes) appended.
    AppendPeerAddr,
    /// Raw verbatim echo of every non-empty datagram.
    RawEcho,
}

/// XML payload style expected by the game's DirtySDK QoS client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QosXmlStyle {
    /// Blaze 3.x DirtySDK `QosApi` paths (`/qos/qos?qtyp={1,2}`, `/qos/firewall?nint={1,2}`,
    /// `/qos/firetype`): distinguishes latency (`qtyp=1`, `requestid < 2`) vs bandwidth (`qtyp=2`,
    /// `requestid >= 2`) probes and encodes `/qos/firewall` `<ips>` as decimal `u32` (`XmlGetInteger`).
    LegacyPaths,
    /// Blaze 14.x DirtySDK `QosApi` compact `<qos>` response with `<qosip>` as big-endian `u32`.
    CompactQosIp,
}

/// Configuration for [`run_qos_http_listener`].
#[derive(Debug, Clone)]
pub struct QosServerConfig {
    pub advertise_ip: Ipv4Addr,
    pub advertise_port: u16,
    pub xml_style: QosXmlStyle,
    /// Optional `legacy-tls` acceptor. When set, incoming TCP connections whose peeked
    /// [`CLIENT_HELLO_PEEK_LEN`]-byte prefix satisfies [`is_client_hello_prefix`] (standard
    /// SSL 3.0 / TLS 1.x or SSLv2-compatible `ClientHello`) are automatically upgraded to TLS;
    /// plaintext HTTP remains accepted.
    pub tls: Option<TlsAcceptor>,
    pub handshake_timeout: Duration,
    pub io_timeout: Duration,
}

impl QosServerConfig {
    pub fn legacy_http(advertise_ip: Ipv4Addr, advertise_port: u16) -> Self {
        Self {
            advertise_ip,
            advertise_port,
            xml_style: QosXmlStyle::LegacyPaths,
            tls: None,
            handshake_timeout: Duration::from_secs(10),
            io_timeout: Duration::from_secs(10),
        }
    }

    pub fn compact_http_or_tls(
        advertise_ip: Ipv4Addr,
        advertise_port: u16,
        tls: Option<TlsAcceptor>,
    ) -> Self {
        Self {
            advertise_ip,
            advertise_port,
            xml_style: QosXmlStyle::CompactQosIp,
            tls,
            handshake_timeout: Duration::from_secs(10),
            io_timeout: Duration::from_secs(5),
        }
    }
}

/// Build the HTTP status, reason, content type, and XML body for a DirtySDK QoS HTTP request.
pub(crate) fn build_qos_xml_response(
    target_or_path: &str,
    advertise_ip: Ipv4Addr,
    advertise_port: u16,
    style: QosXmlStyle,
) -> (u16, &'static str, &'static str, String) {
    let (path, query) = target_or_path
        .split_once('?')
        .unwrap_or((target_or_path, ""));
    let mut rqid: Option<u32> = None;
    let mut rqsc: u32 = 0;
    let mut qtyp: u32 = 1;
    let mut nint: u32 = 2;

    for (k, v) in query.split('&').filter_map(|p| p.split_once('=')) {
        if k.eq_ignore_ascii_case("rqid") {
            if let Ok(parsed) = v.parse() {
                rqid = Some(parsed);
            }
        } else if k.eq_ignore_ascii_case("rqsc") {
            if let Ok(parsed) = v.parse() {
                rqsc = parsed;
            }
        } else if k.eq_ignore_ascii_case("qtyp") {
            if let Ok(parsed) = v.parse() {
                qtyp = parsed;
            }
        } else if k.eq_ignore_ascii_case("nint")
            && let Ok(parsed) = v.parse::<u32>()
        {
            nint = parsed.clamp(1, 2);
        }
    }

    let ip_u32 = u32::from(advertise_ip);

    match (style, path) {
        (QosXmlStyle::LegacyPaths, "/qos/qos") => {
            // DirtySDK 8.x `QosApi` dispatches UDP replies with `requestid < 2`
            // to the latency handler and `requestid >= 2` to the bandwidth handler.
            let (req_id, num_probes, probe_size) = if qtyp == 2 {
                (rqid.filter(|&id| id >= 2).unwrap_or(2), 4u32, 1200u32)
            } else {
                (rqid.filter(|&id| id < 2).unwrap_or(1), 2u32, 64u32)
            };
            (
                200,
                "OK",
                "text/xml",
                format!(
                    "<qos><numprobes>{num_probes}</numprobes><probesize>{probe_size}</probesize><qosport>{advertise_port}</qosport><probesrv>{advertise_ip}</probesrv><requestid>{req_id}</requestid><reqsecret>{rqsc}</reqsecret></qos>"
                ),
            )
        }
        (QosXmlStyle::CompactQosIp, "/qos/qos") => {
            let req_id = rqid.unwrap_or(1);
            (
                200,
                "OK",
                "text/xml",
                format!(
                    "<qos>\n\
                       <numprobes>5</numprobes>\n\
                       <qosport>{advertise_port}</qosport>\n\
                       <probesize>1200</probesize>\n\
                       <qosip>{ip_u32}</qosip>\n\
                       <probesrv>{advertise_ip}</probesrv>\n\
                       <requestid>{req_id}</requestid>\n\
                       <reqsecret>{rqsc}</reqsecret>\n\
                     </qos>\n"
                ),
            )
        }
        (_, "/qos/firewall") => {
            // DirtySDK `QosApi` parses `.ips.ips` via `XmlGetInteger`, requiring decimal `u32`
            // (`u32::from(advertise_ip)`) rather than dotted-quad IPv4 text.
            let req_id = rqid.unwrap_or(1);
            let mut ips_xml = String::new();
            let mut ports_xml = String::new();
            for _ in 0..nint {
                ips_xml.push_str(&format!("<ips>{ip_u32}</ips>"));
                ports_xml.push_str(&format!("<ports>{advertise_port}</ports>"));
            }
            (
                200,
                "OK",
                "text/xml",
                format!(
                    "<firewall><numinterfaces>{nint}</numinterfaces><ips>{ips_xml}</ips><ports>{ports_xml}</ports><requestid>{req_id}</requestid><reqsecret>{rqsc}</reqsecret></firewall>"
                ),
            )
        }
        (_, "/qos/firetype") => (
            200,
            "OK",
            "text/xml",
            "<firetype><firetype>1</firetype></firetype>".to_owned(),
        ),
        _ => (404, "Not Found", "text/plain", "not found".to_owned()),
    }
}

/// Run the DirtySDK QoS HTTP (and optional auto-detected HTTPS) listener.
pub async fn run_qos_http_listener(
    listener: TcpListener,
    config: Arc<QosServerConfig>,
    mut shutdown: Option<watch::Receiver<bool>>,
) {
    info!(
        role = "qos_http",
        listen = %display_local_addr(listener.local_addr()),
        tls_autodetect = config.tls.is_some(),
        "DirtySDK QoS HTTP listener ready"
    );

    while let Some(accepted) = select_or_shutdown(&mut shutdown, listener.accept()).await {
        match accepted {
            Ok((stream, peer)) => {
                let cfg = Arc::clone(&config);
                tokio::spawn(async move {
                    handle_qos_http_conn(stream, peer, cfg).await;
                });
            }
            Err(e) => match classify_accept_error(&e) {
                AcceptErrorAction::RetryNow => {
                    debug!(role = "qos_http", error = %e, "transient QoS HTTP accept error");
                }
                AcceptErrorAction::Backoff => {
                    warn!(role = "qos_http", error = %e, "QoS HTTP accept resource limit reached; backing off");
                    if select_or_shutdown(&mut shutdown, tokio::time::sleep(ACCEPT_ERROR_BACKOFF))
                        .await
                        .is_none()
                    {
                        break;
                    }
                }
                AcceptErrorAction::Fatal => {
                    error!(role = "qos_http", error = %e, "fatal QoS HTTP accept error; stopping listener");
                    break;
                }
            },
        }
    }
}

fn might_be_partial_client_hello(buf: &[u8]) -> bool {
    match buf {
        [0x16] | [0x16, 0x03] => true,
        [b0] | [b0, _] | [b0, _, 0x01] if (b0 & 0x80) != 0 => true,
        _ => false,
    }
}

async fn peek_is_client_hello(stream: &TcpStream, io_timeout: Duration) -> Option<bool> {
    let mut peek_buf = [0u8; CLIENT_HELLO_PEEK_LEN];
    let n = match timeout(io_timeout, stream.peek(&mut peek_buf)).await {
        Ok(Ok(0)) | Ok(Err(_)) | Err(_) => return None,
        Ok(Ok(n)) => n,
    };
    if is_client_hello_prefix(&peek_buf[..n]) {
        return Some(true);
    }
    if !might_be_partial_client_hello(&peek_buf[..n]) {
        return Some(false);
    }

    let deadline = Instant::now() + io_timeout.min(Duration::from_millis(50));
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Some(false);
        }
        tokio::time::sleep(remaining.min(Duration::from_millis(5))).await;
        let n = match timeout(io_timeout, stream.peek(&mut peek_buf)).await {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => return None,
            Ok(Ok(n)) => n,
        };
        if is_client_hello_prefix(&peek_buf[..n]) {
            return Some(true);
        }
        if !might_be_partial_client_hello(&peek_buf[..n]) {
            return Some(false);
        }
    }
}

async fn handle_qos_http_conn(mut stream: TcpStream, peer: SocketAddr, cfg: Arc<QosServerConfig>) {
    let _ = stream.set_nodelay(true);

    if let Some(ref acceptor) = cfg.tls {
        let Some(is_tls) = peek_is_client_hello(&stream, cfg.io_timeout).await else {
            return;
        };
        if is_tls {
            let mut tls = match timeout(cfg.handshake_timeout, acceptor.accept(stream)).await {
                Ok(Ok(s)) => s,
                Ok(Err(e))
                    if e.kind() == io::ErrorKind::UnexpectedEof
                        && legacy_tls::Error::from_io(&e).is_none() =>
                {
                    debug!(role = "qos_http", %peer, "QoS TLS peer closed during handshake");
                    return;
                }
                Ok(Err(e)) => {
                    let tls_err = legacy_tls::Error::from_io(&e);
                    let client_rejected_cert = matches!(
                        tls_err,
                        Some(legacy_tls::Error::ClientRejectedCertificate { .. })
                    );
                    debug!(
                        role = "qos_http",
                        %peer,
                        client_rejected_cert,
                        tls_error = ?tls_err,
                        error = %e,
                        "QoS TLS handshake failed"
                    );
                    return;
                }
                Err(_) => {
                    debug!(role = "qos_http", %peer, "QoS TLS handshake timed out");
                    return;
                }
            };
            serve_qos_http(&mut tls, peer, true, &cfg).await;
            let _ = timeout(cfg.io_timeout, tls.shutdown()).await;
            return;
        }
    }

    serve_qos_http(&mut stream, peer, false, &cfg).await;
}

async fn serve_qos_http<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    peer: SocketAddr,
    tls: bool,
    cfg: &QosServerConfig,
) {
    let target = match read_http_request(
        stream,
        Vec::new(),
        MAX_HTTP_HEADER_BYTES,
        false,
        cfg.io_timeout,
    )
    .await
    {
        Ok(Some(req)) => req.head.target,
        Ok(None) => return,
        Err(HttpReadError::BadRequest(_)) => {
            let _ = write_http_response(
                stream,
                400,
                "Bad Request",
                "text/plain",
                b"Bad Request\n",
                cfg.io_timeout,
                "QoS write timeout",
            )
            .await;
            return;
        }
        Err(HttpReadError::PayloadTooLarge) => {
            let _ = write_http_response(
                stream,
                413,
                "Payload Too Large",
                "text/plain",
                b"Payload Too Large\n",
                cfg.io_timeout,
                "QoS write timeout",
            )
            .await;
            return;
        }
        Err(_) => return,
    };

    let (status, reason, ct, body) =
        build_qos_xml_response(&target, cfg.advertise_ip, cfg.advertise_port, cfg.xml_style);
    info!(
        role = "qos_http",
        %peer,
        tls,
        path = target.split('?').next().unwrap_or(""),
        status,
        "QOS_HTTP_PROBE"
    );

    let _ = write_http_response(
        stream,
        status,
        reason,
        ct,
        body.as_bytes(),
        cfg.io_timeout,
        "QoS write timeout",
    )
    .await;
}

pub(crate) fn build_legacy_qos_udp_reply(packet: &[u8], peer: SocketAddr) -> Option<Vec<u8>> {
    build_legacy_qos_udp_reply_with_options(packet, peer, &[], DEFAULT_QOS_BANDWIDTH_UP_BPS)
}

pub(crate) fn build_legacy_qos_udp_reply_with_options(
    packet: &[u8],
    peer: SocketAddr,
    extra_data: &[u8],
    bandwidth_up_bps: u32,
) -> Option<Vec<u8>> {
    // 8-byte firewall burst (`[requestid_be(4), reqsecret_be(4)]`): record only, never echo.
    if packet.len() == 8 {
        let req_id = u32::from_be_bytes([packet[0], packet[1], packet[2], packet[3]]);
        let req_secret = u32::from_be_bytes([packet[4], packet[5], packet[6], packet[7]]);
        debug!(
            role = "qos_udp",
            %peer,
            req_id,
            req_secret,
            "QOS_UDP_FIREWALL_BURST_RECORDED"
        );
        return None;
    }

    if packet.len() < 20 {
        return None;
    }

    let req_id = u32::from_be_bytes([packet[4], packet[5], packet[6], packet[7]]);
    if req_id < 2 {
        // Latency probe reply: MUST be `0x1e + extra.len()` (>= 30 bytes) so DirtySDK `QosApi`
        // (`if (len != 0x14) break;`) does not misclassify it as an incoming 20-byte request.
        let extra = &extra_data[..extra_data.len().min(256)];
        let mut reply = Vec::with_capacity(0x1e + extra.len());
        reply.extend_from_slice(&packet[..20]);
        let peer_v4 = match peer.ip() {
            IpAddr::V4(v4) => v4,
            IpAddr::V6(_) => Ipv4Addr::UNSPECIFIED,
        };
        reply.extend_from_slice(&peer_v4.octets());
        reply.extend_from_slice(&peer.port().to_be_bytes());
        reply.extend_from_slice(&(extra.len() as u32).to_be_bytes());
        reply.extend_from_slice(extra);
        Some(reply)
    } else {
        // Bandwidth probe reply (`QosApi`): `[uId(4), reqid(4), reqsecret(4), seq(4), total(4), up_bps(4), ...]`.
        // Client sends 0-based probe index (`0..numprobes`); `_QosApiRecvCB` checks 1-based `seq == total`.
        let out_len = packet.len().clamp(30, MAX_UDP_PACKET_BYTES);
        let mut reply = vec![0u8; out_len];
        reply[..12].copy_from_slice(&packet[..12]);
        let raw_seq = u32::from_be_bytes([packet[12], packet[13], packet[14], packet[15]]);
        let raw_total = u32::from_be_bytes([packet[16], packet[17], packet[18], packet[19]]);
        let total = raw_total.max(1);
        let seq = raw_seq.saturating_add(1).min(total);
        reply[12..16].copy_from_slice(&seq.to_be_bytes());
        reply[16..20].copy_from_slice(&total.to_be_bytes());
        reply[20..24].copy_from_slice(&bandwidth_up_bps.to_be_bytes());
        Some(reply)
    }
}

/// Run the DirtySDK QoS UDP probe responder.
///
/// - When `append_peer_addr` is `true` (Blaze 14.x), delegates to [`QosUdpMode::AppendPeerAddr`].
/// - When `append_peer_addr` is `false` (Blaze 3.x), delegates to [`QosUdpMode::LegacyDirtySdk`].
pub async fn run_qos_udp_listener(
    socket: UdpSocket,
    append_peer_addr: bool,
    shutdown: Option<watch::Receiver<bool>>,
) {
    let mode = if append_peer_addr {
        QosUdpMode::AppendPeerAddr
    } else {
        QosUdpMode::LegacyDirtySdk
    };
    run_qos_udp_listener_with_mode(socket, mode, shutdown).await;
}

/// Run the DirtySDK QoS UDP probe responder with an explicit [`QosUdpMode`].
pub async fn run_qos_udp_listener_with_mode(
    socket: UdpSocket,
    mode: QosUdpMode,
    mut shutdown: Option<watch::Receiver<bool>>,
) {
    info!(
        role = "qos_udp",
        listen = %display_local_addr(socket.local_addr()),
        ?mode,
        "DirtySDK QoS UDP probe responder ready"
    );

    let mut buf = [0u8; MAX_UDP_PACKET_BYTES];
    while let Some(recv) = select_or_shutdown(&mut shutdown, socket.recv_from(&mut buf)).await {
        match recv {
            Ok((0, _)) => continue,
            Ok((len, peer)) => {
                debug!(role = "qos_udp", %peer, bytes = len, ?mode, "QOS_UDP_PROBE");
                match mode {
                    QosUdpMode::LegacyDirtySdk => {
                        if let Some(reply) = build_legacy_qos_udp_reply(&buf[..len], peer)
                            && let Err(e) = socket.send_to(&reply, peer).await
                        {
                            warn!(role = "qos_udp", %peer, error = %e, "failed sending legacy QoS UDP reply");
                        }
                    }
                    QosUdpMode::AppendPeerAddr => {
                        let reply_len = if (12..=1394).contains(&len)
                            && let IpAddr::V4(v4) = peer.ip()
                        {
                            buf[len..len + 4].copy_from_slice(&v4.octets());
                            buf[len + 4..len + 6].copy_from_slice(&peer.port().to_be_bytes());
                            len + 6
                        } else {
                            len
                        };
                        if let Err(e) = socket.send_to(&buf[..reply_len], peer).await {
                            warn!(role = "qos_udp", %peer, error = %e, "failed echoing QoS UDP probe");
                        }
                    }
                    QosUdpMode::RawEcho => {
                        if let Err(e) = socket.send_to(&buf[..len], peer).await {
                            warn!(role = "qos_udp", %peer, error = %e, "failed echoing QoS UDP probe");
                        }
                    }
                }
            }
            Err(e) => warn!(role = "qos_udp", error = %e, "QoS UDP recv_from failed"),
        }
    }
}

#[cfg(test)]
mod tests;
