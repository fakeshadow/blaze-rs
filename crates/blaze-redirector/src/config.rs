//! Strict static TOML configuration loader and offline ProtoSSL validator.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use blaze_runtime::legacy_tls::pki_types::CertificateDer;
use blaze_runtime::legacy_tls::pki_types::pem::PemObject;
use blaze_runtime::legacy_tls::{
    CertifiedKey, SupportedCipherSuite, SupportedProtocolVersion, cipher_suite, version,
};
use blaze_runtime::redirector::RedirectorProtocol;
use blaze_runtime::tls::{
    BUILTIN_PROTOSSL_CAS, DIRTYSDK_6_7_PROTOSSL_CAS, DIRTYSDK_8_18_PROTOSSL_CAS,
    DIRTYSDK_14_2_PROTOSSL_CAS, KnownProtoSslCa, ProtoSslAuditOptions,
    load_and_audit_pem_with_options, protossl_acceptor_with_policy,
};
use blaze_runtime::{CertError, ProtoSslCertAudit, TlsAcceptor};
use serde::Deserialize;
use thiserror::Error;
use tracing_subscriber::EnvFilter;

const MIN_MAX_FRAME_BYTES: usize = 4_096;
const MAX_MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;
const MAX_CERT_LIST_BLOBS: usize = 32;
const CERT_FRAME_OVERHEAD_BYTES: usize = 512;

