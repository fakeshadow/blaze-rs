//! Generic Blaze TCP/ProtoSSL core server loop supporting `Fire1Dialect` and `Fire2Dialect`.

use std::future::Future;
use std::io;
use std::marker::PhantomData;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use blaze_proto::{BlazeDialect, BlazeFrame, MsgType};
use bytes::BytesMut;
use legacy_tls::tokio::TlsAcceptor;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::time::{Instant, timeout};
use tokio_util::codec::{Decoder, Encoder};
use tracing::{debug, error, info, warn};

use crate::codec::{DEFAULT_MAX_FRAME_BYTES, DialectCodec};
use crate::hub::NotifReceiver;
use crate::util::{
    ACCEPT_ERROR_BACKOFF, AcceptErrorAction, classify_accept_error, display_local_addr,
    select_or_shutdown, write_all_flush_timeout,
};

/// Configuration for [`BlazeServer`].
#[derive(Debug, Clone)]
pub struct BlazeServerConfig {
    pub role: &'static str,
    pub max_frame_bytes: usize,
    pub handshake_timeout: Duration,
    pub inactivity_timeout: Duration,
    pub write_timeout: Duration,
    pub tls: Option<TlsAcceptor>,
}

impl Default for BlazeServerConfig {
    fn default() -> Self {
        Self {
            role: "blaze_core",
            max_frame_bytes: DEFAULT_MAX_FRAME_BYTES,
            handshake_timeout: Duration::from_secs(15),
            inactivity_timeout: Duration::from_secs(120),
            write_timeout: Duration::from_secs(15),
            tls: None,
        }
    }
}

impl BlazeServerConfig {
    /// Create a server config using the dialect's wire frame limit (`1 MiB` for Fire1,
    /// `512 KiB` / `0x80000` for Fire2).
    pub fn for_dialect<D: BlazeDialect>() -> Self {
        Self {
            max_frame_bytes: D::DEFAULT_MAX_BYTES,
            ..Self::default()
        }
    }

    /// Preset for Blaze 2.4 (`Fire1`, 1 MiB payload limit).
    pub fn blaze_2_4(tls: Option<TlsAcceptor>) -> Self {
        Self::blaze_3_15(tls)
    }

    /// Preset for Blaze 2.11 (`Fire1`, 1 MiB payload limit).
    pub fn blaze_2_11(tls: Option<TlsAcceptor>) -> Self {
        Self::blaze_3_15(tls)
    }

    /// Preset for Blaze 3.15 (`Fire1`, 1 MiB payload limit).
    pub fn blaze_3_15(tls: Option<TlsAcceptor>) -> Self {
        Self {
            max_frame_bytes: blaze_proto::fire1::DEFAULT_MAX_FIRE1_PAYLOAD,
            tls,
            ..Self::default()
        }
    }

    /// Preset for Blaze 14.2 / Spring14 (`Fire2`, `0x80000` / 512 KiB frame limit).
    pub fn blaze_14_2(tls: Option<TlsAcceptor>) -> Self {
        Self {
            max_frame_bytes: blaze_proto::fire2::DEFAULT_MAX_FIRE2_FRAME,
            tls,
            ..Self::default()
        }
    }
}

/// Result returned by [`BlazeHandler::handle_frame`] for an inbound Blaze RPC message.
pub struct DispatchOutput<F> {
    /// Ordered frames to transmit immediately (e.g., pre-notifications, reply, post-notifications).
    pub frames: Vec<F>,
    /// Optional replacement notification channel (e.g., when lazily registering after login).
    pub replace_notif_rx: Option<NotifReceiver<F>>,
}

impl<F> Default for DispatchOutput<F> {
    fn default() -> Self {
        Self {
            frames: Vec::new(),
            replace_notif_rx: None,
        }
    }
}

impl<F> DispatchOutput<F> {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn single(frame: F) -> Self {
        Self {
            frames: vec![frame],
            replace_notif_rx: None,
        }
    }

    pub fn from_frames(frames: Vec<F>) -> Self {
        Self {
            frames,
            replace_notif_rx: None,
        }
    }

    pub fn with_notif_rx(frames: Vec<F>, notif_rx: NotifReceiver<F>) -> Self {
        Self {
            frames,
            replace_notif_rx: Some(notif_rx),
        }
    }
}

/// Application callback trait invoked by [`BlazeServer`] for each Blaze connection.
pub trait BlazeHandler<D: BlazeDialect>: Send + Sync + 'static {
    type ConnState: Send + 'static;

    /// Initialize per-connection state and optional server-push notification receiver.
    fn on_connect(&self, peer: SocketAddr) -> (Self::ConnState, NotifReceiver<D::Frame>);

    /// Handle one decoded inbound Blaze [`MsgType::Message`] frame.
    ///
    /// Wire-level [`MsgType::Ping`] frames are answered automatically by [`BlazeServer`];
    /// other frame types are ignored.
    fn handle_frame(
        &self,
        state: &mut Self::ConnState,
        frame: D::Frame,
    ) -> impl Future<Output = DispatchOutput<D::Frame>> + Send;

    /// Clean up per-connection state after the socket closes or times out.
    fn on_disconnect(&self, state: Self::ConnState);
}

