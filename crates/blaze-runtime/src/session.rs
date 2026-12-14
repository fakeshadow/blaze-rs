//! Imperative accept/handshake/session API for EA Blaze Core TCP and ProtoSSL connections.
//!
//! Unlike [`crate::BlazeServer`], which drives a callback trait (`BlazeHandler`), this module
//! exposes direct async primitives:
//!
//! 1. [`BlazeListener::accept`] accepts a TCP connection and yields a [`BlazeHandshake`].
//! 2. The caller spawns a task and runs [`BlazeHandshake::handshake`] so slow or stalled ProtoSSL
//!    clients never delay subsequent accepts.
//! 3. [`BlazeSession`] is a plain struct (opt into `Arc` or `Arc<(Mutex<AppState>, BlazeSession<D>)>`
//!    when sharing across tasks) exposing `&self` [`BlazeSession::recv`], [`BlazeSession::send`],
//!    [`BlazeSession::send_many`], [`BlazeSession::pong`], and [`BlazeSession::close`].
//!
//! Internally, a completed ProtoSSL connection is unwrapped via `TlsStream::into_inner()` so TLS
//! state and Fire1/Fire2 framing buffers live behind a single synchronous `parking_lot::Mutex`
//! alongside the raw [`TcpStream`], never held across `.await` points.

use std::fmt;
use std::io::{self, Read, Write};
use std::marker::PhantomData;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use blaze_proto::{BlazeDialect, BlazeFrame};
use bytes::{Buf, BufMut, BytesMut};
use legacy_tls::{ProtocolVersion, ServerConnection, SupportedCipherSuite};
use parking_lot::Mutex;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream, ToSocketAddrs};
use tokio::sync::watch;
use tokio::time::{Instant, timeout};
use tokio_util::codec::{Decoder, Encoder};
use tracing::{debug, info, warn};

use crate::codec::DialectCodec;
use crate::error::{BlazeError, HandshakeError, ListenerError, ProtocolError, TimeoutError};
use crate::server::BlazeServerConfig;
use crate::util::{display_local_addr, select_or_shutdown};

/// Negotiated ProtoSSL/TLS metadata captured when [`BlazeHandshake::handshake`] completes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsSessionInfo {
    pub protocol_version: Option<ProtocolVersion>,
    pub cipher_suite: Option<SupportedCipherSuite>,
    pub server_name: Option<String>,
}

/// Imperative Blaze Core TCP / ProtoSSL listener parameterized by [`BlazeDialect`].
///
/// Uses the same [`BlazeServerConfig`] as [`crate::BlazeServer`] so servers can migrate
/// incrementally without duplicating configuration.
pub struct BlazeListener<D: BlazeDialect> {
    listener: TcpListener,
    config: Arc<BlazeServerConfig>,
    shutdown: Option<watch::Receiver<bool>>,
    _marker: PhantomData<fn() -> D>,
}

impl<D: BlazeDialect> fmt::Debug for BlazeListener<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlazeListener")
            .field("dialect", &D::NAME)
            .field("local_addr", &self.listener.local_addr().ok())
            .field("role", &self.config.role)
            .field("secure", &self.config.tls.is_some())
            .finish()
    }
}

impl<D: BlazeDialect> BlazeListener<D> {
    /// Bind a TCP socket on `addr` and construct a [`BlazeListener`].
    pub async fn bind(
        addr: impl ToSocketAddrs,
        config: BlazeServerConfig,
    ) -> Result<Self, BlazeError> {
        let listener = TcpListener::bind(addr)
            .await
            .map_err(|source| ListenerError::Bind { source })?;
        Ok(Self::from_listener(listener, config))
    }

