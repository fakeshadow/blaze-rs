//! Generic Blaze Redirector listener over plaintext TCP or ProtoSSL, supporting:
//! - Blaze 2.x raw `Fire1` Redirector (`component = 0x0005, command = 0x0001`, fixed-width Heat2)
//! - Blaze 3.x raw `Fire1` Redirector (`component = 0x0005, command = 0x0001`)
//! - Blaze 14.x HTTP/1.1 (`POST /redirector/getServerInstance` XML/JSON/Heat2, `GET *cacertificates*`)
//!   with automatic raw `Fire2` fallback.

use std::fmt;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use blaze_proto::heat2::{
    Heat2EncodeOptions, TdfStruct, TdfValue, decode_tdf_root, encode_tdf_root_with_options,
};
use blaze_proto::redirector_http::{
    ParsedServerInstanceRequest, RedirectorWireFormat, build_server_instance_info_tdf,
    contains_ascii_ci, encode_server_instance_error_json, encode_server_instance_error_xml,
    encode_server_instance_info_json_full, encode_server_instance_info_xml_full,
    parse_server_instance_request,
};
use blaze_proto::v2_11::{
    self, TdfMessage as V2TdfMessage, redirector as v2_redir, tags as v2_tags,
};
use blaze_proto::v3_15::{component, error as v3_err, redirector as v3_redir};
use blaze_proto::v3_19::{error as v3_19_err, redirector as v3_19_redir};
use blaze_proto::v14_2::{blaze_err as v14_err, component as v14_comp, redirector as v14_redir};
use blaze_proto::{BlazeDialect, Fire1Frame, Fire2Dialect, Fire2Frame, MsgType};
use bytes::{Bytes, BytesMut};
use legacy_tls::tokio::TlsAcceptor;
use thiserror::Error;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Instant, timeout, timeout_at};
use tokio_util::codec::{Decoder, Encoder};
use tracing::{debug, error, info, warn};

use crate::codec::{DialectCodec, Fire2Codec};
use crate::http::{HttpReadError, read_http_request, write_http_response};
use crate::util::{
    ACCEPT_ERROR_BACKOFF, AcceptErrorAction, classify_accept_error, display_local_addr,
    write_all_flush_timeout,
};

const MIN_HTTP_REQ_BYTES: usize = 4_096;
const MAX_PRE_REQUEST_PINGS: usize = 8;

/// Fatal error returned by [`run_redirector_listener`].
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum RedirectError {
    /// Fatal [`TcpListener::accept`](tokio::net::TcpListener::accept) error on the listener socket.
    #[error("fatal Redirector TCP accept error on {listen}: {source}")]
    Accept {
        listen: String,
        #[source]
        source: io::Error,
    },
    /// A spawned Redirector listener task panicked unexpectedly.
    #[error("Redirector listener task on {listen} panicked: {reason}")]
    ListenerPanicked { listen: String, reason: String },
}

/// Target Blaze Core server instance returned by the Redirector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectorTarget {
    pub hostname: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    pub secure: bool,
}

/// Per-request context passed to [`RedirectorTargetProvider::target_with_context`] and
/// [`RedirectorTargetProvider::ca_certificates_with_context`].
///
/// The custom [`fmt::Debug`] implementation redacts `first_party_id` so raw platform identity
/// bytes (such as a PS3 36-byte `SceNpId`) are never emitted in debug logs.
#[derive(Clone, Copy)]
pub struct RedirectorContext<'a> {
    pub peer: SocketAddr,
    pub parsed: &'a ParsedServerInstanceRequest<'a>,
    /// Raw Heat2 `FPID` value when decoded from a Heat2 request (Fire1, Fire2, or HTTP Heat2).
    /// Redacted in [`fmt::Debug`].
    pub first_party_id: Option<&'a TdfValue>,
}

impl<'a> RedirectorContext<'a> {
    /// Extract raw bytes from `FPID` when it is a `FirstPartyId` union whose active member is `0`
    /// (PS3 `SceNpId` blob — either directly `TdfValue::Blob` or a struct with an `NPID` blob).
    pub fn ps3_np_id_bytes(&self) -> Option<&'a [u8]> {
        let (0, Some(val)) = self.first_party_id?.as_union()? else {
            return None;
        };
        if let Some(blob) = val.as_blob() {
            return Some(blob);
        }
        val.as_struct().and_then(|s| s.get_blob("NPID"))
    }
}

impl fmt::Debug for RedirectorContext<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedirectorContext")
            .field("peer", &self.peer)
            .field("parsed", &self.parsed)
            .field("first_party_id", &self.first_party_id.map(|_| "<redacted>"))
            .finish()
    }
}