/// Generic Blaze Core TCP / ProtoSSL server parameterized by [`BlazeDialect`].
pub struct BlazeServer<D: BlazeDialect> {
    config: BlazeServerConfig,
    _marker: PhantomData<fn() -> D>,
}

impl<D: BlazeDialect> BlazeServer<D> {
    pub fn new(config: BlazeServerConfig) -> Self {
        Self {
            config,
            _marker: PhantomData,
        }
    }

    pub fn config(&self) -> &BlazeServerConfig {
        &self.config
    }

    /// Accept connections on `listener` until `shutdown` signals `true` (if supplied).
    pub async fn serve<H: BlazeHandler<D>>(
        &self,
        listener: TcpListener,
        handler: Arc<H>,
        mut shutdown: Option<watch::Receiver<bool>>,
    ) {
        let cfg = Arc::new(self.config.clone());
        info!(
            role = cfg.role,
            dialect = D::NAME,
            listen = %display_local_addr(listener.local_addr()),
            secure = cfg.tls.is_some(),
            "Blaze Core listener ready"
        );

        while let Some(accepted) = select_or_shutdown(&mut shutdown, listener.accept()).await {
            let (stream, peer) = match accepted {
                Ok(pair) => pair,
                Err(e) => match classify_accept_error(&e) {
                    AcceptErrorAction::RetryNow => {
                        debug!(role = cfg.role, error = %e, "transient Blaze Core accept error");
                        continue;
                    }
                    AcceptErrorAction::Backoff => {
                        warn!(role = cfg.role, error = %e, "Blaze Core accept resource limit reached; backing off");
                        let _ = select_or_shutdown(
                            &mut shutdown,
                            tokio::time::sleep(ACCEPT_ERROR_BACKOFF),
                        )
                        .await;
                        continue;
                    }
                    AcceptErrorAction::Fatal => {
                        error!(role = cfg.role, error = %e, "fatal Blaze Core accept error; stopping listener");
                        break;
                    }
                },
            };

            let cfg_clone = Arc::clone(&cfg);
            let handler_clone = Arc::clone(&handler);
            let shutdown_clone = shutdown.clone();
            tokio::spawn(async move {
                handle_connection::<D, H>(stream, peer, cfg_clone, handler_clone, shutdown_clone)
                    .await;
            });
        }
    }
}

async fn handle_connection<D: BlazeDialect, H: BlazeHandler<D>>(
    stream: TcpStream,
    peer: SocketAddr,
    cfg: Arc<BlazeServerConfig>,
    handler: Arc<H>,
    shutdown: Option<watch::Receiver<bool>>,
) {
    let _ = stream.set_nodelay(true);
    info!(
        role = cfg.role,
        dialect = D::NAME,
        %peer,
        secure = cfg.tls.is_some(),
        "incoming Blaze Core TCP connection"
    );

    if let Some(ref acceptor) = cfg.tls {
        match timeout(cfg.handshake_timeout, acceptor.accept(stream)).await {
            Ok(Ok(tls_stream)) => {
                let (_, conn) = tls_stream.get_ref();
                info!(
                    role = cfg.role,
                    %peer,
                    version = conn.protocol_version().and_then(|v| v.as_str()).unwrap_or("unknown"),
                    cipher = conn.negotiated_cipher_suite().map_or("unknown", |s| s.name()),
                    "PROTOSSL_HANDSHAKE_OK"
                );
                serve_stream::<D, _, H>(tls_stream, peer, cfg, handler, shutdown).await;
            }
            Ok(Err(e))
                if e.kind() == io::ErrorKind::UnexpectedEof
                    && legacy_tls::Error::from_io(&e).is_none() =>
            {
                debug!(role = cfg.role, %peer, "peer closed during TLS handshake");
            }
            Ok(Err(e)) => {
                let tls_err = legacy_tls::Error::from_io(&e);
                let client_rejected_cert = matches!(
                    tls_err,
                    Some(legacy_tls::Error::ClientRejectedCertificate { .. })
                );
                warn!(
                    role = cfg.role,
                    %peer,
                    client_rejected_cert,
                    tls_error = ?tls_err,
                    error = %e,
                    "PROTOSSL_HANDSHAKE_FAILED"
                );
            }
            Err(_) => warn!(role = cfg.role, %peer, "PROTOSSL_HANDSHAKE_TIMEOUT"),
        }
    } else {
        serve_stream::<D, _, H>(stream, peer, cfg, handler, shutdown).await;
    }
}

async fn wait_shutdown(shutdown: &mut Option<watch::Receiver<bool>>) {
    let Some(rx) = shutdown.as_mut() else {
        return std::future::pending().await;
    };
    if *rx.borrow() {
        return;
    }
    while rx.changed().await.is_ok() {
        if *rx.borrow() {
            return;
        }
    }
    std::future::pending().await
}