    /// Wrap an already-bound [`TcpListener`] with `config`.
    pub fn from_listener(listener: TcpListener, config: BlazeServerConfig) -> Self {
        info!(
            role = config.role,
            dialect = D::NAME,
            listen = %display_local_addr(listener.local_addr()),
            secure = config.tls.is_some(),
            "Blaze listener ready"
        );
        Self {
            listener,
            config: Arc::new(config),
            shutdown: None,
            _marker: PhantomData,
        }
    }

    /// Attach a graceful shutdown signal; once it becomes `true`, [`Self::accept`] returns `Ok(None)`.
    pub fn with_shutdown(mut self, shutdown: watch::Receiver<bool>) -> Self {
        self.shutdown = Some(shutdown);
        self
    }

    /// Return the local socket address the underlying [`TcpListener`] is bound to.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Inspect the listener configuration.
    pub fn config(&self) -> &BlazeServerConfig {
        &self.config
    }

    /// Accept the next incoming TCP connection as a [`BlazeHandshake`].
    ///
    /// Returns `Ok(None)` once the configured shutdown watch signal becomes `true`.
    pub async fn accept(&self) -> Result<Option<BlazeHandshake<D>>, BlazeError> {
        let mut shutdown = self.shutdown.clone();
        let Some(accepted) = select_or_shutdown(&mut shutdown, self.listener.accept()).await else {
            return Ok(None);
        };
        let (stream, peer) = accepted.map_err(|source| ListenerError::Accept { source })?;
        let _ = stream.set_nodelay(true);
        Ok(Some(BlazeHandshake {
            stream,
            peer,
            config: Arc::clone(&self.config),
            _marker: PhantomData,
        }))
    }
}

/// Accepted TCP socket awaiting its optional ProtoSSL/TLS handshake.
///
/// Spawn a task for each `BlazeHandshake` and call [`Self::handshake`] so a slow or stalled
/// ProtoSSL client cannot delay [`BlazeListener::accept`].
pub struct BlazeHandshake<D: BlazeDialect> {
    stream: TcpStream,
    peer: SocketAddr,
    config: Arc<BlazeServerConfig>,
    _marker: PhantomData<fn() -> D>,
}

impl<D: BlazeDialect> fmt::Debug for BlazeHandshake<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlazeHandshake")
            .field("dialect", &D::NAME)
            .field("peer", &self.peer)
            .field("secure", &self.config.tls.is_some())
            .finish()
    }
}

impl<D: BlazeDialect> BlazeHandshake<D> {
    /// Return the remote peer socket address.
    pub fn peer_addr(&self) -> SocketAddr {
        self.peer
    }

    /// Returns `true` if this listener is configured to run a ProtoSSL/TLS handshake.
    pub fn is_tls(&self) -> bool {
        self.config.tls.is_some()
    }

