//! Reusable Tokio async runtime primitives for EA Blaze servers spanning
//! Blaze 2.x/3.x (`Fire1`) and Blaze 14.x (`Fire2`).

pub mod codec;
pub mod demangler;
pub mod error;
mod http;
pub mod hub;
pub mod qos;
pub mod redirector;
pub mod server;
pub mod session;
pub mod tls;
mod util;

pub use legacy_tls;

pub use codec::{DialectCodec, Fire1Codec, Fire2Codec};
pub use error::{BlazeError, HandshakeError, ListenerError, ProtocolError, TimeoutError};
pub use hub::{NotifReceiver, NotifSender, SessionHub};
pub use redirector::RedirectError;
pub use server::{BlazeHandler, BlazeServer, BlazeServerConfig, DispatchOutput};
pub use session::{BlazeHandshake, BlazeListener, BlazeSession, TlsSessionInfo};
pub use tls::{
    CertError, ProtoSslCertAudit, TlsAcceptor, load_and_audit_pem, ssl3_old_protossl_acceptor,
};
pub use util::{ACCEPT_ERROR_BACKOFF, AcceptErrorAction, classify_accept_error};
