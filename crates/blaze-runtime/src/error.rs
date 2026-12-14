//! Categorized high-level error types for `blaze-runtime` listeners, handshakes, and sessions.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use blaze_proto::WireError;
use thiserror::Error;

/// Top-level error returned by [`crate::BlazeListener`], [`crate::BlazeHandshake`], and
/// [`crate::BlazeSession`].
///
/// Errors are grouped into semantic categories ([`ListenerError`], [`HandshakeError`],
/// [`ProtocolError`], [`TimeoutError`]) while preserving underlying [`io::Error`],
/// [`WireError`], and [`legacy_tls::Error`] values via [`std::error::Error::source`].
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum BlazeError {
    /// Listener lifecycle error (`bind` or `accept`).
    #[error(transparent)]
    Listener(#[from] ListenerError),

    /// ProtoSSL/TLS handshake failure before a session is established.
    #[error(transparent)]
    Handshake(#[from] HandshakeError),

    /// Wire framing or TLS record protocol failure on an established session.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),

    /// Handshake, inactivity, or outbound write timeout.
    #[error(transparent)]
    Timeout(#[from] TimeoutError),

    /// Attempted to write to or close a session whose outbound side is already closed.
    #[error("Blaze session {peer} is closed")]
    Closed { peer: SocketAddr },

    /// Underlying socket I/O error on an established session.
    #[error("socket I/O error on Blaze session {peer}: {source}")]
    Io {
        peer: SocketAddr,
        #[source]
        source: io::Error,
    },
}

/// Listener bind/accept errors.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum ListenerError {
    /// Failed to bind a TCP listener socket.
    #[error("failed to bind Blaze listener: {source}")]
    Bind {
        #[source]
        source: io::Error,
    },

    /// Failed to accept an incoming TCP socket.
    #[error("failed to accept Blaze TCP connection: {source}")]
    Accept {
        #[source]
        source: io::Error,
    },
}

/// Errors occurring during ProtoSSL/TLS negotiation before a session is established.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum HandshakeError {
    /// Peer closed the TCP connection before the handshake completed.
    #[error("peer {peer} closed connection during ProtoSSL/TLS handshake")]
    Closed { peer: SocketAddr },

    /// ProtoSSL client rejected the server certificate during the handshake.
    #[error("peer {peer} rejected server certificate during ProtoSSL/TLS handshake: {source}")]
    ClientRejectedCertificate {
        peer: SocketAddr,
        #[source]
        source: legacy_tls::Error,
    },

    /// ProtoSSL/TLS protocol or cipher negotiation failure during handshake.
    #[error("ProtoSSL/TLS handshake with {peer} failed: {source}")]
    Tls {
        peer: SocketAddr,
        #[source]
        source: legacy_tls::Error,
    },

    /// Underlying socket I/O error during the handshake.
    #[error("socket I/O error during handshake with {peer}: {source}")]
    Io {
        peer: SocketAddr,
        #[source]
        source: io::Error,
    },
}

/// Wire framing or TLS record protocol errors on an established session.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum ProtocolError {
    /// Inbound bytes failed Blaze Fire1/Fire2 frame decoding or exceeded `max_frame_bytes`.
    #[error("Blaze frame decode error from {peer}: {source}")]
    FrameDecode {
        peer: SocketAddr,
        #[source]
        source: WireError,
    },

    /// Outbound frame failed Blaze Fire1/Fire2 encoding or exceeded `max_frame_bytes`.
    #[error("Blaze frame encode error for {peer}: {source}")]
    FrameEncode {
        peer: SocketAddr,
        #[source]
        source: WireError,
    },

    /// Peer closed the connection while a partial Blaze frame remained buffered.
    #[error("peer {peer} disconnected with {buffered_bytes} buffered bytes of an incomplete frame")]
    IncompleteFrame {
        peer: SocketAddr,
        buffered_bytes: usize,
    },

    /// Peer closed the TCP connection in the middle of an encrypted TLS record.
    #[error("peer {peer} closed TCP connection with a truncated TLS record")]
    TruncatedTlsRecord { peer: SocketAddr },

    /// ProtoSSL/TLS record or alert error on an established session.
    #[error("ProtoSSL/TLS error on session {peer}: {source}")]
    Tls {
        peer: SocketAddr,
        #[source]
        source: legacy_tls::Error,
    },
}

/// Timeout errors across handshake, session inactivity, and outbound writes.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum TimeoutError {
    /// ProtoSSL/TLS handshake did not complete within the configured timeout.
    #[error("ProtoSSL/TLS handshake with {peer} timed out after {timeout:?}")]
    Handshake { peer: SocketAddr, timeout: Duration },

    /// No session activity occurred before the configured inactivity timeout elapsed.
    #[error("Blaze session {peer} timed out after {timeout:?} of inactivity")]
    Inactivity { peer: SocketAddr, timeout: Duration },

    /// Outbound frame flush did not complete within the configured write timeout.
    #[error("Blaze session {peer} write timed out after {timeout:?}")]
    Write { peer: SocketAddr, timeout: Duration },
}

impl BlazeError {
    /// Return the remote peer socket address associated with this error, if any.
    pub fn peer(&self) -> Option<SocketAddr> {
        match *self {
            Self::Listener(_) => None,
            Self::Handshake(
                HandshakeError::Closed { peer }
                | HandshakeError::ClientRejectedCertificate { peer, .. }
                | HandshakeError::Tls { peer, .. }
                | HandshakeError::Io { peer, .. },
            )
            | Self::Protocol(
                ProtocolError::FrameDecode { peer, .. }
                | ProtocolError::FrameEncode { peer, .. }
                | ProtocolError::IncompleteFrame { peer, .. }
                | ProtocolError::TruncatedTlsRecord { peer }
                | ProtocolError::Tls { peer, .. },
            )
            | Self::Timeout(
                TimeoutError::Handshake { peer, .. }
                | TimeoutError::Inactivity { peer, .. }
                | TimeoutError::Write { peer, .. },
            )
            | Self::Closed { peer }
            | Self::Io { peer, .. } => Some(peer),
        }
    }
}