    /// Complete the optional ProtoSSL/TLS handshake (bounded by `handshake_timeout`) and yield an
    /// established [`BlazeSession`].
    pub async fn handshake(self) -> Result<BlazeSession<D>, BlazeError> {
        let peer = self.peer;
        let cfg = self.config;
        info!(
            role = cfg.role,
            dialect = D::NAME,
            %peer,
            secure = cfg.tls.is_some(),
            "incoming Blaze Core TCP connection"
        );

        let Some(ref acceptor) = cfg.tls else {
            return Ok(BlazeSession::new(self.stream, None, None, peer, &cfg));
        };

        match timeout(cfg.handshake_timeout, acceptor.accept(self.stream)).await {
            Ok(Ok(tls_stream)) => {
                let (_, conn) = tls_stream.get_ref();
                let tls_info = TlsSessionInfo {
                    protocol_version: conn.protocol_version(),
                    cipher_suite: conn.negotiated_cipher_suite(),
                    server_name: conn.server_name().map(str::to_owned),
                };
                info!(
                    role = cfg.role,
                    %peer,
                    version = tls_info
                        .protocol_version
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown"),
                    cipher = tls_info
                        .cipher_suite
                        .map_or("unknown", |s| s.name()),
                    "PROTOSSL_HANDSHAKE_OK"
                );
                let (tcp, conn) = tls_stream.into_inner();
                Ok(BlazeSession::new(
                    tcp,
                    Some(conn),
                    Some(tls_info),
                    peer,
                    &cfg,
                ))
            }
            Ok(Err(e))
                if e.kind() == io::ErrorKind::UnexpectedEof
                    && legacy_tls::Error::from_io(&e).is_none() =>
            {
                debug!(role = cfg.role, %peer, "peer closed during TLS handshake");
                Err(HandshakeError::Closed { peer }.into())
            }
            Ok(Err(e)) => {
                if let Some(tls_err) = legacy_tls::Error::from_io(&e).cloned() {
                    let client_rejected_cert =
                        matches!(tls_err, legacy_tls::Error::ClientRejectedCertificate { .. });
                    warn!(
                        role = cfg.role,
                        %peer,
                        client_rejected_cert,
                        tls_error = ?tls_err,
                        error = %e,
                        "PROTOSSL_HANDSHAKE_FAILED"
                    );
                    if client_rejected_cert {
                        Err(HandshakeError::ClientRejectedCertificate {
                            peer,
                            source: tls_err,
                        }
                        .into())
                    } else {
                        Err(HandshakeError::Tls {
                            peer,
                            source: tls_err,
                        }
                        .into())
                    }
                } else {
                    warn!(
                        role = cfg.role,
                        %peer,
                        error = %e,
                        "PROTOSSL_HANDSHAKE_FAILED"
                    );
                    Err(HandshakeError::Io { peer, source: e }.into())
                }
            }
            Err(_) => {
                warn!(role = cfg.role, %peer, "PROTOSSL_HANDSHAKE_TIMEOUT");
                Err(TimeoutError::Handshake {
                    peer,
                    timeout: cfg.handshake_timeout,
                }
                .into())
            }
        }
    }
}

struct IoState<D: BlazeDialect> {
    tls: Option<ServerConnection>,
    codec: DialectCodec<D>,
    read_buf: BytesMut,
    write_buf: BytesMut,
    queued_bytes: u64,
    flushed_bytes: u64,
    idle_deadline: Instant,
    read_eof: bool,
    /// True once `close()` / `shutdown()` has queued `close_notify`; rejects new sends while
    /// allowing already-queued bytes to finish flushing.
    shutting_down: bool,
    /// True after a fatal socket/TLS write error or write timeout; aborts all in-flight writes.
    write_failed: bool,
}

enum RecvStep<F> {
    Frame(F),
    Eof,
    NeedRead(Instant),
}

enum ReadSocketStep {
    Progressed,
    WouldBlock,
}

/// Established Blaze Core session over plaintext TCP or ProtoSSL/TLS.
///
/// This is a plain struct (not internally `Arc`-wrapped). Wrap it directly in
/// `Arc<(Mutex<AppState>, BlazeSession<D>)>` or `Arc<BlazeSession<D>>` when sharing across tasks:
/// [`Self::recv`], [`Self::send`], [`Self::send_many`], [`Self::pong`], and [`Self::close`] all
/// take `&self` using a single internal synchronous mutex that is never held across `.await`.
///
/// Wire-level [`blaze_proto::MsgType::Ping`] frames are returned directly by [`Self::recv`] rather
/// than answered implicitly; reply explicitly with [`Self::pong`].
pub struct BlazeSession<D: BlazeDialect> {
    peer: SocketAddr,
    tcp: TcpStream,
    io: Mutex<IoState<D>>,
    max_frame_bytes: usize,
    inactivity_timeout: Duration,
    write_timeout: Duration,
    tls_info: Option<TlsSessionInfo>,
}

impl<D: BlazeDialect> fmt::Debug for BlazeSession<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlazeSession")
            .field("dialect", &D::NAME)
            .field("peer", &self.peer)
            .field("tls", &self.tls_info)
            .finish()
    }
}