/// Strategy trait resolving which Blaze Core instance to advertise for a Redirector request.
pub trait RedirectorTargetProvider: Send + Sync + 'static {
    fn target(&self, request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget;

    /// Optional runtime CA certificates returned in Blaze 14 `ServerInstanceInfo.CERT`
    /// (forwarded by BlazeSDK to `ProtoSSLSetCACert`). Defaults to empty.
    fn ca_certificates(&self, _request: &ParsedServerInstanceRequest<'_>) -> Vec<Vec<u8>> {
        Vec::new()
    }

    /// Context-aware variant of [`Self::target`] receiving the client peer address and raw Heat2
    /// `FPID` (if present). Defaults to calling [`Self::target`] with `ctx.parsed`.
    fn target_with_context(&self, ctx: &RedirectorContext<'_>) -> RedirectorTarget {
        self.target(ctx.parsed)
    }

    /// Fallible target resolver returning a Blaze Redirector wire error code (e.g.
    /// `ERR_REDIRECTOR_NO_MATCHING_INSTANCE`) when a service name or client should be rejected.
    /// Defaults to `Ok(self.target_with_context(ctx))`.
    fn try_target_with_context(
        &self,
        ctx: &RedirectorContext<'_>,
    ) -> Result<RedirectorTarget, u16> {
        Ok(self.target_with_context(ctx))
    }

    /// Context-aware variant of [`Self::ca_certificates`]. Defaults to calling
    /// [`Self::ca_certificates`] with `ctx.parsed`.
    fn ca_certificates_with_context(&self, ctx: &RedirectorContext<'_>) -> Vec<Vec<u8>> {
        self.ca_certificates(ctx.parsed)
    }

    /// Optional hook invoked for every valid Blaze 2.x Fire1 `Redirector::getServerInstance`
    /// request before target resolution, passing the client `peer` address and the parsed
    /// [`v2_redir::ServerInstanceRequest`].
    fn on_fire1_v2_request(
        &self,
        _peer: SocketAddr,
        _request: &v2_redir::ServerInstanceRequest<'_>,
    ) {
    }

    /// Optional hook invoked for every valid Blaze 3.x Fire1 `Redirector::getServerInstance`
    /// request before target resolution, passing the client `peer` address and the full parsed
    /// [`v3_redir::ServerInstanceRequest`] (including raw `first_party_id`).
    fn on_fire1_request(&self, _peer: SocketAddr, _request: &v3_redir::ServerInstanceRequest<'_>) {}

    /// Optional `ServerInstanceError.MSGS` strings returned when [`Self::try_target_with_context`]
    /// rejects a request with `err_code`. Defaults to empty.
    fn error_messages_for_context(
        &self,
        _ctx: &RedirectorContext<'_>,
        _err_code: u16,
    ) -> Vec<String> {
        Vec::new()
    }

    /// Optional per-request override controlling whether empty `AMAP`/`CERT`/`MSGS`/`NMAP` lists
    /// are emitted in Heat2 `ServerInstanceInfo` payloads. Defaults to `default`.
    fn include_empty_lists_for_context(&self, _ctx: &RedirectorContext<'_>, default: bool) -> bool {
        default
    }

    /// Optional `ServerInstanceInfo.XDNS` (`defaultDnsAddress`) returned for `ctx`. Defaults to `0`.
    fn default_dns_address_for_context(&self, _ctx: &RedirectorContext<'_>) -> u32 {
        0
    }
}

/// Simple static [`RedirectorTargetProvider`] returning one fixed target.
#[derive(Debug, Clone)]
pub struct StaticRedirectorTarget(pub RedirectorTarget);

impl RedirectorTargetProvider for StaticRedirectorTarget {
    fn target(&self, _request: &ParsedServerInstanceRequest<'_>) -> RedirectorTarget {
        self.0.clone()
    }
}

/// Wire protocol served by the Redirector listener.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectorProtocol {
    /// Blaze 2.x raw `Fire1` binary RPC (`component=0x0005, cmd=1`, fixed-width Heat2 payload).
    Fire1V2,
    /// Blaze 3.x raw `Fire1` binary RPC (`component=0x0005, cmd=1`).
    Fire1,
    /// Blaze 14.x HTTP/1.1 (`POST /redirector/getServerInstance` XML/JSON/Heat2) with raw `Fire2` fallback.
    HttpOrFire2,
}

/// Configuration for [`run_redirector_listener`] and [`handle_redirector_connection`].
#[derive(Debug, Clone)]
pub struct RedirectorConfig {
    pub protocol: RedirectorProtocol,
    pub tls: Option<TlsAcceptor>,
    pub max_frame_bytes: usize,
    pub handshake_timeout: Duration,
    pub io_timeout: Duration,
    /// Max HTTP request body bytes logged at `debug` level (`0` disables).
    pub payload_preview_bytes: usize,
    pub include_empty_lists_in_tdf: bool,
}

impl RedirectorConfig {
    pub fn blaze_2_4(tls: Option<TlsAcceptor>) -> Self {
        Self::blaze_2_11(tls)
    }

    pub fn blaze_2_11(tls: Option<TlsAcceptor>) -> Self {
        Self {
            protocol: RedirectorProtocol::Fire1V2,
            ..Self::blaze_3_15(tls)
        }
    }

    pub fn blaze_3_9(tls: Option<TlsAcceptor>) -> Self {
        Self::blaze_3_15(tls)
    }

    pub fn blaze_3_15(tls: Option<TlsAcceptor>) -> Self {
        Self {
            protocol: RedirectorProtocol::Fire1,
            tls,
            max_frame_bytes: 65_536,
            handshake_timeout: Duration::from_secs(15),
            io_timeout: Duration::from_secs(15),
            payload_preview_bytes: 0,
            include_empty_lists_in_tdf: false,
        }
    }

    pub fn blaze_3_19(tls: Option<TlsAcceptor>) -> Self {
        Self::blaze_3_15(tls)
    }

    pub fn blaze_14_2(tls: Option<TlsAcceptor>) -> Self {
        Self {
            protocol: RedirectorProtocol::HttpOrFire2,
            include_empty_lists_in_tdf: true,
            ..Self::blaze_3_15(tls)
        }
    }
}

/// Accept connections on `listener` and spawn [`handle_redirector_connection`] per peer.
///
/// Transient per-connection `accept()` errors retry immediately and OS resource-exhaustion errors
/// back off briefly (`50 ms`); any non-transient socket error stops the listener and returns
/// [`RedirectError::Accept`].
///
/// This future is cancel-safe across polls: callers may race it against a shutdown signal via
/// `tokio::select!` without losing buffered connections or corrupting state.
pub async fn run_redirector_listener<P: RedirectorTargetProvider>(
    listener: TcpListener,
    config: RedirectorConfig,
    provider: Arc<P>,
) -> Result<(), RedirectError> {
    let cfg = Arc::new(config);
    let listen_addr = display_local_addr(listener.local_addr());
    info!(
        role = "redirector",
        listen = %listen_addr,
        protocol = ?cfg.protocol,
        secure = cfg.tls.is_some(),
        "Blaze Redirector listener ready"
    );

    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(pair) => pair,
            Err(err) => match classify_accept_error(&err) {
                AcceptErrorAction::RetryNow => {
                    debug!(
                        role = "redirector",
                        listen = %listen_addr,
                        error = %err,
                        "transient Redirector TCP accept error"
                    );
                    continue;
                }
                AcceptErrorAction::Backoff => {
                    warn!(
                        role = "redirector",
                        listen = %listen_addr,
                        error = %err,
                        "Redirector accept resource limit reached; backing off"
                    );
                    tokio::time::sleep(ACCEPT_ERROR_BACKOFF).await;
                    continue;
                }
                AcceptErrorAction::Fatal => {
                    error!(
                        role = "redirector",
                        listen = %listen_addr,
                        error = %err,
                        "fatal Redirector TCP accept error; stopping listener"
                    );
                    return Err(RedirectError::Accept {
                        listen: listen_addr,
                        source: err,
                    });
                }
            },
        };

        let cfg_clone = Arc::clone(&cfg);
        let prov_clone = Arc::clone(&provider);
        tokio::spawn(handle_redirector_connection(
            stream, peer, cfg_clone, prov_clone,
        ));
    }
}

