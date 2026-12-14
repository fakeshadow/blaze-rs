//! Standalone stateless multi-title EA Blaze Redirector microservice.
//!
//! Reads a static TOML configuration (`blaze-redirector.toml`), validates all
//! listeners, TLS credentials, and title routes offline, and serves Blaze 2.x
//! (`Fire1V2`), Blaze 3.x/13.x (`Fire1`), and Blaze 14.x (`HttpOrFire2`)
//! `Redirector::getServerInstance` lookups without sharing any user/session state
//! with downstream title Blaze Core servers.

pub mod config;
pub mod router;
pub mod runtime;

pub use config::{
    AuditProfile, CipherSuiteName, ConfigError, LimitsConfig, ListenerConfig, ListenerProtocol,
    ListenerTlsConfig, LoggingConfig, RedirectorServiceConfig, RouteConfig, RouteTargetConfig,
    TlsVersionName, ValidatedConfig, ValidatedListener, ValidatedListenerTls, ValidatedRoute,
};
pub use router::ListenerRouteTable;
pub use runtime::{RunningRedirector, RuntimeError};