impl<D: BlazeDialect> BlazeSession<D> {
    fn new(
        tcp: TcpStream,
        tls: Option<ServerConnection>,
        tls_info: Option<TlsSessionInfo>,
        peer: SocketAddr,
        cfg: &BlazeServerConfig,
    ) -> Self {
        Self {
            peer,
            tcp,
            io: Mutex::new(IoState {
                tls,
                codec: DialectCodec::new(cfg.max_frame_bytes),
                read_buf: BytesMut::with_capacity(8192),
                write_buf: BytesMut::with_capacity(8192),
                queued_bytes: 0,
                flushed_bytes: 0,
                idle_deadline: Instant::now() + cfg.inactivity_timeout,
                read_eof: false,
                shutting_down: false,
                write_failed: false,
            }),
            max_frame_bytes: cfg.max_frame_bytes,
            inactivity_timeout: cfg.inactivity_timeout,
            write_timeout: cfg.write_timeout,
            tls_info,
        }
    }

    /// Return the remote peer socket address.
    pub fn peer_addr(&self) -> SocketAddr {
        self.peer
    }

    /// Return negotiated ProtoSSL/TLS metadata, or `None` for plaintext sessions.
    pub fn tls_info(&self) -> Option<&TlsSessionInfo> {
        self.tls_info.as_ref()
    }

    /// Returns `true` if this session is protected by ProtoSSL/TLS.
    pub fn is_tls(&self) -> bool {
        self.tls_info.is_some()
    }

    /// Receive the next decoded Blaze frame (`Message`, `Ping`, etc.), or `Ok(None)` on clean EOF.
    ///
    /// This method is strictly read-only and cancel-safe for use inside `tokio::select!`: all
    /// partial TCP/TLS bytes stay buffered inside the session if the future is dropped early.
    ///
    /// Only one task should poll `recv` on a given session at a time; concurrent [`Self::send`]
    /// calls from other tasks are safe and will not block or deadlock `recv`.
    pub async fn recv(&self) -> Result<Option<D::Frame>, BlazeError> {
        loop {
            let deadline = match self.try_decode_buffered()? {
                RecvStep::Frame(frame) => return Ok(Some(frame)),
                RecvStep::Eof => return Ok(None),
                RecvStep::NeedRead(deadline) => deadline,
            };

            tokio::select! {
                res = self.tcp.readable() => {
                    res.map_err(|source| BlazeError::Io { peer: self.peer, source })?;
                }
                () = tokio::time::sleep_until(deadline) => {
                    let current_deadline = self.io.lock().idle_deadline;
                    if Instant::now() >= current_deadline {
                        return Err(TimeoutError::Inactivity {
                            peer: self.peer,
                            timeout: self.inactivity_timeout,
                        }
                        .into());
                    }
                    continue;
                }
            }

            match self.try_read_socket()? {
                ReadSocketStep::Progressed | ReadSocketStep::WouldBlock => {}
            }
        }
    }

    /// Encode and send a single Blaze frame, waiting until its bytes are flushed to the socket.
    ///
    /// Safe to call concurrently via `&self` alongside [`Self::recv`] or other [`Self::send`]
    /// calls: whole frames (and TLS records) are enqueued atomically in FIFO order without
    /// interleaving bytes.
    pub async fn send(&self, frame: D::Frame) -> Result<(), BlazeError> {
        let mut encoded = BytesMut::new();
        DialectCodec::<D>::new(self.max_frame_bytes)
            .encode(frame, &mut encoded)
            .map_err(|source| ProtocolError::FrameEncode {
                peer: self.peer,
                source,
            })?;
        self.send_encoded(&encoded).await
    }