/// Serve a single accepted Blaze Redirector TCP connection until completion or timeout.
pub async fn handle_redirector_connection<P: RedirectorTargetProvider>(
    mut stream: TcpStream,
    peer: SocketAddr,
    cfg: Arc<RedirectorConfig>,
    provider: Arc<P>,
) {
    let _ = stream.set_nodelay(true);
    info!(role = "redirector", %peer, "incoming TCP connection");

    if let Some(ref acceptor) = cfg.tls {
        let mut tls = match timeout(cfg.handshake_timeout, acceptor.accept(stream)).await {
            Ok(Ok(s)) => s,
            Ok(Err(e))
                if e.kind() == io::ErrorKind::UnexpectedEof
                    && legacy_tls::Error::from_io(&e).is_none() =>
            {
                debug!(role = "redirector", %peer, "peer closed during TLS handshake");
                return;
            }
            Ok(Err(e)) => {
                let tls_err = legacy_tls::Error::from_io(&e);
                let client_rejected_cert = matches!(
                    tls_err,
                    Some(legacy_tls::Error::ClientRejectedCertificate { .. })
                );
                warn!(
                    role = "redirector",
                    %peer,
                    client_rejected_cert,
                    tls_error = ?tls_err,
                    error = %e,
                    "PROTOSSL_HANDSHAKE_FAILED"
                );
                return;
            }
            Err(_) => {
                warn!(role = "redirector", %peer, "PROTOSSL_HANDSHAKE_TIMEOUT");
                return;
            }
        };

        let (_, conn) = tls.get_ref();
        let offered_suites: Vec<String> = conn
            .client_hello_summary()
            .map(|ch| ch.cipher_suites.iter().map(ToString::to_string).collect())
            .unwrap_or_default();
        info!(
            role = "redirector",
            %peer,
            version = conn.protocol_version().and_then(|v| v.as_str()).unwrap_or("unknown"),
            cipher = conn.negotiated_cipher_suite().map_or("unknown", |s| s.name()),
            sni = ?conn.server_name(),
            offered_suites = ?offered_suites,
            "PROTOSSL_HANDSHAKE_OK"
        );

        dispatch_stream(&mut tls, peer, &cfg, provider.as_ref()).await;
        if cfg.protocol == RedirectorProtocol::HttpOrFire2 {
            let _ = timeout(cfg.io_timeout, tls.shutdown()).await;
        }
    } else {
        dispatch_stream(&mut stream, peer, &cfg, provider.as_ref()).await;
    }
}

async fn dispatch_stream<S, P>(
    stream: &mut S,
    peer: SocketAddr,
    cfg: &RedirectorConfig,
    provider: &P,
) where
    S: AsyncRead + AsyncWrite + Unpin,
    P: RedirectorTargetProvider,
{
    match cfg.protocol {
        RedirectorProtocol::Fire1V2 => handle_fire1_stream(stream, peer, cfg, provider, true).await,
        RedirectorProtocol::Fire1 => handle_fire1_stream(stream, peer, cfg, provider, false).await,
        RedirectorProtocol::HttpOrFire2 => {
            handle_http_or_fire2_stream(stream, peer, cfg, provider).await;
        }
    }
}

async fn send_fire1_frame<S: AsyncWrite + Unpin>(
    stream: &mut S,
    frame: Fire1Frame,
    context64: Option<u64>,
    max_frame_bytes: usize,
    io_timeout: Duration,
    timeout_msg: &'static str,
) -> bool {
    let mut out = BytesMut::with_capacity(24 + frame.payload.len());
    if frame
        .encode_into_with_context64(&mut out, max_frame_bytes, context64)
        .is_err()
    {
        return false;
    }
    write_all_flush_timeout(stream, &out, io_timeout, timeout_msg)
        .await
        .is_ok()
}

async fn read_single_fire1_frame<S: AsyncRead + Unpin>(
    stream: &mut S,
    buf: &mut BytesMut,
    max_frame_bytes: usize,
) -> io::Result<Option<(Fire1Frame, Option<u64>)>> {
    loop {
        if let Some(decoded) = Fire1Frame::decode_from_with_context64(buf, max_frame_bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?
        {
            return Ok(Some(decoded));
        }
        match stream.read_buf(buf).await {
            Ok(0) => {
                return if buf.is_empty() {
                    Ok(None)
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "truncated fire1 redirector frame",
                    ))
                };
            }
            Ok(_) => {}
            Err(e) => return Err(e),
        }
    }
}

fn encode_server_instance_error_tdf(messages: Vec<String>, include_empty_lists: bool) -> Bytes {
    if messages.is_empty() {
        return Bytes::new();
    }
    let err_tdf = v3_redir::build_server_instance_error(messages);
    let opts = Heat2EncodeOptions {
        omit_empty_collections: !include_empty_lists,
        sort_map_keys: true,
    };
    encode_tdf_root_with_options(&err_tdf, opts).unwrap_or_default()
}