/// Errors returned while loading or validating `blaze-redirector` configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config file {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse TOML config {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: Box<toml::de::Error>,
    },
    #[error("invalid path for `{field}`: {reason}")]
    InvalidPath { field: String, reason: String },
    #[error("invalid configuration for `{field}`: {reason}")]
    Validation { field: String, reason: String },
    #[error("required file for `{field}` is unreadable at {path}: {reason}")]
    MissingFile {
        field: String,
        path: PathBuf,
        reason: String,
    },
    #[error("TLS credential/policy error for `{field}`: {source}")]
    Tls {
        field: String,
        #[source]
        source: CertError,
    },
    #[error("strict ProtoSSL audit failed for `{field}`: {reasons}")]
    StrictProtoSslAudit { field: String, reasons: String },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RedirectorServiceConfig {
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub limits: LimitsConfig,
    #[serde(default)]
    pub listeners: Vec<ListenerConfig>,
    #[serde(default)]
    pub routes: Vec<RouteConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoggingConfig {
    #[serde(default = "default_log_filter")]
    pub filter: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            filter: default_log_filter(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitsConfig {
    #[serde(default = "default_max_connections")]
    pub max_connections: usize,
    #[serde(default = "default_max_frame_bytes")]
    pub max_frame_bytes: usize,
    #[serde(default = "default_handshake_timeout_secs")]
    pub handshake_timeout_secs: u64,
    #[serde(default = "default_io_timeout_secs")]
    pub io_timeout_secs: u64,
    #[serde(default)]
    pub payload_preview_bytes: usize,
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            max_connections: default_max_connections(),
            max_frame_bytes: default_max_frame_bytes(),
            handshake_timeout_secs: default_handshake_timeout_secs(),
            io_timeout_secs: default_io_timeout_secs(),
            payload_preview_bytes: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListenerProtocol {
    Fire1V2,
    Fire1,
    HttpOrFire2,
}

impl ListenerProtocol {
    #[must_use]
    pub const fn to_runtime_protocol(self) -> RedirectorProtocol {
        match self {
            Self::Fire1V2 => RedirectorProtocol::Fire1V2,
            Self::Fire1 => RedirectorProtocol::Fire1,
            Self::HttpOrFire2 => RedirectorProtocol::HttpOrFire2,
        }
    }

    #[must_use]
    pub const fn default_include_empty_lists(self) -> bool {
        matches!(self, Self::HttpOrFire2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum TlsVersionName {
    #[serde(rename = "ssl3")]
    Ssl3,
    #[serde(rename = "tls1.0")]
    Tls10,
    #[serde(rename = "tls1.1")]
    Tls11,
    #[serde(rename = "tls1.2")]
    Tls12,
}

impl TlsVersionName {
    #[must_use]
    pub const fn to_supported(self) -> &'static SupportedProtocolVersion {
        match self {
            Self::Ssl3 => &version::SSL30,
            Self::Tls10 => &version::TLS10,
            Self::Tls11 => &version::TLS11,
            Self::Tls12 => &version::TLS12,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ssl3 => "ssl3",
            Self::Tls10 => "tls1.0",
            Self::Tls11 => "tls1.1",
            Self::Tls12 => "tls1.2",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum CipherSuiteName {
    #[serde(rename = "TLS_RSA_WITH_RC4_128_MD5")]
    TlsRsaWithRc4128Md5,
    #[serde(rename = "TLS_RSA_WITH_RC4_128_SHA")]
    TlsRsaWithRc4128Sha,
    #[serde(rename = "TLS_RSA_WITH_AES_128_CBC_SHA")]
    TlsRsaWithAes128CbcSha,
    #[serde(rename = "TLS_RSA_WITH_AES_256_CBC_SHA")]
    TlsRsaWithAes256CbcSha,
    #[serde(rename = "TLS_RSA_WITH_AES_128_CBC_SHA256")]
    TlsRsaWithAes128CbcSha256,
    #[serde(rename = "TLS_RSA_WITH_AES_256_CBC_SHA256")]
    TlsRsaWithAes256CbcSha256,
}

impl CipherSuiteName {
    #[must_use]
    pub const fn to_supported(self) -> SupportedCipherSuite {
        match self {
            Self::TlsRsaWithRc4128Md5 => cipher_suite::TLS_RSA_WITH_RC4_128_MD5,
            Self::TlsRsaWithRc4128Sha => cipher_suite::TLS_RSA_WITH_RC4_128_SHA,
            Self::TlsRsaWithAes128CbcSha => cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA,
            Self::TlsRsaWithAes256CbcSha => cipher_suite::TLS_RSA_WITH_AES_256_CBC_SHA,
            Self::TlsRsaWithAes128CbcSha256 => cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256,
            Self::TlsRsaWithAes256CbcSha256 => cipher_suite::TLS_RSA_WITH_AES_256_CBC_SHA256,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum AuditProfile {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "dirty_sdk_6_7")]
    DirtySdk67,
    #[default]
    #[serde(rename = "builtin")]
    Builtin,
    #[serde(rename = "dirty_sdk_8_18")]
    DirtySdk818,
    #[serde(rename = "dirty_sdk_14_2")]
    DirtySdk142,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListenerTlsConfig {
    pub cert_pem: PathBuf,
    pub key_pem: PathBuf,
    #[serde(default = "default_min_tls_version")]
    pub min_version: TlsVersionName,
    #[serde(default = "default_max_tls_version")]
    pub max_version: TlsVersionName,
    #[serde(default = "default_cipher_suites")]
    pub cipher_suites: Vec<CipherSuiteName>,
    #[serde(default)]
    pub audit_profile: AuditProfile,
    #[serde(default)]
    pub strict_audit: bool,
    #[serde(default)]
    pub expected_hostnames: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListenerConfig {
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub bind: SocketAddr,
    pub protocol: ListenerProtocol,
    #[serde(default)]
    pub include_empty_lists: Option<bool>,
    #[serde(default)]
    pub max_connections: Option<usize>,
    #[serde(default)]
    pub max_frame_bytes: Option<usize>,
    #[serde(default)]
    pub handshake_timeout_secs: Option<u64>,
    #[serde(default)]
    pub io_timeout_secs: Option<u64>,
    #[serde(default)]
    pub payload_preview_bytes: Option<usize>,
    #[serde(default)]
    pub tls: Option<ListenerTlsConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteTargetConfig {
    #[serde(default)]
    pub hostname: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub default_dns_addr: u32,
    #[serde(default)]
    pub include_empty_lists: Option<bool>,
    #[serde(default)]
    pub ca_cert_pems: Vec<PathBuf>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteConfig {
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub service_names: Vec<String>,
    #[serde(default)]
    pub environments: Vec<String>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub listeners: Vec<String>,
    pub target: RouteTargetConfig,
}

/// Validated TLS material and audit report for a single listener.
#[derive(Debug, Clone)]
pub struct ValidatedListenerTls {
    pub cert_path: PathBuf,
    pub key_path: PathBuf,
    pub min_version: TlsVersionName,
    pub max_version: TlsVersionName,
    pub audit_profile: AuditProfile,
    pub audit: Option<ProtoSslCertAudit>,
    pub warnings: Vec<String>,
    pub acceptor: TlsAcceptor,
}

/// Validated listener ready to bind and serve.
#[derive(Debug, Clone)]
pub struct ValidatedListener {
    pub name: String,
    pub bind: SocketAddr,
    pub protocol: ListenerProtocol,
    pub include_empty_lists: bool,
    pub max_connections: usize,
    pub max_frame_bytes: usize,
    pub handshake_timeout: Duration,
    pub io_timeout: Duration,
    pub payload_preview_bytes: usize,
    pub tls: Option<ValidatedListenerTls>,
}

/// Validated route entry with preloaded DER CA blobs.
#[derive(Debug, Clone)]
pub struct ValidatedRoute {
    pub name: String,
    pub service_names_lower: Vec<String>,
    pub environments_lower: Vec<String>,
    pub platforms_lower: Vec<String>,
    pub listeners: Vec<String>,
    pub hostname: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    pub secure: bool,
    pub default_dns_addr: u32,
    pub include_empty_lists: Option<bool>,
    pub ca_certificates_der: Vec<Vec<u8>>,
}

/// Complete validated configuration with all paths resolved against the TOML file's directory.
#[derive(Debug, Clone)]
pub struct ValidatedConfig {
    pub config_path: PathBuf,
    pub config_dir: PathBuf,
    pub log_filter: String,
    pub listeners: Vec<ValidatedListener>,
    pub routes: Vec<ValidatedRoute>,
    pub warnings: Vec<String>,
}

impl ValidatedConfig {
    /// Load and validate a TOML configuration file from disk without binding sockets.
    pub fn load_from_path(config_path: &Path, check_files: bool) -> Result<Self, ConfigError> {
        let abs_config = if config_path.is_absolute() {
            config_path.to_path_buf()
        } else {
            std::env::current_dir()
                .map_err(|source| ConfigError::Read {
                    path: config_path.to_path_buf(),
                    source,
                })?
                .join(config_path)
        };
        let config_dir = abs_config
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));

        let text = fs::read_to_string(&abs_config).map_err(|source| ConfigError::Read {
            path: abs_config.clone(),
            source,
        })?;
        let raw: RedirectorServiceConfig =
            toml::from_str(&text).map_err(|source| ConfigError::Parse {
                path: abs_config.clone(),
                source: Box::new(source),
            })?;

        Self::from_raw(raw, abs_config, config_dir, check_files)
    }

    /// Validate an already-parsed [`RedirectorServiceConfig`] relative to `config_dir`.
    pub fn from_raw(
        raw: RedirectorServiceConfig,
        config_path: PathBuf,
        config_dir: PathBuf,
        check_files: bool,
    ) -> Result<Self, ConfigError> {
        if raw.logging.filter.trim().is_empty() {
            return Err(ConfigError::Validation {
                field: "logging.filter".to_owned(),
                reason: "must not be empty".to_owned(),
            });
        }
        if let Err(err) = EnvFilter::try_new(&raw.logging.filter) {
            return Err(ConfigError::Validation {
                field: "logging.filter".to_owned(),
                reason: format!("invalid tracing filter expression: {err}"),
            });
        }
        validate_limits("limits", &raw.limits)?;

        let mut all_listener_names = HashSet::new();
        let mut enabled_listeners = Vec::new();

        for (idx, listener) in raw.listeners.iter().enumerate() {
            let prefix = format!("listeners[{idx}]");
            let name = listener.name.trim().to_owned();
            if name.is_empty() {
                return Err(ConfigError::Validation {
                    field: format!("{prefix}.name"),
                    reason: "listener name must not be empty".to_owned(),
                });
            }
            if !all_listener_names.insert(name.clone()) {
                return Err(ConfigError::Validation {
                    field: format!("{prefix}.name"),
                    reason: format!("duplicate listener name '{name}'"),
                });
            }
            if !listener.enabled {
                continue;
            }

            let max_connections = listener
                .max_connections
                .unwrap_or(raw.limits.max_connections);
            let max_frame_bytes = listener
                .max_frame_bytes
                .unwrap_or(raw.limits.max_frame_bytes);
            let handshake_timeout_secs = listener
                .handshake_timeout_secs
                .unwrap_or(raw.limits.handshake_timeout_secs);
            let io_timeout_secs = listener
                .io_timeout_secs
                .unwrap_or(raw.limits.io_timeout_secs);
            let payload_preview_bytes = listener
                .payload_preview_bytes
                .unwrap_or(raw.limits.payload_preview_bytes);

            let effective_limits = LimitsConfig {
                max_connections,
                max_frame_bytes,
                handshake_timeout_secs,
                io_timeout_secs,
                payload_preview_bytes,
            };
            validate_limits(&prefix, &effective_limits)?;

            for other in &enabled_listeners {
                let other: &ValidatedListener = other;
                if bind_addrs_collide(listener.bind, other.bind) {
                    return Err(ConfigError::Validation {
                        field: format!("{prefix}.bind"),
                        reason: format!(
                            "bind address {} collides with listener '{}' ({})",
                            listener.bind, other.name, other.bind
                        ),
                    });
                }
            }

            let tls = match &listener.tls {
                Some(tls_cfg) => Some(validate_listener_tls(
                    &format!("{prefix}.tls"),
                    &config_dir,
                    tls_cfg,
                    check_files,
                )?),
                None => None,
            };

            enabled_listeners.push(ValidatedListener {
                name,
                bind: listener.bind,
                protocol: listener.protocol,
                include_empty_lists: listener
                    .include_empty_lists
                    .unwrap_or_else(|| listener.protocol.default_include_empty_lists()),
                max_connections,
                max_frame_bytes,
                handshake_timeout: Duration::from_secs(handshake_timeout_secs),
                io_timeout: Duration::from_secs(io_timeout_secs),
                payload_preview_bytes,
                tls,
            });
        }

        if enabled_listeners.is_empty() {
            return Err(ConfigError::Validation {
                field: "listeners".to_owned(),
                reason: "at least one enabled listener must be configured".to_owned(),
            });
        }

        let enabled_listener_names: HashSet<&str> =
            enabled_listeners.iter().map(|l| l.name.as_str()).collect();
        let mut route_names = HashSet::new();
        let mut enabled_routes = Vec::new();

        for (idx, route) in raw.routes.iter().enumerate() {
            let prefix = format!("routes[{idx}]");
            let name = route.name.trim().to_owned();
            if name.is_empty() {
                return Err(ConfigError::Validation {
                    field: format!("{prefix}.name"),
                    reason: "route name must not be empty".to_owned(),
                });
            }
            if !route_names.insert(name.clone()) {
                return Err(ConfigError::Validation {
                    field: format!("{prefix}.name"),
                    reason: format!("duplicate route name '{name}'"),
                });
            }
            if !route.enabled {
                continue;
            }

            let service_names_lower = normalize_nonempty_list(
                &route.service_names,
                &format!("{prefix}.service_names"),
                true,
            )?;
            let environments_lower =
                normalize_optional_list(&route.environments, &format!("{prefix}.environments"))?;
            let platforms_lower =
                normalize_optional_list(&route.platforms, &format!("{prefix}.platforms"))?;

            let mut target_listeners = Vec::new();
            for lname in &route.listeners {
                let trimmed = lname.trim();
                if trimmed.is_empty() {
                    return Err(ConfigError::Validation {
                        field: format!("{prefix}.listeners"),
                        reason: "listener reference must not be empty".to_owned(),
                    });
                }
                if !all_listener_names.contains(trimmed) {
                    return Err(ConfigError::Validation {
                        field: format!("{prefix}.listeners"),
                        reason: format!("unknown listener '{trimmed}'"),
                    });
                }
                target_listeners.push(trimmed.to_owned());
            }

            validate_route_target(&prefix, &route.target)?;

            let mut ca_certificates_der = Vec::new();
            if route.target.ca_cert_pems.len() > MAX_CERT_LIST_BLOBS {
                return Err(ConfigError::Validation {
                    field: format!("{prefix}.target.ca_cert_pems"),
                    reason: format!("too many CA certificate paths (max {MAX_CERT_LIST_BLOBS})"),
                });
            }
            for (cidx, rel) in route.target.ca_cert_pems.iter().enumerate() {
                let field = format!("{prefix}.target.ca_cert_pems[{cidx}]");
                let resolved = resolve_config_path(&config_dir, rel, &field)?;
                if check_files {
                    verify_readable_file(&resolved, &field)?;
                    let certs = load_pem_certificates_der(&resolved, &field)?;
                    ca_certificates_der.extend(certs);
                    if ca_certificates_der.len() > MAX_CERT_LIST_BLOBS {
                        return Err(ConfigError::Validation {
                            field: format!("{prefix}.target.ca_cert_pems"),
                            reason: format!(
                                "total loaded CA certificates ({}) exceeds maximum ({MAX_CERT_LIST_BLOBS})",
                                ca_certificates_der.len()
                            ),
                        });
                    }
                }
            }

            let attached_enabled: Vec<&ValidatedListener> = enabled_listeners
                .iter()
                .filter(|l| {
                    target_listeners.is_empty() || target_listeners.iter().any(|n| n == &l.name)
                })
                .collect();

            if !route.target.ca_cert_pems.is_empty() {
                let explicit_fire1_v2 = !target_listeners.is_empty()
                    && attached_enabled
                        .iter()
                        .any(|l| l.protocol == ListenerProtocol::Fire1V2);
                let only_fire1_v2 = !attached_enabled.is_empty()
                    && attached_enabled
                        .iter()
                        .all(|l| l.protocol == ListenerProtocol::Fire1V2);
                if explicit_fire1_v2 || only_fire1_v2 {
                    return Err(ConfigError::Validation {
                        field: format!("{prefix}.target.ca_cert_pems"),
                        reason:
                            "Blaze 2.x (fire1_v2) ServerInstanceInfo does not support CERT lists"
                                .to_owned(),
                    });
                }

                let total_cert_bytes: usize = ca_certificates_der.iter().map(Vec::len).sum();
                let estimated_wire_bytes =
                    total_cert_bytes.saturating_add(CERT_FRAME_OVERHEAD_BYTES);
                for l in &attached_enabled {
                    if l.protocol != ListenerProtocol::Fire1V2
                        && estimated_wire_bytes > l.max_frame_bytes
                    {
                        return Err(ConfigError::Validation {
                            field: format!("{prefix}.target.ca_cert_pems"),
                            reason: format!(
                                "loaded CA certificates ({total_cert_bytes} bytes + overhead) exceed max_frame_bytes ({}) on listener '{}'",
                                l.max_frame_bytes, l.name
                            ),
                        });
                    }
                }
            }

            enabled_routes.push(ValidatedRoute {
                name,
                service_names_lower,
                environments_lower,
                platforms_lower,
                listeners: target_listeners,
                hostname: route.target.hostname.trim().to_owned(),
                ip: route.target.ip,
                port: route.target.port,
                secure: route.target.secure,
                default_dns_addr: route.target.default_dns_addr,
                include_empty_lists: route.target.include_empty_lists,
                ca_certificates_der,
            });
        }

        check_route_conflicts(&enabled_routes, &enabled_listener_names)?;

        let mut warnings = Vec::new();
        for l in &enabled_listeners {
            let active_count = enabled_routes
                .iter()
                .filter(|r| r.listeners.is_empty() || r.listeners.iter().any(|n| n == &l.name))
                .count();
            if active_count == 0 {
                warnings.push(format!(
                    "enabled listener '{}' has no active routes configured",
                    l.name
                ));
            }
        }
        for r in &enabled_routes {
            if !r.listeners.is_empty()
                && !r
                    .listeners
                    .iter()
                    .any(|n| enabled_listener_names.contains(n.as_str()))
            {
                warnings.push(format!(
                    "enabled route '{}' only references disabled listeners ({:?})",
                    r.name, r.listeners
                ));
            }
        }

        Ok(Self {
            config_path,
            config_dir,
            log_filter: raw.logging.filter,
            listeners: enabled_listeners,
            routes: enabled_routes,
            warnings,
        })
    }

    /// Return all routes applicable to `listener_name`.
    #[must_use]
    pub fn routes_for_listener(&self, listener_name: &str) -> Vec<ValidatedRoute> {
        self.routes
            .iter()
            .filter(|r| {
                r.listeners.is_empty() || r.listeners.iter().any(|name| name == listener_name)
            })
            .cloned()
            .collect()
    }
}

fn validate_limits(prefix: &str, limits: &LimitsConfig) -> Result<(), ConfigError> {
    if !(1..=65_535).contains(&limits.max_connections) {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.max_connections"),
            reason: "must be in 1..=65535".to_owned(),
        });
    }
    if !(MIN_MAX_FRAME_BYTES..=MAX_MAX_FRAME_BYTES).contains(&limits.max_frame_bytes) {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.max_frame_bytes"),
            reason: format!("must be in {MIN_MAX_FRAME_BYTES}..={MAX_MAX_FRAME_BYTES}"),
        });
    }
    if !(1..=300).contains(&limits.handshake_timeout_secs) {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.handshake_timeout_secs"),
            reason: "must be in 1..=300".to_owned(),
        });
    }
    if !(1..=300).contains(&limits.io_timeout_secs) {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.io_timeout_secs"),
            reason: "must be in 1..=300".to_owned(),
        });
    }
    if limits.payload_preview_bytes > limits.max_frame_bytes {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.payload_preview_bytes"),
            reason: format!(
                "must not exceed max_frame_bytes ({})",
                limits.max_frame_bytes
            ),
        });
    }
    Ok(())
}

fn validate_listener_tls(
    field_prefix: &str,
    config_dir: &Path,
    tls: &ListenerTlsConfig,
    check_files: bool,
) -> Result<ValidatedListenerTls, ConfigError> {
    let cert_field = format!("{field_prefix}.cert_pem");
    let key_field = format!("{field_prefix}.key_pem");
    let cert_path = resolve_config_path(config_dir, &tls.cert_pem, &cert_field)?;
    let key_path = resolve_config_path(config_dir, &tls.key_pem, &key_field)?;

    if tls.min_version > tls.max_version {
        return Err(ConfigError::Validation {
            field: format!("{field_prefix}.min_version"),
            reason: format!(
                "min_version ({}) must not exceed max_version ({})",
                tls.min_version.label(),
                tls.max_version.label()
            ),
        });
    }
    if tls.cipher_suites.is_empty() {
        return Err(ConfigError::Validation {
            field: format!("{field_prefix}.cipher_suites"),
            reason: "must contain at least one cipher suite".to_owned(),
        });
    }
    if tls.strict_audit && tls.audit_profile == AuditProfile::None {
        return Err(ConfigError::Validation {
            field: format!("{field_prefix}.strict_audit"),
            reason: "strict_audit = true cannot be combined with audit_profile = \"none\""
                .to_owned(),
        });
    }

    let versions: Vec<&'static SupportedProtocolVersion> = [
        TlsVersionName::Tls12,
        TlsVersionName::Tls11,
        TlsVersionName::Tls10,
        TlsVersionName::Ssl3,
    ]
    .into_iter()
    .filter(|v| *v >= tls.min_version && *v <= tls.max_version)
    .map(TlsVersionName::to_supported)
    .collect();

    let suites: Vec<SupportedCipherSuite> = tls
        .cipher_suites
        .iter()
        .copied()
        .map(CipherSuiteName::to_supported)
        .collect();

    let hosts: Vec<String> = tls
        .expected_hostnames
        .iter()
        .map(|h| h.trim().to_owned())
        .filter(|h| !h.is_empty())
        .collect();
    let host_refs: Vec<&str> = hosts.iter().map(String::as_str).collect();

    if !check_files {
        // Construct a dummy check only on version/suite compatibility without requiring files on disk.
        let any_compatible = versions
            .iter()
            .any(|v| suites.iter().any(|s| s.supports_version(v.version)));
        if !any_compatible {
            return Err(ConfigError::Validation {
                field: format!("{field_prefix}.cipher_suites"),
                reason: "no configured cipher suite is compatible with the selected TLS versions"
                    .to_owned(),
            });
        }
        // Build an unused self-signed-free error if files are required later; caller passed check_files = false.
        let dummy_key = blaze_runtime::legacy_tls::self_signed::SelfSignedParams::for_hostnames([
            "check-only.invalid",
        ])
        .generate()
        .and_then(|g| g.into_certified_key())
        .map_err(|source| ConfigError::Tls {
            field: field_prefix.to_owned(),
            source: CertError::Tls(source),
        })?;
        let acceptor = protossl_acceptor_with_policy(Arc::new(dummy_key), &versions, &suites)
            .map_err(|source| ConfigError::Tls {
                field: field_prefix.to_owned(),
                source,
            })?;
        return Ok(ValidatedListenerTls {
            cert_path,
            key_path,
            min_version: tls.min_version,
            max_version: tls.max_version,
            audit_profile: tls.audit_profile,
            audit: None,
            warnings: Vec::new(),
            acceptor,
        });
    }

    verify_readable_file(&cert_path, &cert_field)?;
    verify_readable_file(&key_path, &key_field)?;

    let (certified_key, audit, mut warnings) = match audit_spec(tls.audit_profile) {
        None => {
            let key = CertifiedKey::from_pem_files(&cert_path, &key_path).map_err(|e| {
                ConfigError::Tls {
                    field: field_prefix.to_owned(),
                    source: CertError::Tls(e),
                }
            })?;
            (key, None, Vec::new())
        }
        Some((cas, options)) => {
            let (key, audit) =
                load_and_audit_pem_with_options(&cert_path, &key_path, &host_refs, cas, options)
                    .map_err(|source| ConfigError::Tls {
                        field: field_prefix.to_owned(),
                        source,
                    })?;
            let reasons = audit.failure_reasons();
            if !reasons.is_empty() {
                let joined = reasons.join("; ");
                if tls.strict_audit {
                    return Err(ConfigError::StrictProtoSslAudit {
                        field: field_prefix.to_owned(),
                        reasons: joined,
                    });
                }
                (key, Some(audit), reasons)
            } else {
                (key, Some(audit), Vec::new())
            }
        }
    };

    if let Ok(leaf) = certified_key.parse_leaf() {
        let validity = leaf.validity();
        if !validity.is_valid() {
            warnings.push(format!(
                "leaf certificate is outside its X.509 validity window (notBefore={}, notAfter={})",
                validity.not_before, validity.not_after
            ));
        }
    }

    let acceptor = protossl_acceptor_with_policy(Arc::new(certified_key), &versions, &suites)
        .map_err(|source| ConfigError::Tls {
            field: field_prefix.to_owned(),
            source,
        })?;

    Ok(ValidatedListenerTls {
        cert_path,
        key_path,
        min_version: tls.min_version,
        max_version: tls.max_version,
        audit_profile: tls.audit_profile,
        audit,
        warnings,
        acceptor,
    })
}

fn audit_spec(profile: AuditProfile) -> Option<(&'static [KnownProtoSslCa], ProtoSslAuditOptions)> {
    match profile {
        AuditProfile::None => None,
        AuditProfile::DirtySdk67 => Some((
            DIRTYSDK_6_7_PROTOSSL_CAS,
            ProtoSslAuditOptions::dirty_sdk_6_7(),
        )),
        AuditProfile::Builtin => Some((BUILTIN_PROTOSSL_CAS, ProtoSslAuditOptions::default())),
        AuditProfile::DirtySdk818 => {
            Some((DIRTYSDK_8_18_PROTOSSL_CAS, ProtoSslAuditOptions::default()))
        }
        AuditProfile::DirtySdk142 => {
            Some((DIRTYSDK_14_2_PROTOSSL_CAS, ProtoSslAuditOptions::default()))
        }
    }
}

fn validate_route_target(prefix: &str, target: &RouteTargetConfig) -> Result<(), ConfigError> {
    if target.ip.is_unspecified() || target.ip.is_broadcast() || target.ip.is_multicast() {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.target.ip"),
            reason: format!(
                "{} must be a concrete unicast IPv4 address (never 0.0.0.0/broadcast/multicast)",
                target.ip
            ),
        });
    }
    if target.port == 0 {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.target.port"),
            reason: "port must be in 1..=65535".to_owned(),
        });
    }
    let host = target.hostname.trim();
    if target.secure && host.is_empty() {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.target.hostname"),
            reason: "hostname must not be empty when target.secure = true".to_owned(),
        });
    }
    if host.contains("://") || host.contains('/') || host.chars().any(char::is_whitespace) {
        return Err(ConfigError::Validation {
            field: format!("{prefix}.target.hostname"),
            reason: "must be a bare hostname/IP without scheme, path, or whitespace".to_owned(),
        });
    }
    Ok(())
}