    /// Atomically encode and enqueue a batch of Blaze frames under one lock acquisition so
    /// concurrent senders cannot interleave frames in the middle of the batch.
    pub async fn send_many<I>(&self, frames: I) -> Result<(), BlazeError>
    where
        I: IntoIterator<Item = D::Frame>,
    {
        let mut codec = DialectCodec::<D>::new(self.max_frame_bytes);
        let mut encoded = BytesMut::new();
        for frame in frames {
            codec
                .encode(frame, &mut encoded)
                .map_err(|source| ProtocolError::FrameEncode {
                    peer: self.peer,
                    source,
                })?;
        }
        self.send_encoded(&encoded).await
    }

    /// Send the Blaze `PingReply` matching an inbound `Ping` frame (preserving `msg_num` and
    /// `user_index`).
    pub async fn pong(&self, ping: &D::Frame) -> Result<(), BlazeError> {
        self.send(ping.ping_reply()).await
    }

    /// Flush pending outbound bytes, send TLS `close_notify` (if TLS), and prevent further sends.
    ///
    /// Works via `&self` (including through `Arc<BlazeSession<D>>`). Dropping the session closes
    /// the underlying TCP socket; if you own `&mut BlazeSession<D>` and also want an immediate TCP
    /// write half-close (FIN), call [`Self::shutdown`].
    pub async fn close(&self) -> Result<(), BlazeError> {
        let target_offset = {
            let mut state = self.io.lock();
            if state.write_failed {
                return Err(BlazeError::Closed { peer: self.peer });
            }
            if state.shutting_down {
                state.queued_bytes
            } else {
                let peer = self.peer;
                {
                    let IoState {
                        tls,
                        write_buf,
                        queued_bytes,
                        shutting_down,
                        ..
                    } = &mut *state;
                    if let Some(conn) = tls.as_mut() {
                        let before = write_buf.len();
                        conn.send_close_notify();
                        drain_tls_write(conn, write_buf, peer)?;
                        *queued_bytes += (write_buf.len() - before) as u64;
                    }
                    *shutting_down = true;
                }
                let target = state.queued_bytes;
                let _ = try_flush_locked(&self.tcp, &mut state, peer, self.inactivity_timeout)?;
                target
            }
        };
        self.flush_until(target_offset).await
    }

    /// Perform [`Self::close`] and also half-close the underlying TCP write stream (FIN).
    pub async fn shutdown(&mut self) -> Result<(), BlazeError> {
        self.close().await?;
        self.tcp.shutdown().await.map_err(|source| BlazeError::Io {
            peer: self.peer,
            source,
        })
    }

    fn try_decode_buffered(&self) -> Result<RecvStep<D::Frame>, BlazeError> {
        let mut state = self.io.lock();
        let peer = self.peer;
        {
            let IoState {
                tls,
                read_buf,
                read_eof,
                idle_deadline,
                ..
            } = &mut *state;
            if let Some(conn) = tls.as_mut() {
                let drained = drain_tls_read(conn, read_buf, read_eof, peer)?;
                if drained > 0 {
                    *idle_deadline = Instant::now() + self.inactivity_timeout;
                }
            }
        }
        let IoState {
            codec,
            read_buf,
            read_eof,
            idle_deadline,
            ..
        } = &mut *state;
        match codec.decode(read_buf) {
            Ok(Some(frame)) => Ok(RecvStep::Frame(frame)),
            Ok(None) => {
                if *read_eof {
                    if read_buf.is_empty() {
                        Ok(RecvStep::Eof)
                    } else {
                        Err(ProtocolError::IncompleteFrame {
                            peer,
                            buffered_bytes: read_buf.len(),
                        }
                        .into())
                    }
                } else {
                    Ok(RecvStep::NeedRead(*idle_deadline))
                }
            }
            Err(source) => Err(ProtocolError::FrameDecode { peer, source }.into()),
        }
    }