async fn handle_fire1_stream<S, P>(
    stream: &mut S,
    peer: SocketAddr,
    cfg: &RedirectorConfig,
    provider: &P,
    is_blaze_v2: bool,
) where
    S: AsyncRead + AsyncWrite + Unpin,
    P: RedirectorTargetProvider,
{
    let mut read_buf = BytesMut::with_capacity(4096);
    let deadline = Instant::now() + cfg.io_timeout;
    let mut ping_count = 0usize;
    let (frame, context64) = loop {
        match timeout_at(
            deadline,
            read_single_fire1_frame(stream, &mut read_buf, cfg.max_frame_bytes),
        )
        .await
        {
            Ok(Ok(Some((f, ctx64)))) if f.msg_type == MsgType::Ping => {
                ping_count += 1;
                if ping_count > MAX_PRE_REQUEST_PINGS {
                    warn!(
                        role = "redirector",
                        %peer,
                        max_pings = MAX_PRE_REQUEST_PINGS,
                        "excessive Fire1 pings before Redirector request; closing"
                    );
                    return;
                }
                let remaining = deadline.saturating_duration_since(Instant::now());
                if !send_fire1_frame(
                    stream,
                    Fire1Frame::ping_reply_to(&f),
                    ctx64,
                    cfg.max_frame_bytes,
                    remaining,
                    "Fire1 ping reply timeout",
                )
                .await
                {
                    return;
                }
            }
            Ok(Ok(Some((f, ctx64)))) if is_blaze_v2 && f.is_keepalive_zero() => {
                ping_count += 1;
                if ping_count > MAX_PRE_REQUEST_PINGS {
                    warn!(
                        role = "redirector",
                        %peer,
                        max_pings = MAX_PRE_REQUEST_PINGS,
                        "excessive Fire1 keepalives before Redirector request; closing"
                    );
                    return;
                }
                let remaining = deadline.saturating_duration_since(Instant::now());
                if !send_fire1_frame(
                    stream,
                    Fire1Frame::keepalive_zero(),
                    ctx64,
                    cfg.max_frame_bytes,
                    remaining,
                    "Fire1 keepalive reply timeout",
                )
                .await
                {
                    return;
                }
            }
            Ok(Ok(Some(pair))) => break pair,
            Ok(Ok(None)) => {
                info!(role = "redirector", %peer, "client closed cleanly after handshake");
                return;
            }
            Ok(Err(e)) => {
                warn!(role = "redirector", %peer, error = %e, "failed reading Fire1 Redirector frame");
                return;
            }
            Err(_) => {
                warn!(role = "redirector", %peer, "timed out waiting for Fire1 Redirector request");
                return;
            }
        }
    };

    if frame.component_id != component::REDIRECTOR || frame.msg_type != MsgType::Message {
        warn!(
            role = "redirector",
            %peer,
            comp = frame.component_id,
            cmd = frame.command_id,
            msg_type = ?frame.msg_type,
            "unexpected Blaze request on Redirector listener"
        );
        let err_code = if frame.component_id != component::REDIRECTOR {
            v3_err::BLAZE_ERR_COMPONENT_NOT_FOUND
        } else {
            v3_err::BLAZE_ERR_SYSTEM
        };
        let err_reply = Fire1Frame::error_reply_to(&frame, err_code, Bytes::new());
        let _ = send_fire1_frame(
            stream,
            err_reply,
            context64,
            cfg.max_frame_bytes,
            cfg.io_timeout,
            "Fire1 write timeout",
        )
        .await;
        return;
    }

    if !is_blaze_v2
        && matches!(
            frame.command_id,
            v3_19_redir::CMD_GET_SUNSET_LIST
                | v3_19_redir::CMD_GET_CA_CERTIFICATES
                | v3_19_redir::CMD_FIND_CA_CERTIFICATES
        )
    {
        let reply = Fire1Frame::reply_to(&frame, Bytes::new());
        let _ = send_fire1_frame(
            stream,
            reply,
            context64,
            cfg.max_frame_bytes,
            cfg.io_timeout,
            "Fire1 auxiliary reply write timeout",
        )
        .await;
        return;
    }

    if frame.command_id != v3_redir::CMD_GET_SERVER_INSTANCE {
        warn!(
            role = "redirector",
            %peer,
            comp = frame.component_id,
            cmd = frame.command_id,
            "unsupported Blaze Redirector command"
        );
        let err_reply =
            Fire1Frame::error_reply_to(&frame, v3_err::BLAZE_ERR_COMMAND_NOT_FOUND, Bytes::new());
        let _ = send_fire1_frame(
            stream,
            err_reply,
            context64,
            cfg.max_frame_bytes,
            cfg.io_timeout,
            "Fire1 write timeout",
        )
        .await;
        return;
    }

    let (target, reply_payload) = if is_blaze_v2 {
        let raw_struct = match v2_11::decode_tdf(&frame.payload) {
            Ok(s) => s,
            Err(e) => {
                warn!(role = "redirector", %peer, error = %e, "invalid Blaze 2.x Redirector request TDF");
                let err_reply =
                    Fire1Frame::error_reply_to(&frame, v3_err::BLAZE_ERR_SYSTEM, Bytes::new());
                let _ = send_fire1_frame(
                    stream,
                    err_reply,
                    context64,
                    cfg.max_frame_bytes,
                    cfg.io_timeout,
                    "Fire1 write timeout",
                )
                .await;
                return;
            }
        };
        let fpid_wire_type = raw_struct
            .get(v2_tags::FPID)
            .map_or("absent", |v| v.wire_type().name());
        let v2_req = match v2_redir::ServerInstanceRequest::from_heat2(&raw_struct) {
            Ok(r) => r,
            Err(e) => {
                warn!(
                    role = "redirector",
                    %peer,
                    fields = ?raw_struct.field_summary(),
                    error = %e,
                    "invalid Blaze 2.x ServerInstanceRequest"
                );
                let err_reply =
                    Fire1Frame::error_reply_to(&frame, v3_err::BLAZE_ERR_SYSTEM, Bytes::new());
                let _ = send_fire1_frame(
                    stream,
                    err_reply,
                    context64,
                    cfg.max_frame_bytes,
                    cfg.io_timeout,
                    "Fire1 write timeout",
                )
                .await;
                return;
            }
        };
        let parsed = ParsedServerInstanceRequest::from_heat2_v2(&raw_struct);
        info!(
            role = "redirector",
            %peer,
            msg_num = frame.msg_num,
            service = parsed.service_name.as_deref().unwrap_or(""),
            env = parsed.environment.as_deref().unwrap_or(""),
            plat = parsed.platform.as_deref().unwrap_or(""),
            prof = parsed.profile.as_deref().unwrap_or(""),
            bsdk = parsed.blaze_sdk_version.as_deref().unwrap_or(""),
            dsdk = parsed.dirty_sdk_version.as_deref().unwrap_or(""),
            csku = parsed.client_sku_id.as_deref().unwrap_or(""),
            cver = parsed.client_version.as_deref().unwrap_or(""),
            fpid_wire_type,
            "REDIRECTOR_GET_SERVER_INSTANCE"
        );
        provider.on_fire1_v2_request(peer, &v2_req);
        let ctx = RedirectorContext {
            peer,
            parsed: &parsed,
            first_party_id: None,
        };
        let target = match provider.try_target_with_context(&ctx) {
            Ok(t) => t,
            Err(err_code) => {
                let err_reply = Fire1Frame::error_reply_to(&frame, err_code, Bytes::new());
                let _ = send_fire1_frame(
                    stream,
                    err_reply,
                    context64,
                    cfg.max_frame_bytes,
                    cfg.io_timeout,
                    "Fire1 write timeout",
                )
                .await;
                return;
            }
        };
        let resp = v2_redir::ServerInstanceInfo {
            address: v2_redir::RedirectorIpAddress::from_ipv4(
                target.hostname.clone(),
                target.ip,
                target.port,
            ),
            secure: target.secure,
            default_dns_address: provider.default_dns_address_for_context(&ctx),
        };
        let payload = match resp.encode_heat2() {
            Ok(b) => Bytes::from(b),
            Err(e) => {
                warn!(role = "redirector", %peer, error = %e, "failed encoding Blaze 2.x ServerInstanceInfo");
                return;
            }
        };
        (target, payload)
    } else {
        // Decode Heat2 request once: log only non-sensitive metadata (NEVER log FPID bytes),
        // while passing peer & raw FPID through to the provider.
        let decoded_tdf = match decode_tdf_root(&frame.payload) {
            Ok(tdf) => tdf,
            Err(e) => {
                warn!(role = "redirector", %peer, error = %e, "invalid Blaze 3.x Redirector request TDF");
                let err_reply =
                    Fire1Frame::error_reply_to(&frame, v3_err::BLAZE_ERR_SYSTEM, Bytes::new());
                let _ = send_fire1_frame(
                    stream,
                    err_reply,
                    context64,
                    cfg.max_frame_bytes,
                    cfg.io_timeout,
                    "Fire1 write timeout",
                )
                .await;
                return;
            }
        };
        let parsed = ParsedServerInstanceRequest::from_tdf_struct(&decoded_tdf);
        let fire1_req = v3_redir::ServerInstanceRequest::parse(&decoded_tdf);
        info!(
            role = "redirector",
            %peer,
            msg_num = frame.msg_num,
            service = parsed.service_name.as_deref().unwrap_or(""),
            env = parsed.environment.as_deref().unwrap_or(""),
            plat = parsed.platform.as_deref().unwrap_or(""),
            prof = parsed.profile.as_deref().unwrap_or(""),
            bsdk = parsed.blaze_sdk_version.as_deref().unwrap_or(""),
            dsdk = parsed.dirty_sdk_version.as_deref().unwrap_or(""),
            csku = parsed.client_sku_id.as_deref().unwrap_or(""),
            cver = parsed.client_version.as_deref().unwrap_or(""),
            fpid_present = parsed.first_party_id_present,
            "REDIRECTOR_GET_SERVER_INSTANCE"
        );

        provider.on_fire1_request(peer, &fire1_req);
        let ctx = RedirectorContext {
            peer,
            parsed: &parsed,
            first_party_id: decoded_tdf.get("FPID"),
        };
        let include_empty_lists =
            provider.include_empty_lists_for_context(&ctx, cfg.include_empty_lists_in_tdf);
        let target = match provider.try_target_with_context(&ctx) {
            Ok(t) => t,
            Err(err_code) => {
                let err_msgs = provider.error_messages_for_context(&ctx, err_code);
                let err_payload = encode_server_instance_error_tdf(err_msgs, include_empty_lists);
                let err_reply = Fire1Frame::error_reply_to(&frame, err_code, err_payload);
                let _ = send_fire1_frame(
                    stream,
                    err_reply,
                    context64,
                    cfg.max_frame_bytes,
                    cfg.io_timeout,
                    "Fire1 write timeout",
                )
                .await;
                return;
            }
        };
        let certs = provider.ca_certificates_with_context(&ctx);
        let default_dns_addr = provider.default_dns_address_for_context(&ctx);
        let info_tdf = build_redirector_tdf(&target, certs, default_dns_addr, include_empty_lists);
        let opts = Heat2EncodeOptions {
            omit_empty_collections: !include_empty_lists,
            sort_map_keys: true,
        };
        let payload = match encode_tdf_root_with_options(&info_tdf, opts) {
            Ok(b) => b,
            Err(e) => {
                warn!(role = "redirector", %peer, error = %e, "failed encoding ServerInstanceInfo");
                return;
            }
        };
        (target, payload)
    };

    if send_fire1_frame(
        stream,
        Fire1Frame::reply_to(&frame, reply_payload),
        context64,
        cfg.max_frame_bytes,
        cfg.io_timeout,
        "Fire1 write timeout",
    )
    .await
    {
        info!(
            role = "redirector",
            %peer,
            advertise_ip = %target.ip,
            advertise_port = target.port,
            secure = target.secure,
            "REDIRECTOR_REPLY_SENT"
        );
    } else {
        warn!(role = "redirector", %peer, "failed writing Redirector reply");
    }
}