fn normalize_nonempty_list(
    items: &[String],
    field: &str,
    require_non_empty: bool,
) -> Result<Vec<String>, ConfigError> {
    let normalized = normalize_optional_list(items, field)?;
    if require_non_empty && normalized.is_empty() {
        return Err(ConfigError::Validation {
            field: field.to_owned(),
            reason: "must contain at least one non-empty entry".to_owned(),
        });
    }
    Ok(normalized)
}

fn normalize_optional_list(items: &[String], field: &str) -> Result<Vec<String>, ConfigError> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for raw in items {
        let lower = raw.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return Err(ConfigError::Validation {
                field: field.to_owned(),
                reason: "entries must not be empty or whitespace".to_owned(),
            });
        }
        if seen.insert(lower.clone()) {
            out.push(lower);
        }
    }
    Ok(out)
}

fn check_route_conflicts(
    routes: &[ValidatedRoute],
    enabled_listener_names: &HashSet<&str>,
) -> Result<(), ConfigError> {
    for listener_name in enabled_listener_names {
        let active: Vec<&ValidatedRoute> = routes
            .iter()
            .filter(|r| r.listeners.is_empty() || r.listeners.iter().any(|n| n == listener_name))
            .collect();

        let mut exact_keys: HashMap<(String, Option<String>, Option<String>), &str> =
            HashMap::new();
        for route in active {
            let envs: Vec<Option<String>> = if route.environments_lower.is_empty() {
                vec![None]
            } else {
                route.environments_lower.iter().cloned().map(Some).collect()
            };
            let plats: Vec<Option<String>> = if route.platforms_lower.is_empty() {
                vec![None]
            } else {
                route.platforms_lower.iter().cloned().map(Some).collect()
            };
            for svc in &route.service_names_lower {
                for env in &envs {
                    for plat in &plats {
                        let key = (svc.clone(), env.clone(), plat.clone());
                        if let Some(prev) = exact_keys.insert(key, route.name.as_str()) {
                            return Err(ConfigError::Validation {
                                field: "routes".to_owned(),
                                reason: format!(
                                    "routes '{}' and '{}' define overlapping selector on listener '{}' for service='{}' env={:?} plat={:?}",
                                    prev, route.name, listener_name, svc, env, plat
                                ),
                            });
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn bind_addrs_collide(a: SocketAddr, b: SocketAddr) -> bool {
    if a.port() == 0 || a.port() != b.port() || a.is_ipv4() != b.is_ipv4() {
        return false;
    }
    a.ip() == b.ip() || a.ip().is_unspecified() || b.ip().is_unspecified()
}

fn resolve_config_path(
    config_dir: &Path,
    path: &Path,
    field: &str,
) -> Result<PathBuf, ConfigError> {
    if path.as_os_str().is_empty() {
        return Err(ConfigError::InvalidPath {
            field: field.to_owned(),
            reason: "path must not be empty".to_owned(),
        });
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(ConfigError::InvalidPath {
            field: field.to_owned(),
            reason: "parent-directory (`..`) traversal is not allowed in config paths".to_owned(),
        });
    }
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(config_dir.join(path))
    }
}

fn verify_readable_file(path: &Path, field: &str) -> Result<(), ConfigError> {
    let meta = fs::metadata(path).map_err(|e| ConfigError::MissingFile {
        field: field.to_owned(),
        path: path.to_path_buf(),
        reason: e.to_string(),
    })?;
    if !meta.is_file() {
        return Err(ConfigError::MissingFile {
            field: field.to_owned(),
            path: path.to_path_buf(),
            reason: "path exists but is not a regular file".to_owned(),
        });
    }
    fs::File::open(path).map_err(|e| ConfigError::MissingFile {
        field: field.to_owned(),
        path: path.to_path_buf(),
        reason: e.to_string(),
    })?;
    Ok(())
}

fn load_pem_certificates_der(path: &Path, field: &str) -> Result<Vec<Vec<u8>>, ConfigError> {
    let iter = CertificateDer::pem_file_iter(path).map_err(|e| ConfigError::MissingFile {
        field: field.to_owned(),
        path: path.to_path_buf(),
        reason: e.to_string(),
    })?;
    let mut out = Vec::new();
    for item in iter {
        let der = item.map_err(|e| ConfigError::Validation {
            field: field.to_owned(),
            reason: format!("invalid PEM certificate in {}: {e}", path.display()),
        })?;
        out.push(der.as_ref().to_vec());
    }
    if out.is_empty() {
        return Err(ConfigError::Validation {
            field: field.to_owned(),
            reason: format!("no CERTIFICATE blocks found in {}", path.display()),
        });
    }
    Ok(out)
}

fn default_true() -> bool {
    true
}

fn default_log_filter() -> String {
    "blaze_redirector=info,blaze_runtime=info".to_owned()
}

fn default_max_connections() -> usize {
    512
}

fn default_max_frame_bytes() -> usize {
    65_536
}

fn default_handshake_timeout_secs() -> u64 {
    15
}

fn default_io_timeout_secs() -> u64 {
    15
}

fn default_min_tls_version() -> TlsVersionName {
    TlsVersionName::Ssl3
}

fn default_max_tls_version() -> TlsVersionName {
    TlsVersionName::Tls11
}

fn default_cipher_suites() -> Vec<CipherSuiteName> {
    vec![
        CipherSuiteName::TlsRsaWithRc4128Sha,
        CipherSuiteName::TlsRsaWithRc4128Md5,
        CipherSuiteName::TlsRsaWithAes128CbcSha,
        CipherSuiteName::TlsRsaWithAes256CbcSha,
    ]
}

#[cfg(test)]
mod tests;
