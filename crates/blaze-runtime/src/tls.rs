//! EA DirtySDK / ProtoSSL X.509 certificate auditing and `legacy-tls` presets for Blaze servers.

use std::path::Path;
use std::sync::Arc;

use legacy_tls::x509_parser::prelude::{X509Certificate, X509Name};
use legacy_tls::{TLS1X_AES_CBC_SUITES, cipher_suite, version};
use thiserror::Error;

pub use legacy_tls::tokio::TlsAcceptor;
pub use legacy_tls::{CertifiedKey, ServerConfig};

/// Errors returned while loading or auditing a PEM certificate chain and RSA private key.
#[non_exhaustive]
#[derive(Debug, Error)]
pub enum CertError {
    #[error(transparent)]
    Tls(#[from] legacy_tls::Error),
    #[error("certificate failed required Old ProtoSSL preflight checks: {0}")]
    ProtoSslPreflightFailed(String),
}

/// ProtoSSL CA descriptor matching ProtoSSL's issuer matcher (`C, ST, L, O, CN`, ignoring `OU`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownProtoSslCa {
    pub label: &'static str,
    pub scope: &'static str,
    pub country: Option<&'static str>,
    pub state: Option<&'static str>,
    pub locality: Option<&'static str>,
    pub organization: Option<&'static str>,
    pub common_name: Option<&'static str>,
    pub modulus_bytes: usize,
}

/// Standard 5 built-in EA ProtoSSL root/intermediate CAs shipped in Blaze 3.x DirtySDK builds.
pub const BUILTIN_PROTOSSL_CAS: &[KnownProtoSslCa] = &[
    KnownProtoSslCa {
        label: "EA OTG3 Certificate Authority",
        scope: "built-in (Blaze + DirtyHttp)",
        country: Some("US"),
        state: Some("California"),
        locality: Some("Redwood City"),
        organization: Some("Electronic Arts, Inc."),
        common_name: Some("OTG3 Certificate Authority"),
        modulus_bytes: 128,
    },
    KnownProtoSslCa {
        label: "RSA Secure Server CA",
        scope: "built-in (Blaze + DirtyHttp)",
        country: Some("US"),
        state: None,
        locality: None,
        organization: Some("RSA Data Security, Inc."),
        common_name: None,
        modulus_bytes: 125,
    },
    KnownProtoSslCa {
        label: "Equifax Secure CA",
        scope: "built-in (Blaze + DirtyHttp)",
        country: Some("US"),
        state: None,
        locality: None,
        organization: Some("Equifax"),
        common_name: None,
        modulus_bytes: 128,
    },
    KnownProtoSslCa {
        label: "VeriSign Class 3 Secure Server CA",
        scope: "built-in (Blaze + DirtyHttp)",
        country: Some("US"),
        state: None,
        locality: None,
        organization: Some("VeriSign, Inc."),
        common_name: Some("VeriSign Class 3 Secure Server CA"),
        modulus_bytes: 256,
    },
    KnownProtoSslCa {
        label: "GeoTrust SSL CA",
        scope: "built-in (Blaze + DirtyHttp)",
        country: Some("US"),
        state: None,
        locality: None,
        organization: Some("GeoTrust, Inc."),
        common_name: Some("GeoTrust SSL CA"),
        modulus_bytes: 256,
    },
];

/// Built-in 4-CA bundle shipped in DirtySDK 6.x / 7.x ProtoSSL builds (`OTG3`, `RSA Data
/// Security`, `Equifax`, and `VeriSign Class 3`; omits `GeoTrust` and `GOS 2011/2013`).
pub const DIRTYSDK_6_7_PROTOSSL_CAS: &[KnownProtoSslCa] = &[
    BUILTIN_PROTOSSL_CAS[0],
    BUILTIN_PROTOSSL_CAS[1],
    BUILTIN_PROTOSSL_CAS[2],
    BUILTIN_PROTOSSL_CAS[3],
];