async fn handle_http_or_fire2_stream<S, P>(
    stream: &mut S,
    peer: SocketAddr,
    cfg: &RedirectorConfig,
    provider: &P,
) where
    S: AsyncRead + AsyncWrite + Unpin,
    P: RedirectorTargetProvider,
{
    let deadline = Instant::now() + cfg.io_timeout;
    let mut first = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    // Read until at least 5 bytes (longest HTTP method prefix) or EOF within one shared deadline
    // so fragmented TCP/TLS reads cannot misclassify HTTP as Fire2 or extend the read timeout.
    let sniff_res = timeout_at(deadline, async {
        while first.len() < 5 {
            match stream.read(&mut tmp).await {
                Ok(0) => break,
                Ok(n) => first.extend_from_slice(&tmp[..n]),
                Err(e) => return Err(e),
            }
        }
        Ok(())
    })
    .await;
    match sniff_res {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            debug!(role = "redirector", %peer, error = %e, "redirector read error");
            return;
        }
        Err(_) => {
            debug!(role = "redirector", %peer, "redirector read timed out");
            return;
        }
    }
    if first.is_empty() {
        debug!(role = "redirector", %peer, "peer closed cleanly before request");
        return;
    }

    if is_http_request(&first) {
        if let Err(e) = handle_http_exchange(stream, first, peer, cfg, deadline, provider).await {
            warn!(role = "redirector", %peer, error = %e, "redirector HTTP exchange error");
        }
    } else if let Err(e) = handle_fire2_exchange(stream, first, peer, cfg, deadline, provider).await
    {
        warn!(role = "redirector", %peer, error = %e, "redirector Fire2 fallback exchange error");
    }
}