    fn try_read_socket(&self) -> Result<ReadSocketStep, BlazeError> {
        // Keep the 8 KiB stack buffer inside this sync function so it never inflates the recv() Future.
        let mut raw = [0u8; 8192];
        let mut state = self.io.lock();
        let peer = self.peer;

        match self.tcp.try_read(&mut raw) {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(ReadSocketStep::WouldBlock),
            Err(source) => Err(BlazeError::Io { peer, source }),
            Ok(0) => {
                state.read_eof = true;
                if let Some(conn) = state.tls.as_mut()
                    && conn.has_incomplete_record()
                {
                    return Err(ProtocolError::TruncatedTlsRecord { peer }.into());
                }
                Ok(ReadSocketStep::Progressed)
            }
            Ok(n) => {
                state.idle_deadline = Instant::now() + self.inactivity_timeout;
                let IoState {
                    tls,
                    read_buf,
                    write_buf,
                    queued_bytes,
                    flushed_bytes,
                    read_eof,
                    write_failed,
                    ..
                } = &mut *state;

                if let Some(conn) = tls.as_mut() {
                    conn.read_tls_bytes(&raw[..n]);
                    match conn.process_new_packets() {
                        Ok(io_state) => {
                            if io_state.tls_bytes_to_write() > 0 {
                                let before = write_buf.len();
                                drain_tls_write(conn, write_buf, peer)?;
                                *queued_bytes += (write_buf.len() - before) as u64;
                                best_effort_try_write(&self.tcp, write_buf, flushed_bytes);
                            }
                            let _ = drain_tls_read(conn, read_buf, read_eof, peer)?;
                            if io_state.peer_has_closed() {
                                *read_eof = true;
                            }
                        }
                        Err(source) => {
                            // Best-effort flush of any fatal TLS alert generated by process_new_packets.
                            let before = write_buf.len();
                            let _ = drain_tls_write(conn, write_buf, peer);
                            *queued_bytes += (write_buf.len() - before) as u64;
                            *write_failed = true;
                            best_effort_try_write(&self.tcp, write_buf, flushed_bytes);
                            return Err(ProtocolError::Tls { peer, source }.into());
                        }
                    }
                } else {
                    read_buf.extend_from_slice(&raw[..n]);
                }
                Ok(ReadSocketStep::Progressed)
            }
        }
    }

    async fn send_encoded(&self, encoded: &[u8]) -> Result<(), BlazeError> {
        let target_offset = {
            let mut state = self.io.lock();
            let peer = self.peer;
            if state.shutting_down || state.write_failed {
                return Err(BlazeError::Closed { peer });
            }
            if encoded.is_empty() {
                return Ok(());
            }

            {
                let IoState {
                    tls,
                    write_buf,
                    queued_bytes,
                    ..
                } = &mut *state;
                let before = write_buf.len();
                if let Some(conn) = tls.as_mut() {
                    encrypt_into_write_buf(conn, encoded, write_buf, peer)?;
                } else {
                    write_buf.extend_from_slice(encoded);
                }
                *queued_bytes += (write_buf.len() - before) as u64;
            }

            let target = state.queued_bytes;
            let _ = try_flush_locked(&self.tcp, &mut state, peer, self.inactivity_timeout)?;
            if state.flushed_bytes >= target {
                return Ok(());
            }
            target
        };

        self.flush_until(target_offset).await
    }

    async fn flush_until(&self, target_offset: u64) -> Result<(), BlazeError> {
        let write_deadline = Instant::now() + self.write_timeout;
        loop {
            {
                let state = self.io.lock();
                if state.flushed_bytes >= target_offset {
                    return Ok(());
                }
                if state.write_failed {
                    return Err(BlazeError::Closed { peer: self.peer });
                }
            }

            tokio::select! {
                res = self.tcp.writable() => {
                    res.map_err(|source| BlazeError::Io { peer: self.peer, source })?;
                }
                () = tokio::time::sleep_until(write_deadline) => {
                    let mut state = self.io.lock();
                    if state.flushed_bytes >= target_offset {
                        return Ok(());
                    }
                    state.write_failed = true;
                    state.write_buf.clear();
                    return Err(TimeoutError::Write {
                        peer: self.peer,
                        timeout: self.write_timeout,
                    }
                    .into());
                }
            }

            let mut state = self.io.lock();
            if state.flushed_bytes >= target_offset {
                return Ok(());
            }
            if state.write_failed {
                return Err(BlazeError::Closed { peer: self.peer });
            }
            let _ = try_flush_locked(&self.tcp, &mut state, self.peer, self.inactivity_timeout)?;
            if state.flushed_bytes >= target_offset {
                return Ok(());
            }
        }
    }
}