struct FrameConn<D: BlazeDialect, S> {
    stream: S,
    codec: DialectCodec<D>,
    read_buf: BytesMut,
    write_buf: BytesMut,
    write_timeout: Duration,
}

impl<D: BlazeDialect, S: AsyncWrite + Unpin> FrameConn<D, S> {
    async fn send(&mut self, frame: D::Frame) -> io::Result<()> {
        self.write_buf.clear();
        self.codec
            .encode(frame, &mut self.write_buf)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        write_all_flush_timeout(
            &mut self.stream,
            &self.write_buf,
            self.write_timeout,
            "Blaze frame write timeout",
        )
        .await
    }
}

async fn serve_stream<D, S, H>(
    stream: S,
    peer: SocketAddr,
    cfg: Arc<BlazeServerConfig>,
    handler: Arc<H>,
    mut shutdown: Option<watch::Receiver<bool>>,
) where
    D: BlazeDialect,
    S: AsyncRead + AsyncWrite + Unpin,
    H: BlazeHandler<D>,
{
    let (mut state, mut notif_rx) = handler.on_connect(peer);
    let mut conn = FrameConn::<D, S> {
        stream,
        codec: DialectCodec::new(cfg.max_frame_bytes),
        read_buf: BytesMut::with_capacity(8192),
        write_buf: BytesMut::with_capacity(8192),
        write_timeout: cfg.write_timeout,
    };
    let mut idle_deadline = Instant::now() + cfg.inactivity_timeout;

    'conn: loop {
        // 1. Drain already-buffered complete frames before waiting for more I/O.
        loop {
            let frame = match conn.codec.decode(&mut conn.read_buf) {
                Ok(Some(f)) => f,
                Ok(None) => break,
                Err(e) => {
                    warn!(role = cfg.role, dialect = D::NAME, %peer, error = %e, "Blaze frame decode error; closing connection");
                    break 'conn;
                }
            };
            match frame.msg_type() {
                MsgType::Ping => {
                    if let Err(e) = conn.send(frame.ping_reply()).await {
                        warn!(role = cfg.role, dialect = D::NAME, %peer, error = %e, "Blaze Core ping reply write failed; closing connection");
                        break 'conn;
                    }
                    continue;
                }
                MsgType::Message => {}
                _ => continue,
            }

            let output = handler.handle_frame(&mut state, frame).await;
            if let Some(new_rx) = output.replace_notif_rx {
                notif_rx = new_rx;
            }
            for out_frame in output.frames {
                if let Err(e) = conn.send(out_frame).await {
                    warn!(role = cfg.role, dialect = D::NAME, %peer, error = %e, "Blaze Core reply write failed; closing connection");
                    break 'conn;
                }
            }
        }

        // 2. Drain queued async notifications before awaiting the next socket read.
        while let Ok(notif) = notif_rx.try_recv() {
            idle_deadline = Instant::now() + cfg.inactivity_timeout;
            if let Err(e) = conn.send(notif).await {
                warn!(role = cfg.role, dialect = D::NAME, %peer, error = %e, "Blaze Core queued notification write failed; closing connection");
                break 'conn;
            }
        }

        // 3. Await socket data, server-pushed notification, inactivity timeout, or shutdown.
        tokio::select! {
            _ = wait_shutdown(&mut shutdown) => break 'conn,
            maybe_notif = notif_rx.recv() => match maybe_notif {
                Some(notif) => {
                    idle_deadline = Instant::now() + cfg.inactivity_timeout;
                    if let Err(e) = conn.send(notif).await {
                        warn!(role = cfg.role, dialect = D::NAME, %peer, error = %e, "Blaze Core notification write failed; closing connection");
                        break 'conn;
                    }
                }
                None => notif_rx = NotifReceiver::None,
            },
            read_res = conn.stream.read_buf(&mut conn.read_buf) => match read_res {
                Ok(0) => {
                    if conn.read_buf.is_empty() {
                        info!(role = cfg.role, %peer, "Blaze Core client disconnected cleanly");
                    } else {
                        warn!(
                            role = cfg.role,
                            %peer,
                            buffered_bytes = conn.read_buf.len(),
                            "Blaze Core client disconnected with incomplete frame"
                        );
                    }
                    break 'conn;
                }
                Ok(_) => idle_deadline = Instant::now() + cfg.inactivity_timeout,
                Err(e) => {
                    warn!(role = cfg.role, %peer, error = %e, "Blaze Core stream read error");
                    break 'conn;
                }
            },
            _ = tokio::time::sleep_until(idle_deadline) => {
                warn!(role = cfg.role, %peer, "Blaze Core connection timed out on inactivity");
                break 'conn;
            }
        }
    }

    handler.on_disconnect(state);
}

#[cfg(test)]
mod tests;