fn is_http_request(buf: &[u8]) -> bool {
    [b"POST ".as_slice(), b"GET ", b"HEAD ", b"PUT "]
        .iter()
        .any(|prefix| buf.starts_with(prefix))
}

fn build_redirector_tdf(
    target: &RedirectorTarget,
    certs: Vec<Vec<u8>>,
    default_dns_addr: u32,
    include_empty_lists: bool,
) -> TdfStruct {
    if include_empty_lists {
        v14_redir::build_server_instance_info_full(&v14_redir::ServerInstanceInfoParams {
            hostname: target.hostname.clone(),
            ip: target.ip,
            port: target.port,
            secure: target.secure,
            default_dns_addr,
            address_remaps: Vec::new(),
            certificates: certs,
            messages: Vec::new(),
            name_remaps: Vec::new(),
        })
    } else if !certs.is_empty() || default_dns_addr != 0 {
        // Preserve compact Blaze 3.x layout while retaining populated CERT blobs / XDNS.
        let ip_addr = TdfStruct::new()
            .with_str_capped("HOST", &target.hostname, 256)
            .with_u32("IP", u32::from(target.ip))
            .with_u16("PORT", target.port);
        let mut tdf = TdfStruct::new()
            .with_union("ADDR", 0, Some(TdfValue::Struct(ip_addr)))
            .with_bool("SECU", target.secure)
            .with_u32("XDNS", default_dns_addr);
        if !certs.is_empty() {
            tdf = tdf.with_list(
                "CERT",
                blaze_proto::heat2::WireType::Blob,
                certs.into_iter().map(TdfValue::Blob).collect(),
            );
        }
        tdf
    } else {
        build_server_instance_info_tdf(
            &target.hostname,
            target.ip,
            target.port,
            target.secure,
            false,
        )
    }
}

fn encode_http_server_instance_error(
    wire_fmt: RedirectorWireFormat,
    messages: Vec<String>,
    include_empty_lists: bool,
) -> Vec<u8> {
    match wire_fmt {
        RedirectorWireFormat::Xml => encode_server_instance_error_xml(messages).into_bytes(),
        RedirectorWireFormat::Json => encode_server_instance_error_json(messages).into_bytes(),
        RedirectorWireFormat::Heat2 => {
            let err_tdf = v3_redir::build_server_instance_error(messages);
            let opts = Heat2EncodeOptions {
                omit_empty_collections: !include_empty_lists,
                sort_map_keys: true,
            };
            encode_tdf_root_with_options(&err_tdf, opts)
                .map(|b| b.to_vec())
                .unwrap_or_default()
        }
    }
}