/// Built-in EA `GOS 2011 Certificate Authority` (2048-bit RSA modulus, `e = 17`) shipped in
/// DirtySDK 8.18.x / Blaze 3.19 clients.
pub const GOS_2011_CA: KnownProtoSslCa = KnownProtoSslCa {
    label: "EA GOS 2011 Certificate Authority",
    scope: "built-in (Blaze + DirtyHttp)",
    country: Some("US"),
    state: Some("California"),
    locality: Some("Redwood City"),
    organization: Some("Electronic Arts, Inc."),
    common_name: Some("GOS 2011 Certificate Authority"),
    modulus_bytes: 256,
};

/// Built-in 4-CA bundle shipped in DirtySDK 8.18.7.0 / Blaze 3.19 ProtoSSL builds.
pub const DIRTYSDK_8_18_PROTOSSL_CAS: &[KnownProtoSslCa] = &[
    BUILTIN_PROTOSSL_CAS[0],
    GOS_2011_CA,
    BUILTIN_PROTOSSL_CAS[3],
    BUILTIN_PROTOSSL_CAS[4],
];

/// Built-in EA `GOS 2013 Certificate Authority` (2048-bit RSA modulus) shipped in DirtySDK 14.x.
pub const GOS_2013_CA: KnownProtoSslCa = KnownProtoSslCa {
    label: "EA GOS 2013 Certificate Authority",
    scope: "built-in (Blaze + DirtyHttp)",
    country: Some("US"),
    state: Some("California"),
    locality: Some("Redwood City"),
    organization: Some("Electronic Arts, Inc."),
    common_name: Some("GOS 2013 Certificate Authority"),
    modulus_bytes: 256,
};

/// Built-in `VeriSign Class 3 Public Primary Certification Authority - G5` (2048-bit RSA modulus).
pub const VERISIGN_CLASS_3_G5_CA: KnownProtoSslCa = KnownProtoSslCa {
    label: "VeriSign Class 3 Public Primary Certification Authority - G5",
    scope: "built-in (Blaze + DirtyHttp)",
    country: Some("US"),
    state: None,
    locality: None,
    organization: Some("VeriSign, Inc."),
    common_name: Some("VeriSign Class 3 Public Primary Certification Authority - G5"),
    modulus_bytes: 256,
};

/// Built-in 6-CA bundle shipped in DirtySDK 14.2 / Blaze 14.2 ProtoSSL builds.
pub const DIRTYSDK_14_2_PROTOSSL_CAS: &[KnownProtoSslCa] = &[
    GOS_2011_CA,
    GOS_2013_CA,
    BUILTIN_PROTOSSL_CAS[3],
    VERISIGN_CLASS_3_G5_CA,
    BUILTIN_PROTOSSL_CAS[4],
    BUILTIN_PROTOSSL_CAS[0],
];

const OID_RSA_ENCRYPTION: &str = "1.2.840.113549.1.1.1";
const OID_MD2_WITH_RSA: &str = "1.2.840.113549.1.1.2";
const OID_MD5_WITH_RSA: &str = "1.2.840.113549.1.1.4";
const OID_SHA1_WITH_RSA: &str = "1.2.840.113549.1.1.5";

/// Maximum X.509 serial number byte length accepted by legacy ProtoSSL (error `0x1003`).
pub const PROTOSSL_MAX_SERIAL_BYTES: usize = 32;
/// Maximum RSA public key modulus size in bits supported by legacy ProtoSSL `CryptRSA`.
pub const PROTOSSL_MAX_RSA_MODULUS_BITS: usize = 4096;
/// Maximum RSA leaf key modulus size in bits accepted by DirtySDK 6.4 / 7.0 ProtoSSL
/// (`<= 0x81` DER bytes / 1024-bit RSA maximum).
pub const PROTOSSL_DIRTYSDK_6_7_MAX_RSA_MODULUS_BITS: usize = 1024;