fn drain_tls_read(
    conn: &mut ServerConnection,
    read_buf: &mut BytesMut,
    read_eof: &mut bool,
    peer: SocketAddr,
) -> Result<usize, BlazeError> {
    let mut total = 0usize;
    let mut plain = [0u8; 8192];
    loop {
        match conn.reader().read(&mut plain) {
            Ok(0) => {
                *read_eof = true;
                break;
            }
            Ok(n) => {
                read_buf.extend_from_slice(&plain[..n]);
                total += n;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
            Err(source) => return Err(BlazeError::Io { peer, source }),
        }
    }
    Ok(total)
}

fn encrypt_into_write_buf(
    conn: &mut ServerConnection,
    plaintext: &[u8],
    write_buf: &mut BytesMut,
    peer: SocketAddr,
) -> Result<(), BlazeError> {
    let mut offset = 0usize;
    while offset < plaintext.len() {
        let mut n = conn
            .writer()
            .write(&plaintext[offset..])
            .map_err(|source| BlazeError::Io { peer, source })?;
        if n == 0 {
            drain_tls_write(conn, write_buf, peer)?;
            n = conn
                .writer()
                .write(&plaintext[offset..])
                .map_err(|source| BlazeError::Io { peer, source })?;
            if n == 0 {
                return Err(BlazeError::Io {
                    peer,
                    source: io::Error::new(
                        io::ErrorKind::WriteZero,
                        "TLS writer accepted 0 plaintext bytes",
                    ),
                });
            }
        }
        offset += n;
        drain_tls_write(conn, write_buf, peer)?;
    }
    Ok(())
}

fn drain_tls_write(
    conn: &mut ServerConnection,
    write_buf: &mut BytesMut,
    peer: SocketAddr,
) -> Result<(), BlazeError> {
    while conn.wants_write() {
        let mut writer = write_buf.writer();
        let n = conn
            .write_tls(&mut writer)
            .map_err(|source| BlazeError::Io { peer, source })?;
        if n == 0 {
            break;
        }
    }
    Ok(())
}

fn try_flush_locked<D: BlazeDialect>(
    tcp: &TcpStream,
    state: &mut IoState<D>,
    peer: SocketAddr,
    inactivity_timeout: Duration,
) -> Result<usize, BlazeError> {
    let mut written = 0usize;
    while !state.write_buf.is_empty() {
        match tcp.try_write(&state.write_buf) {
            Ok(0) => {
                state.write_failed = true;
                return Err(BlazeError::Io {
                    peer,
                    source: io::Error::new(io::ErrorKind::WriteZero, "TCP socket wrote 0 bytes"),
                });
            }
            Ok(n) => {
                state.write_buf.advance(n);
                state.flushed_bytes += n as u64;
                state.idle_deadline = Instant::now() + inactivity_timeout;
                written += n;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
            Err(source) => {
                state.write_failed = true;
                return Err(BlazeError::Io { peer, source });
            }
        }
    }
    Ok(written)
}

fn best_effort_try_write(tcp: &TcpStream, write_buf: &mut BytesMut, flushed_bytes: &mut u64) {
    while !write_buf.is_empty() {
        match tcp.try_write(write_buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                write_buf.advance(n);
                *flushed_bytes += n as u64;
            }
        }
    }
}

#[cfg(test)]
mod tests;