async fn handle_http_exchange<S, P>(
    stream: &mut S,
    prefix: Vec<u8>,
    peer: SocketAddr,
    cfg: &RedirectorConfig,
    deadline: Instant,
    provider: &P,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
    P: RedirectorTargetProvider,
{
    let max_http_bytes = cfg.max_frame_bytes.max(MIN_HTTP_REQ_BYTES);
    let remaining = deadline.saturating_duration_since(Instant::now());
    let req = match read_http_request(stream, prefix, max_http_bytes, true, remaining).await {
        Ok(Some(req)) => req,
        Ok(None) => return Ok(()),
        Err(HttpReadError::BadRequest(msg)) => {
            warn!(role = "redirector", %peer, reason = %msg, "rejecting malformed HTTP Redirector request");
            return write_http_response(
                stream,
                400,
                "Bad Request",
                "text/plain",
                b"Bad Request\n",
                cfg.io_timeout,
                "HTTP write timeout",
            )
            .await;
        }
        Err(HttpReadError::PayloadTooLarge) => {
            warn!(role = "redirector", %peer, max_http_bytes, "rejecting oversized HTTP Redirector request");
            return write_http_response(
                stream,
                413,
                "Payload Too Large",
                "text/plain",
                b"Payload Too Large\n",
                cfg.io_timeout,
                "HTTP write timeout",
            )
            .await;
        }
        Err(HttpReadError::Timeout) => {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "HTTP read timeout"));
        }
        Err(HttpReadError::Io(e)) => return Err(e),
    };

    let content_type = req.header("content-type");
    let accept = req.header("accept");
    let effective_method = req
        .header("x-blaze-method")
        .unwrap_or(req.head.method.as_str());
    let is_head = req.head.method.eq_ignore_ascii_case("HEAD");
    let path = req.head.target.as_str();
    let raw_body = &req.body;

    if cfg.payload_preview_bytes > 0 {
        let preview_len = raw_body.len().min(cfg.payload_preview_bytes);
        debug!(
            role = "redirector",
            %peer,
            method = effective_method,
            path,
            body_preview = %String::from_utf8_lossy(&raw_body[..preview_len]),
            "redirector HTTP request body preview"
        );
    }

    let wire_fmt = RedirectorWireFormat::negotiate(accept, content_type);
    let path_clean = path.split('?').next().unwrap_or(path);

    let (status, reason, resp_ct, mut resp_body) =
        if path_clean.eq_ignore_ascii_case("/redirector/getServerInstance") {
            if !req.head.method.eq_ignore_ascii_case("POST") {
                (
                    405,
                    "Method Not Allowed",
                    "text/plain",
                    b"Method Not Allowed\n".to_vec(),
                )
            } else {
                let req_fmt = RedirectorWireFormat::from_content_type(content_type);
                let decoded_tdf = if req_fmt == RedirectorWireFormat::Heat2 {
                    match decode_tdf_root(raw_body) {
                        Ok(tdf) => Some(tdf),
                        Err(e) => {
                            warn!(
                                role = "redirector",
                                %peer,
                                error = %e,
                                "invalid Heat2 body on HTTP Redirector getServerInstance"
                            );
                            return write_http_response(
                                stream,
                                400,
                                "Bad Request",
                                "text/plain",
                                b"Invalid Heat2 payload\n",
                                cfg.io_timeout,
                                "HTTP write timeout",
                            )
                            .await;
                        }
                    }
                } else {
                    None
                };
                let parsed = match decoded_tdf.as_ref() {
                    Some(tdf) => ParsedServerInstanceRequest::from_tdf_struct(tdf),
                    None => parse_server_instance_request(req_fmt, raw_body),
                };
                let ctx = RedirectorContext {
                    peer,
                    parsed: &parsed,
                    first_party_id: decoded_tdf.as_ref().and_then(|s| s.get("FPID")),
                };
                let include_empty_lists =
                    provider.include_empty_lists_for_context(&ctx, cfg.include_empty_lists_in_tdf);
                match provider.try_target_with_context(&ctx) {
                    Ok(target) => {
                        let certs = provider.ca_certificates_with_context(&ctx);
                        let default_dns_addr = provider.default_dns_address_for_context(&ctx);
                        info!(
                            role = "redirector",
                            %peer,
                            method = effective_method,
                            service = ?parsed.service_name,
                            platform = ?parsed.platform,
                            client = ?parsed.client_name,
                            version = ?parsed.client_version,
                            fpid_present = parsed.first_party_id_present,
                            format = ?wire_fmt,
                            target_ip = %target.ip,
                            target_port = target.port,
                            secure = target.secure,
                            cert_count = certs.len(),
                            "serving Blaze Redirector getServerInstance"
                        );
                        let body = match wire_fmt {
                            RedirectorWireFormat::Xml => encode_server_instance_info_xml_full(
                                &target.hostname,
                                target.ip,
                                target.port,
                                target.secure,
                                default_dns_addr,
                                &certs,
                            )
                            .into_bytes(),
                            RedirectorWireFormat::Json => encode_server_instance_info_json_full(
                                &target.hostname,
                                target.ip,
                                target.port,
                                target.secure,
                                default_dns_addr,
                                &certs,
                            )
                            .into_bytes(),
                            RedirectorWireFormat::Heat2 => {
                                let tdf = build_redirector_tdf(
                                    &target,
                                    certs,
                                    default_dns_addr,
                                    include_empty_lists,
                                );
                                let opts = Heat2EncodeOptions {
                                    omit_empty_collections: !include_empty_lists,
                                    sort_map_keys: true,
                                };
                                encode_tdf_root_with_options(&tdf, opts)
                                    .map(|b| b.to_vec())
                                    .unwrap_or_default()
                            }
                        };
                        (200, "OK", wire_fmt.content_type(), body)
                    }
                    Err(err_code) => {
                        warn!(
                            role = "redirector",
                            %peer,
                            method = effective_method,
                            service = ?parsed.service_name,
                            platform = ?parsed.platform,
                            err_code = format_args!("{err_code:#06x}"),
                            "rejecting HTTP Redirector getServerInstance"
                        );
                        let msgs = provider.error_messages_for_context(&ctx, err_code);
                        let body =
                            encode_http_server_instance_error(wire_fmt, msgs, include_empty_lists);
                        (404, "Not Found", wire_fmt.content_type(), body)
                    }
                }
            }
        } else if contains_ascii_ci(path_clean, b"cacertificates") {
            if req.head.method.eq_ignore_ascii_case("GET") || is_head {
                (
                    200,
                    "OK",
                    "application/xml",
                    b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<cacertificates/>\n".to_vec(),
                )
            } else {
                (
                    405,
                    "Method Not Allowed",
                    "text/plain",
                    b"Method Not Allowed\n".to_vec(),
                )
            }
        } else {
            (404, "Not Found", "text/plain", b"Not Found\n".to_vec())
        };

    if is_head {
        resp_body.clear();
    }

    write_http_response(
        stream,
        status,
        reason,
        resp_ct,
        &resp_body,
        cfg.io_timeout,
        "HTTP write timeout",
    )
    .await
}