/// Policy options controlling [`ProtoSslCertAudit`] leaf-key and hostname matching checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtoSslAuditOptions {
    /// Maximum accepted leaf RSA modulus size in bits (`4096` for DirtySDK 8.x+, `1024` for 6.x/7.x).
    pub max_rsa_modulus_bits: usize,
    /// When `true`, hostnames must match `Subject.CN` via exact case-sensitive string equality
    /// (no wildcard `*` expansion and no SAN fallback), matching DirtySDK 6.4 / 7.0 `strcmp`.
    pub exact_case_sensitive_cn_only: bool,
}

impl Default for ProtoSslAuditOptions {
    fn default() -> Self {
        Self {
            max_rsa_modulus_bits: PROTOSSL_MAX_RSA_MODULUS_BITS,
            exact_case_sensitive_cn_only: false,
        }
    }
}

impl ProtoSslAuditOptions {
    /// Strict audit policy matching DirtySDK 6.4 / 7.0 ProtoSSL (`<= 1024`-bit RSA leaf, exact
    /// case-sensitive `Subject.CN` match without wildcards or SANs).
    #[must_use]
    pub const fn dirty_sdk_6_7() -> Self {
        Self {
            max_rsa_modulus_bits: PROTOSSL_DIRTYSDK_6_7_MAX_RSA_MODULUS_BITS,
            exact_case_sensitive_cn_only: true,
        }
    }
}
/// Maximum SSL 3.0 handshake record wire size (`5 + payload_len <= 0x4400`) accepted by legacy
/// ProtoSSL (error `0x1007`).
pub const PROTOSSL_MAX_HANDSHAKE_RECORD_BYTES: usize = 0x4400;

/// Single hostname match outcome recorded in [`ProtoSslCertAudit`].
#[derive(Debug, Clone)]
pub struct HostnameCheck {
    pub hostname: String,
    pub matched: bool,
}

/// Compatibility audit report for an X.509 leaf certificate against legacy ProtoSSL parser rules.
#[derive(Debug, Clone)]
pub struct ProtoSslCertAudit {
    pub leaf_sha256_hex: String,
    pub rsa_modulus_bits: usize,
    pub max_rsa_modulus_bits: usize,
    pub rsa_modulus_bits_ok: bool,
    pub serial_bytes_len: usize,
    pub serial_len_ok: bool,
    pub cert_chain_record_bytes: usize,
    pub cert_chain_record_ok: bool,
    pub subject_cn: Option<String>,
    pub subject_sans: Vec<String>,
    pub issuer_summary: String,
    pub inner_sig_oid: String,
    pub outer_sig_oid: String,
    pub signature_bytes_len: usize,
    pub matched_ca: Option<KnownProtoSslCa>,
    pub ca_sig_len_matches: bool,
    pub inner_oid_accepted_by_protossl: bool,
    pub outer_oid_triggers_zero_digest: bool,
    pub hostname_checks: Vec<HostnameCheck>,
}

impl ProtoSslCertAudit {
    pub fn all_hostnames_matched(&self) -> bool {
        self.hostname_checks.iter().all(|c| c.matched)
    }

    pub fn old_protossl_ready_for_blaze(&self) -> bool {
        self.matched_ca
            .is_some_and(|ca| ca.scope.starts_with("built-in"))
            && self.ca_sig_len_matches
            && self.inner_oid_accepted_by_protossl
            && self.outer_oid_triggers_zero_digest
            && self.serial_len_ok
            && self.rsa_modulus_bits_ok
            && self.cert_chain_record_ok
            && self.all_hostnames_matched()
    }

    pub fn failure_reasons(&self) -> Vec<String> {
        let mut reasons = Vec::new();
        for check in self.hostname_checks.iter().filter(|c| !c.matched) {
            reasons.push(format!(
                "hostname '{}' does not match subject CN ({:?}) or exact literal SANs ({:?})",
                check.hostname, self.subject_cn, self.subject_sans
            ));
        }
        if !self.serial_len_ok {
            reasons.push(format!(
                "leaf X.509 serial number length {} exceeds legacy ProtoSSL limit of {} bytes (triggers parse error 0x1003)",
                self.serial_bytes_len, PROTOSSL_MAX_SERIAL_BYTES
            ));
        }
        if !self.rsa_modulus_bits_ok {
            reasons.push(format!(
                "leaf RSA modulus size {} bits exceeds legacy ProtoSSL CryptRSA limit of {} bits",
                self.rsa_modulus_bits, self.max_rsa_modulus_bits
            ));
        }
        if !self.cert_chain_record_ok {
            reasons.push(format!(
                "Certificate handshake record length {} bytes exceeds legacy ProtoSSL buffer limit of {} bytes (triggers error 0x1007)",
                self.cert_chain_record_bytes, PROTOSSL_MAX_HANDSHAKE_RECORD_BYTES
            ));
        }
        match self.matched_ca {
            None => reasons.push(format!(
                "issuer '{}' did not match any configured ProtoSSL CA",
                self.issuer_summary
            )),
            Some(ca) => {
                if !ca.scope.starts_with("built-in") {
                    reasons.push(format!(
                        "issuer matched '{}' ({}), which is not a built-in ProtoSSL CA",
                        ca.label, ca.scope
                    ));
                }
                if !self.ca_sig_len_matches {
                    reasons.push(format!(
                        "signature byte length {} does not equal matched CA '{}' modulus length {}",
                        self.signature_bytes_len, ca.label, ca.modulus_bytes
                    ));
                }
            }
        }
        if !self.inner_oid_accepted_by_protossl {
            reasons.push(format!(
                "inner tbsCertificate.signature OID '{}' is not accepted by legacy ProtoSSL (triggers parse error 0x1003)",
                self.inner_sig_oid
            ));
        }
        if !self.outer_oid_triggers_zero_digest {
            reasons.push(format!(
                "outer signatureAlgorithm OID '{}' is MD2/MD5/SHA-1 (ProtoSSL computes a real digest rather than iHashSize=0)",
                self.outer_sig_oid
            ));
        }
        reasons
    }
}

/// Audit a loaded [`CertifiedKey`] against a caller-selected CA bundle and `expected_hostnames`.
pub fn audit_certified_key_with_cas(
    key: &CertifiedKey,
    expected_hostnames: &[&str],
    known_cas: &[KnownProtoSslCa],
) -> Result<ProtoSslCertAudit, CertError> {
    audit_certified_key_with_options(
        key,
        expected_hostnames,
        known_cas,
        ProtoSslAuditOptions::default(),
    )
}

/// Audit a loaded [`CertifiedKey`] with explicit CA bundle and [`ProtoSslAuditOptions`].
pub fn audit_certified_key_with_options(
    key: &CertifiedKey,
    expected_hostnames: &[&str],
    known_cas: &[KnownProtoSslCa],
    options: ProtoSslAuditOptions,
) -> Result<ProtoSslCertAudit, CertError> {
    let leaf = key.parse_leaf()?;
    let cert_chain_record_bytes = 5usize
        + 4
        + 3
        + key
            .cert_chain()
            .iter()
            .map(|der| 3usize.saturating_add(der.len()))
            .sum::<usize>();

    Ok(audit_leaf_cert(
        key,
        &leaf,
        cert_chain_record_bytes,
        expected_hostnames,
        known_cas,
        options,
    ))
}

/// Load PEM files into a [`CertifiedKey`] and audit against DirtySDK 6.4 / 7.0 ProtoSSL rules
/// ([`DIRTYSDK_6_7_PROTOSSL_CAS`], `<= 1024`-bit RSA leaf, exact case-sensitive `Subject.CN`).
pub fn load_and_audit_pem_dirty_sdk_6_7(
    cert_path: &Path,
    key_path: &Path,
    expected_hostnames: &[&str],
) -> Result<(CertifiedKey, ProtoSslCertAudit), CertError> {
    let key = CertifiedKey::from_pem_files(cert_path, key_path)?;
    let audit = audit_certified_key_with_options(
        &key,
        expected_hostnames,
        DIRTYSDK_6_7_PROTOSSL_CAS,
        ProtoSslAuditOptions::dirty_sdk_6_7(),
    )?;
    Ok((key, audit))
}