async fn handle_fire2_exchange<S, P>(
    stream: &mut S,
    raw: Vec<u8>,
    peer: SocketAddr,
    cfg: &RedirectorConfig,
    deadline: Instant,
    provider: &P,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
    P: RedirectorTargetProvider,
{
    let mut codec = Fire2Codec::new(cfg.max_frame_bytes);
    let mut src = BytesMut::from(raw.as_slice());
    let mut ping_count = 0usize;

    let frame = loop {
        let Some(frame) = timeout_at(
            deadline,
            read_single_frame::<Fire2Dialect, _>(stream, &mut codec, &mut src),
        )
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Fire2 read timeout"))??
        else {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "incomplete Fire2 frame on redirector",
            ));
        };

        if frame.msg_type == MsgType::Ping {
            ping_count += 1;
            if ping_count > MAX_PRE_REQUEST_PINGS {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "excessive Fire2 pings before Redirector request",
                ));
            }
            let mut pong = BytesMut::new();
            codec
                .encode(Fire2Frame::ping_reply(&frame), &mut pong)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
            let remaining = deadline.saturating_duration_since(Instant::now());
            write_all_flush_timeout(stream, &pong, remaining, "Fire2 ping reply timeout").await?;
            continue;
        }
        break frame;
    };

    if frame.component != v14_comp::REDIRECTOR || frame.msg_type != MsgType::Message {
        let err_code = if frame.component != v14_comp::REDIRECTOR {
            v14_err::ERR_COMPONENT_NOT_FOUND
        } else {
            v14_err::ERR_SYSTEM
        };
        let mut dst = BytesMut::new();
        if codec
            .encode(
                Fire2Frame::error_reply(&frame, err_code, Bytes::new()),
                &mut dst,
            )
            .is_ok()
        {
            let _ =
                write_all_flush_timeout(stream, &dst, cfg.io_timeout, "Fire2 error timeout").await;
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "unexpected Fire2 redirector frame component=0x{:04x} cmd={} type={:?}",
                frame.component, frame.command, frame.msg_type
            ),
        ));
    }

    if matches!(
        frame.command,
        v14_redir::CMD_GET_CA_CERTIFICATES | v14_redir::CMD_FIND_CA_CERTIFICATES
    ) {
        let mut dst = BytesMut::new();
        codec
            .encode(Fire2Frame::reply(&frame, Bytes::new()), &mut dst)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        return write_all_flush_timeout(stream, &dst, cfg.io_timeout, "Fire2 write timeout").await;
    }

    if !matches!(
        frame.command,
        v14_redir::CMD_GET_SERVER_INSTANCE | v14_redir::CMD_GET_SERVER_INSTANCE_HTTP
    ) {
        let mut dst = BytesMut::new();
        if codec
            .encode(
                Fire2Frame::error_reply(&frame, v14_err::ERR_COMMAND_NOT_FOUND, Bytes::new()),
                &mut dst,
            )
            .is_ok()
        {
            let _ =
                write_all_flush_timeout(stream, &dst, cfg.io_timeout, "Fire2 error timeout").await;
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unexpected Fire2 redirector command={}", frame.command),
        ));
    }

    let decoded_tdf = match decode_tdf_root(&frame.payload) {
        Ok(tdf) => tdf,
        Err(e) => {
            warn!(role = "redirector", %peer, error = %e, "invalid Fire2 Redirector request TDF");
            let mut dst = BytesMut::new();
            if codec
                .encode(
                    Fire2Frame::error_reply(&frame, v14_err::ERR_SYSTEM, Bytes::new()),
                    &mut dst,
                )
                .is_ok()
            {
                let _ =
                    write_all_flush_timeout(stream, &dst, cfg.io_timeout, "Fire2 error timeout")
                        .await;
            }
            return Err(io::Error::new(io::ErrorKind::InvalidData, e.to_string()));
        }
    };
    let parsed = ParsedServerInstanceRequest::from_tdf_struct(&decoded_tdf);
    let ctx = RedirectorContext {
        peer,
        parsed: &parsed,
        first_party_id: decoded_tdf.get("FPID"),
    };
    let include_empty_lists =
        provider.include_empty_lists_for_context(&ctx, cfg.include_empty_lists_in_tdf);
    let target = match provider.try_target_with_context(&ctx) {
        Ok(t) => t,
        Err(err_code) => {
            let err_u32 = v3_19_err::expand_sdk_error(v14_comp::REDIRECTOR, err_code);
            let err_msgs = provider.error_messages_for_context(&ctx, err_code);
            let err_payload = encode_server_instance_error_tdf(err_msgs, include_empty_lists);
            let mut dst = BytesMut::new();
            codec
                .encode(
                    Fire2Frame::error_reply(&frame, err_u32, err_payload),
                    &mut dst,
                )
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
            return write_all_flush_timeout(stream, &dst, cfg.io_timeout, "Fire2 write timeout")
                .await;
        }
    };
    let certs = provider.ca_certificates_with_context(&ctx);
    let default_dns_addr = provider.default_dns_address_for_context(&ctx);
    info!(
        role = "redirector",
        %peer,
        command = frame.command,
        service = ?parsed.service_name,
        platform = ?parsed.platform,
        target_ip = %target.ip,
        target_port = target.port,
        secure = target.secure,
        cert_count = certs.len(),
        "serving Fire2 Redirector getServerInstance"
    );

    let info_tdf = build_redirector_tdf(&target, certs, default_dns_addr, include_empty_lists);
    let opts = Heat2EncodeOptions {
        omit_empty_collections: !include_empty_lists,
        sort_map_keys: true,
    };
    let payload = encode_tdf_root_with_options(&info_tdf, opts)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let mut dst = BytesMut::new();
    codec
        .encode(Fire2Frame::reply(&frame, payload), &mut dst)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    write_all_flush_timeout(stream, &dst, cfg.io_timeout, "Fire2 write timeout").await
}

async fn read_single_frame<D: BlazeDialect, S: AsyncRead + Unpin>(
    stream: &mut S,
    codec: &mut DialectCodec<D>,
    buf: &mut BytesMut,
) -> io::Result<Option<D::Frame>> {
    loop {
        if let Some(frame) = codec
            .decode(buf)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?
        {
            return Ok(Some(frame));
        }
        match stream.read_buf(buf).await {
            Ok(0) => {
                return if buf.is_empty() {
                    Ok(None)
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        format!("truncated {} redirector frame", D::NAME),
                    ))
                };
            }
            Ok(_) => {}
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests;