/// Load PEM files into a [`CertifiedKey`] and audit against [`BUILTIN_PROTOSSL_CAS`].
pub fn load_and_audit_pem(
    cert_path: &Path,
    key_path: &Path,
    expected_hostnames: &[&str],
) -> Result<(CertifiedKey, ProtoSslCertAudit), CertError> {
    load_and_audit_pem_with_cas(
        cert_path,
        key_path,
        expected_hostnames,
        BUILTIN_PROTOSSL_CAS,
    )
}

/// Load PEM files into a [`CertifiedKey`] and audit against a caller-selected CA table.
pub fn load_and_audit_pem_with_cas(
    cert_path: &Path,
    key_path: &Path,
    expected_hostnames: &[&str],
    known_cas: &[KnownProtoSslCa],
) -> Result<(CertifiedKey, ProtoSslCertAudit), CertError> {
    load_and_audit_pem_with_options(
        cert_path,
        key_path,
        expected_hostnames,
        known_cas,
        ProtoSslAuditOptions::default(),
    )
}

/// Load PEM files into a [`CertifiedKey`] and audit against a caller-selected CA table and
/// [`ProtoSslAuditOptions`].
pub fn load_and_audit_pem_with_options(
    cert_path: &Path,
    key_path: &Path,
    expected_hostnames: &[&str],
    known_cas: &[KnownProtoSslCa],
    options: ProtoSslAuditOptions,
) -> Result<(CertifiedKey, ProtoSslCertAudit), CertError> {
    let key = CertifiedKey::from_pem_files(cert_path, key_path)?;
    let audit = audit_certified_key_with_options(&key, expected_hostnames, known_cas, options)?;
    Ok((key, audit))
}

/// Build a [`ServerConfig`] preset for legacy Old ProtoSSL clients (`SSL 3.0 RC4-128-SHA/MD5`).
pub fn ssl3_old_protossl_config(certified_key: Arc<CertifiedKey>) -> ServerConfig {
    ServerConfig::builder_with_protocol_versions(version::SSL3_ONLY)
        .expect("non-empty static protocol versions")
        .with_cipher_suites(&[
            cipher_suite::TLS_RSA_WITH_RC4_128_SHA,
            cipher_suite::TLS_RSA_WITH_RC4_128_MD5,
        ])
        .expect("non-empty static cipher suites")
        .with_no_client_auth()
        .with_certified_key(certified_key)
}

/// Build a [`TlsAcceptor`] preset for legacy Old ProtoSSL clients (`SSL 3.0 RC4-128-SHA/MD5`).
pub fn ssl3_old_protossl_acceptor(certified_key: Arc<CertifiedKey>) -> TlsAcceptor {
    TlsAcceptor::new(ssl3_old_protossl_config(certified_key))
}

/// Build a [`ServerConfig`] preset for DirtySDK 8.18+ SSL 3.0 clients supporting all four SSL 3.0
/// suites (`RC4-128-SHA`, `RC4-128-MD5`, `AES-128-CBC-SHA`, `AES-256-CBC-SHA`).
pub fn ssl3_old_protossl_all_ciphers_config(certified_key: Arc<CertifiedKey>) -> ServerConfig {
    ServerConfig::builder_with_protocol_versions(version::SSL3_ONLY)
        .expect("non-empty static protocol versions")
        .with_cipher_suites(legacy_tls::SSL3_CIPHER_SUITES)
        .expect("non-empty static cipher suites")
        .with_no_client_auth()
        .with_certified_key(certified_key)
}

/// Build a [`TlsAcceptor`] preset for DirtySDK 8.18+ SSL 3.0 clients supporting all four SSL 3.0
/// suites (`RC4-128-SHA`, `RC4-128-MD5`, `AES-128-CBC-SHA`, `AES-256-CBC-SHA`).
pub fn ssl3_old_protossl_all_ciphers_acceptor(certified_key: Arc<CertifiedKey>) -> TlsAcceptor {
    TlsAcceptor::new(ssl3_old_protossl_all_ciphers_config(certified_key))
}

/// Build a [`ServerConfig`] from caller-selected `legacy-tls` protocol versions and cipher suites.
pub fn protossl_config_with_policy(
    certified_key: Arc<CertifiedKey>,
    versions: &[&'static legacy_tls::SupportedProtocolVersion],
    cipher_suites: &[legacy_tls::SupportedCipherSuite],
) -> Result<ServerConfig, CertError> {
    let builder = ServerConfig::builder_with_protocol_versions(versions)?
        .with_cipher_suites(cipher_suites)?;
    Ok(builder
        .with_no_client_auth()
        .with_certified_key(certified_key))
}

/// Build a [`TlsAcceptor`] from caller-selected `legacy-tls` protocol versions and cipher suites.
pub fn protossl_acceptor_with_policy(
    certified_key: Arc<CertifiedKey>,
    versions: &[&'static legacy_tls::SupportedProtocolVersion],
    cipher_suites: &[legacy_tls::SupportedCipherSuite],
) -> Result<TlsAcceptor, CertError> {
    Ok(TlsAcceptor::new(protossl_config_with_policy(
        certified_key,
        versions,
        cipher_suites,
    )?))
}

/// Build a [`ServerConfig`] preset for DirtySDK 14.x ProtoSSL (`TLS 1.0–1.2 RSA-AES-CBC`).
pub fn tls10_12_aes_cbc_config(certified_key: Arc<CertifiedKey>) -> ServerConfig {
    ServerConfig::builder_with_protocol_versions(version::TLS1X_VERSIONS)
        .expect("non-empty static protocol versions")
        .with_cipher_suites(TLS1X_AES_CBC_SUITES)
        .expect("non-empty static cipher suites")
        .with_no_client_auth()
        .with_certified_key(certified_key)
}

/// Build a [`TlsAcceptor`] preset for DirtySDK 14.x ProtoSSL (`TLS 1.0–1.2 RSA-AES-CBC`).
pub fn tls10_12_aes_cbc_acceptor(certified_key: Arc<CertifiedKey>) -> TlsAcceptor {
    TlsAcceptor::new(tls10_12_aes_cbc_config(certified_key))
}

fn audit_leaf_cert(
    key: &CertifiedKey,
    leaf: &X509Certificate<'_>,
    cert_chain_record_bytes: usize,
    expected_hostnames: &[&str],
    known_cas: &[KnownProtoSslCa],
    options: ProtoSslAuditOptions,
) -> ProtoSslCertAudit {
    let rsa_modulus_bits = key.rsa_modulus_bits();
    let serial_bytes_len = leaf.tbs_certificate.raw_serial().len();
    let serial_len_ok = serial_bytes_len <= PROTOSSL_MAX_SERIAL_BYTES;
    let max_rsa_modulus_bits = options.max_rsa_modulus_bits;
    let rsa_modulus_bits_ok = rsa_modulus_bits <= max_rsa_modulus_bits;
    let cert_chain_record_ok = cert_chain_record_bytes <= PROTOSSL_MAX_HANDSHAKE_RECORD_BYTES;

    let subject_cn = key.subject_cn().map(str::to_owned);
    let subject_sans = key.subject_sans().to_vec();

    let issuer = leaf.issuer();
    let issuer_c = extract_attr(issuer, "2.5.4.6");
    let issuer_st = extract_attr(issuer, "2.5.4.8");
    let issuer_l = extract_attr(issuer, "2.5.4.7");
    let issuer_o = extract_attr(issuer, "2.5.4.10");
    let issuer_cn = extract_attr(issuer, "2.5.4.3");

    let matched_ca = known_cas
        .iter()
        .find(|ca| {
            issuer_c.as_deref() == ca.country
                && issuer_st.as_deref() == ca.state
                && issuer_l.as_deref() == ca.locality
                && issuer_o.as_deref() == ca.organization
                && issuer_cn.as_deref() == ca.common_name
        })
        .copied();

    let signature_bytes_len = leaf.signature_value.data.as_ref().len();
    let ca_sig_len_matches = matched_ca.is_some_and(|ca| ca.modulus_bytes == signature_bytes_len);

    let inner_sig_oid = leaf.tbs_certificate.signature.algorithm.to_id_string();
    let outer_sig_oid = leaf.signature_algorithm.algorithm.to_id_string();
    let inner_oid_accepted_by_protossl = matches!(
        inner_sig_oid.as_str(),
        OID_RSA_ENCRYPTION | OID_MD2_WITH_RSA | OID_MD5_WITH_RSA | OID_SHA1_WITH_RSA
    );
    let outer_oid_triggers_zero_digest = !matches!(
        outer_sig_oid.as_str(),
        OID_MD2_WITH_RSA | OID_MD5_WITH_RSA | OID_SHA1_WITH_RSA
    );

    let hostname_checks = expected_hostnames
        .iter()
        .map(|host| {
            let matched = if options.exact_case_sensitive_cn_only {
                subject_cn.as_deref() == Some(*host)
            } else {
                let cn_match = subject_cn
                    .as_deref()
                    .is_some_and(|cn| protossl_wildcard_match(cn, host));
                let san_match = subject_sans
                    .iter()
                    .any(|san| san.eq_ignore_ascii_case(host));
                cn_match || san_match
            };
            HostnameCheck {
                hostname: (*host).to_owned(),
                matched,
            }
        })
        .collect();

    ProtoSslCertAudit {
        leaf_sha256_hex: key.leaf_sha256_hex(),
        rsa_modulus_bits,
        max_rsa_modulus_bits,
        rsa_modulus_bits_ok,
        serial_bytes_len,
        serial_len_ok,
        cert_chain_record_bytes,
        cert_chain_record_ok,
        subject_cn,
        subject_sans,
        issuer_summary: issuer.to_string(),
        inner_sig_oid,
        outer_sig_oid,
        signature_bytes_len,
        matched_ca,
        ca_sig_len_matches,
        inner_oid_accepted_by_protossl,
        outer_oid_triggers_zero_digest,
        hostname_checks,
    }
}

fn extract_attr(name: &X509Name<'_>, oid_str: &str) -> Option<String> {
    name.iter_attributes()
        .find(|attr| attr.attr_type().to_id_string() == oid_str)
        .and_then(|attr| attr.as_str().ok())
        .map(str::to_owned)
}

/// Case-insensitive hostname matcher mirroring legacy ProtoSSL `protossl_match_hostname`:
/// `*` matches **1 or more** non-`.` bytes.
pub(crate) fn protossl_wildcard_match(pattern: &str, host: &str) -> bool {
    let p = pattern.as_bytes();
    let h = host.as_bytes();
    let mut prev = vec![false; h.len() + 1];
    let mut curr = vec![false; h.len() + 1];
    prev[0] = true;

    for &pb in p {
        curr.fill(false);
        if pb == b'*' {
            for (j, &hb) in h.iter().enumerate() {
                if hb != b'.' && (prev[j] || curr[j]) {
                    curr[j + 1] = true;
                }
            }
        } else {
            let p_low = pb.to_ascii_lowercase();
            for (j, &hb) in h.iter().enumerate() {
                if prev[j] && p_low == hb.to_ascii_lowercase() {
                    curr[j + 1] = true;
                }
            }
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    prev[h.len()]
}

#[cfg(test)]
mod tests;
