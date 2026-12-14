use std::sync::{Arc, OnceLock};

use legacy_tls::pki_types::{CertificateDer, ServerName};
use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
use legacy_tls::tokio::TlsConnector;
use legacy_tls::x509_parser::prelude::{FromDer, X509Certificate};
use legacy_tls::x509_parser::public_key::PublicKey;
use legacy_tls::{ClientConfig, ProtocolVersion, cipher_suite, version};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;

struct SyntheticCertSpec<'a> {
    subject_cn: &'a str,
    subject_sans: &'a [&'a str],
    issuer_rdns: &'a [(&'a [u32], &'a str)],
    inner_sig_oid: &'a [u32],
    outer_sig_oid: &'a [u32],
    signature_len: usize,
    serial_bytes: &'a [u8],
}

struct SyntheticIdentity {
    cert_pem: String,
    key_pkcs8_pem: String,
}

fn generate_geotrust_identity(cn: &str, sans: &[&str]) -> SyntheticIdentity {
    generate_synthetic_identity(&SyntheticCertSpec {
        subject_cn: cn,
        subject_sans: sans,
        issuer_rdns: &[
            (&[2, 5, 4, 6], "US"),
            (&[2, 5, 4, 10], "GeoTrust, Inc."),
            (&[2, 5, 4, 3], "GeoTrust SSL CA"),
        ],
        inner_sig_oid: &[1, 2, 840, 113549, 1, 1, 5],
        outer_sig_oid: &[1, 2, 840, 113549, 1, 1, 11],
        signature_len: 256,
        serial_bytes: &[0x01, 0x23, 0x45, 0x67],
    })
}

fn generate_synthetic_identity(spec: &SyntheticCertSpec<'_>) -> SyntheticIdentity {
    let mut params = SelfSignedParams::for_hostnames([spec.subject_cn]);
    params.key_size = RsaKeySize::Bits1024;
    let mut base = params.generate().expect("1024-bit RSA keygen");
    let (_, parsed) = X509Certificate::from_der(base.cert_der.as_ref()).expect("valid base DER");
    let (n_be, e_be) = match parsed.public_key().parsed() {
        Ok(PublicKey::RSA(rsa_pub)) => (rsa_pub.modulus.to_vec(), rsa_pub.exponent.to_vec()),
        _ => panic!("expected RSA public key"),
    };

    let cert_der = build_x509_der(&n_be, &e_be, spec);
    base.cert_der = CertificateDer::from(cert_der);
    let cert_pem = base.cert_pem();
    let key_pkcs8_pem = base.key_pem().expect("PKCS#8 PEM").to_string();
    SyntheticIdentity {
        cert_pem,
        key_pkcs8_pem,
    }
}

fn build_x509_der(n_be: &[u8], e_be: &[u8], spec: &SyntheticCertSpec<'_>) -> Vec<u8> {
    let validity = der_seq(&[
        der_tlv(0x17, b"250101000000Z"),
        der_tlv(0x17, b"350101000000Z"),
    ]);
    let mut tbs_parts = vec![
        der_tlv(0xA0, &der_int(&[0x02])),
        der_int(spec.serial_bytes),
        der_alg_id(spec.inner_sig_oid),
        der_name(spec.issuer_rdns),
        validity,
        der_name(&[(&[2, 5, 4, 3], spec.subject_cn)]),
        der_rsa_spki(n_be, e_be),
    ];
    if !spec.subject_sans.is_empty() {
        let names: Vec<Vec<u8>> = spec
            .subject_sans
            .iter()
            .map(|dns| der_tlv(0x82, dns.as_bytes()))
            .collect();
        let ext = der_seq(&[der_oid(&[2, 5, 29, 17]), der_tlv(0x04, &der_seq(&names))]);
        tbs_parts.push(der_tlv(0xA3, &der_seq(&[ext])));
    }

    let mut sig_bits = vec![0xA5u8; 1 + spec.signature_len];
    sig_bits[0] = 0x00;
    der_seq(&[
        der_seq(&tbs_parts),
        der_alg_id(spec.outer_sig_oid),
        der_tlv(0x03, &sig_bits),
    ])
}

fn der_seq(parts: &[Vec<u8>]) -> Vec<u8> {
    der_tlv(0x30, &parts.concat())
}

fn der_tlv(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + body.len());
    out.push(tag);
    match body.len() {
        n if n < 0x80 => out.push(n as u8),
        n if n <= 0xFF => out.extend_from_slice(&[0x81, n as u8]),
        n => out.extend_from_slice(&[0x82, (n >> 8) as u8, n as u8]),
    }
    out.extend_from_slice(body);
    out
}

fn der_int(bytes_be: &[u8]) -> Vec<u8> {
    let trimmed = bytes_be
        .iter()
        .position(|&b| b != 0)
        .map_or(&[0x00][..], |idx| &bytes_be[idx..]);
    let mut body = Vec::with_capacity(trimmed.len() + 1);
    if trimmed[0] & 0x80 != 0 {
        body.push(0x00);
    }
    body.extend_from_slice(trimmed);
    der_tlv(0x02, &body)
}

fn der_oid(arcs: &[u32]) -> Vec<u8> {
    let mut body = vec![(arcs[0] * 40 + arcs[1]) as u8];
    for &arc in &arcs[2..] {
        let mut parts = vec![(arc & 0x7F) as u8];
        let mut v = arc >> 7;
        while v > 0 {
            parts.push(((v & 0x7F) as u8) | 0x80);
            v >>= 7;
        }
        parts.reverse();
        body.extend_from_slice(&parts);
    }
    der_tlv(0x06, &body)
}

fn der_alg_id(oid: &[u32]) -> Vec<u8> {
    der_seq(&[der_oid(oid), vec![0x05, 0x00]])
}

fn der_name(rdns: &[(&[u32], &str)]) -> Vec<u8> {
    let sets: Vec<Vec<u8>> = rdns
        .iter()
        .map(|(oid, val)| {
            der_tlv(
                0x31,
                &der_seq(&[der_oid(oid), der_tlv(0x0C, val.as_bytes())]),
            )
        })
        .collect();
    der_seq(&sets)
}

fn der_rsa_spki(n_be: &[u8], e_be: &[u8]) -> Vec<u8> {
    let mut bit_body = vec![0x00];
    bit_body.extend_from_slice(&der_seq(&[der_int(n_be), der_int(e_be)]));
    der_seq(&[
        der_alg_id(&[1, 2, 840, 113549, 1, 1, 1]),
        der_tlv(0x03, &bit_body),
    ])
}

fn shared_test_cert() -> Arc<CertifiedKey> {
    static CERT: OnceLock<Arc<CertifiedKey>> = OnceLock::new();
    Arc::clone(CERT.get_or_init(|| {
        let mut params = SelfSignedParams::for_hostnames(["redirector.example.invalid"]);
        params.key_size = RsaKeySize::Bits1024;
        Arc::new(
            params
                .generate()
                .expect("generate self-signed")
                .into_certified_key()
                .expect("into certified key"),
        )
    }))
}

#[test]
fn wildcard_matching_rules() {
    assert!(protossl_wildcard_match(
        "redirector.example.com",
        "redirector.example.com"
    ));
    assert!(protossl_wildcard_match(
        "*.example.com",
        "REDIRECTOR.EXAMPLE.COM"
    ));
    assert!(protossl_wildcard_match(
        "host*.example.com",
        "host01.example.com"
    ));
    assert!(protossl_wildcard_match(
        "a*b.example.com",
        "aXYZb.example.com"
    ));
    assert!(protossl_wildcard_match(
        "*.*.example.com",
        "a.b.example.com"
    ));
    assert!(!protossl_wildcard_match(
        "host*.example.com",
        "host.example.com"
    ));
    assert!(!protossl_wildcard_match(
        "a*b.example.com",
        "ab.example.com"
    ));
    assert!(!protossl_wildcard_match("*.example.com", ".example.com"));
    assert!(!protossl_wildcard_match("*.example.com", "a.b.example.com"));
    assert!(!protossl_wildcard_match("*.example.com", "example.com"));
}

#[test]
fn dirtysdk_8_18_and_builtin_ca_bundles() {
    // Existing Blaze 3.15 5-CA slice must remain unchanged.
    assert_eq!(BUILTIN_PROTOSSL_CAS.len(), 5);
    assert_eq!(
        BUILTIN_PROTOSSL_CAS[0].common_name,
        Some("OTG3 Certificate Authority")
    );
    assert_eq!(BUILTIN_PROTOSSL_CAS[0].modulus_bytes, 128);
    assert_eq!(
        BUILTIN_PROTOSSL_CAS[1].organization,
        Some("RSA Data Security, Inc.")
    );
    assert_eq!(BUILTIN_PROTOSSL_CAS[2].organization, Some("Equifax"));
    assert_eq!(
        BUILTIN_PROTOSSL_CAS[3].common_name,
        Some("VeriSign Class 3 Secure Server CA")
    );
    assert_eq!(BUILTIN_PROTOSSL_CAS[4].common_name, Some("GeoTrust SSL CA"));

    // GOS 2011 CA exact DirtySDK 8.18.7.0 DN attributes & 2048-bit modulus.
    assert_eq!(GOS_2011_CA.country, Some("US"));
    assert_eq!(GOS_2011_CA.state, Some("California"));
    assert_eq!(GOS_2011_CA.locality, Some("Redwood City"));
    assert_eq!(GOS_2011_CA.organization, Some("Electronic Arts, Inc."));
    assert_eq!(
        GOS_2011_CA.common_name,
        Some("GOS 2011 Certificate Authority")
    );
    assert_eq!(GOS_2011_CA.modulus_bytes, 256);
    assert!(GOS_2011_CA.scope.starts_with("built-in"));

    // DirtySDK 8.18 4-CA bundle: OTG3, GOS 2011, VeriSign Class 3, GeoTrust SSL CA.
    assert_eq!(DIRTYSDK_8_18_PROTOSSL_CAS.len(), 4);
    assert_eq!(DIRTYSDK_8_18_PROTOSSL_CAS[0], BUILTIN_PROTOSSL_CAS[0]);
    assert_eq!(DIRTYSDK_8_18_PROTOSSL_CAS[1], GOS_2011_CA);
    assert_eq!(DIRTYSDK_8_18_PROTOSSL_CAS[2], BUILTIN_PROTOSSL_CAS[3]);
    assert_eq!(DIRTYSDK_8_18_PROTOSSL_CAS[3], BUILTIN_PROTOSSL_CAS[4]);

    // DirtySDK 14.2 6-CA bundle: GOS 2011, GOS 2013, VeriSign Class 3, VeriSign G5, GeoTrust, OTG3.
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS.len(), 6);
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS[0], GOS_2011_CA);
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS[1], GOS_2013_CA);
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS[2], BUILTIN_PROTOSSL_CAS[3]);
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS[3], VERISIGN_CLASS_3_G5_CA);
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS[4], BUILTIN_PROTOSSL_CAS[4]);
    assert_eq!(DIRTYSDK_14_2_PROTOSSL_CAS[5], BUILTIN_PROTOSSL_CAS[0]);
    assert_eq!(GOS_2013_CA.modulus_bytes, 256);
    assert_eq!(VERISIGN_CLASS_3_G5_CA.modulus_bytes, 256);
}

#[test]
fn old_protossl_audit_pass_and_failures() {
    // Valid GeoTrust SSL CA identity
    let synth = generate_geotrust_identity("*.example.com", &["redirector.example.com"]);
    let key = CertifiedKey::from_pem_str(&synth.cert_pem, &synth.key_pkcs8_pem)
        .expect("load valid synthetic cert");
    let audit =
        audit_certified_key_with_cas(&key, &["redirector.example.com"], BUILTIN_PROTOSSL_CAS)
            .unwrap();
    assert_eq!(key.rsa_modulus_bytes(), 128);
    assert_eq!(audit.leaf_sha256_hex.len(), 64);
    assert!(audit.old_protossl_ready_for_blaze());
    assert_eq!(audit.matched_ca.map(|c| c.label), Some("GeoTrust SSL CA"));

    // Mismatched key -> InvalidPrivateKey
    let other = generate_geotrust_identity("redirector.example.com", &[]);
    assert!(matches!(
        CertifiedKey::from_pem_str(&synth.cert_pem, &other.key_pkcs8_pem),
        Err(legacy_tls::Error::InvalidPrivateKey(_))
    ));

    // Unknown issuer fails audit
    let bad_issuer = generate_synthetic_identity(&SyntheticCertSpec {
        subject_cn: "redirector.example.com",
        subject_sans: &[],
        issuer_rdns: &[
            (&[2, 5, 4, 6], "US"),
            (&[2, 5, 4, 10], "Local Lab CA"),
            (&[2, 5, 4, 3], "Local Lab Root"),
        ],
        inner_sig_oid: &[1, 2, 840, 113549, 1, 1, 5],
        outer_sig_oid: &[1, 2, 840, 113549, 1, 1, 11],
        signature_len: 256,
        serial_bytes: &[0x01, 0x23, 0x45, 0x67],
    });
    let bad_key =
        CertifiedKey::from_pem_str(&bad_issuer.cert_pem, &bad_issuer.key_pkcs8_pem).unwrap();
    let audit =
        audit_certified_key_with_cas(&bad_key, &["redirector.example.com"], BUILTIN_PROTOSSL_CAS)
            .unwrap();
    assert!(!audit.old_protossl_ready_for_blaze());
    assert!(audit.matched_ca.is_none());

    // Wildcard SAN without matching CN fails Old ProtoSSL audit (literal SAN matching)
    let wildcard_san_only = generate_geotrust_identity("other.example.com", &["*.example.com"]);
    let san_key = CertifiedKey::from_pem_str(
        &wildcard_san_only.cert_pem,
        &wildcard_san_only.key_pkcs8_pem,
    )
    .unwrap();
    let audit =
        audit_certified_key_with_cas(&san_key, &["redirector.example.com"], BUILTIN_PROTOSSL_CAS)
            .unwrap();
    assert!(!audit.all_hostnames_matched());
    assert!(!audit.old_protossl_ready_for_blaze());

    // Partial-label wildcard in CN (`host*.example.com`) passes Old ProtoSSL audit
    let partial_cn = generate_geotrust_identity("host*.example.com", &[]);
    let partial_key =
        CertifiedKey::from_pem_str(&partial_cn.cert_pem, &partial_cn.key_pkcs8_pem).unwrap();
    let audit =
        audit_certified_key_with_cas(&partial_key, &["host01.example.com"], BUILTIN_PROTOSSL_CAS)
            .unwrap();
    assert!(audit.old_protossl_ready_for_blaze());

    // Serial number > 32 bytes fails Old ProtoSSL audit
    let long_serial = [0x11u8; 33];
    let bad_serial = generate_synthetic_identity(&SyntheticCertSpec {
        subject_cn: "redirector.example.com",
        subject_sans: &[],
        issuer_rdns: &[
            (&[2, 5, 4, 6], "US"),
            (&[2, 5, 4, 10], "GeoTrust, Inc."),
            (&[2, 5, 4, 3], "GeoTrust SSL CA"),
        ],
        inner_sig_oid: &[1, 2, 840, 113549, 1, 1, 5],
        outer_sig_oid: &[1, 2, 840, 113549, 1, 1, 11],
        signature_len: 256,
        serial_bytes: &long_serial,
    });
    let serial_key =
        CertifiedKey::from_pem_str(&bad_serial.cert_pem, &bad_serial.key_pkcs8_pem).unwrap();
    let audit = audit_certified_key_with_cas(
        &serial_key,
        &["redirector.example.com"],
        BUILTIN_PROTOSSL_CAS,
    )
    .unwrap();
    assert!(!audit.serial_len_ok);
    assert!(!audit.old_protossl_ready_for_blaze());
}

#[test]
fn gos_2011_and_file_load_audit() {
    let gos_leaf = generate_synthetic_identity(&SyntheticCertSpec {
        subject_cn: "gosredirector.ea.com",
        subject_sans: &["gosredirector.ea.com"],
        issuer_rdns: &[
            (&[2, 5, 4, 6], "US"),
            (&[2, 5, 4, 8], "California"),
            (&[2, 5, 4, 7], "Redwood City"),
            (&[2, 5, 4, 10], "Electronic Arts, Inc."),
            (&[2, 5, 4, 11], "Global Online Studio"),
            (&[2, 5, 4, 3], "GOS 2011 Certificate Authority"),
        ],
        inner_sig_oid: &[1, 2, 840, 113549, 1, 1, 5],
        outer_sig_oid: &[1, 2, 840, 113549, 1, 1, 11],
        signature_len: 256,
        serial_bytes: &[0x11, 0x22, 0x33, 0x44],
    });
    let gos_key = CertifiedKey::from_pem_str(&gos_leaf.cert_pem, &gos_leaf.key_pkcs8_pem)
        .expect("load GOS 2011 leaf");

    // Accepted by DirtySDK 8.18 and 14.2 CA bundles (ignoring OU), rejected by Blaze 3.15 bundle.
    let audit_818 = audit_certified_key_with_cas(
        &gos_key,
        &["gosredirector.ea.com"],
        DIRTYSDK_8_18_PROTOSSL_CAS,
    )
    .unwrap();
    assert!(audit_818.old_protossl_ready_for_blaze());
    assert_eq!(audit_818.matched_ca, Some(GOS_2011_CA));

    let audit_142 = audit_certified_key_with_cas(
        &gos_key,
        &["gosredirector.ea.com"],
        DIRTYSDK_14_2_PROTOSSL_CAS,
    )
    .unwrap();
    assert_eq!(audit_142.matched_ca, Some(GOS_2011_CA));

    let audit_315 =
        audit_certified_key_with_cas(&gos_key, &["gosredirector.ea.com"], BUILTIN_PROTOSSL_CAS)
            .unwrap();
    assert!(!audit_315.old_protossl_ready_for_blaze());
    assert!(audit_315.matched_ca.is_none());

    // Wrong signature length (128B instead of GOS 2011's 256B modulus) fails.
    let bad_sig_len = generate_synthetic_identity(&SyntheticCertSpec {
        subject_cn: "gosredirector.ea.com",
        subject_sans: &[],
        issuer_rdns: &[
            (&[2, 5, 4, 6], "US"),
            (&[2, 5, 4, 8], "California"),
            (&[2, 5, 4, 7], "Redwood City"),
            (&[2, 5, 4, 10], "Electronic Arts, Inc."),
            (&[2, 5, 4, 3], "GOS 2011 Certificate Authority"),
        ],
        inner_sig_oid: &[1, 2, 840, 113549, 1, 1, 5],
        outer_sig_oid: &[1, 2, 840, 113549, 1, 1, 11],
        signature_len: 128,
        serial_bytes: &[0x11, 0x22],
    });
    let bad_sig_key =
        CertifiedKey::from_pem_str(&bad_sig_len.cert_pem, &bad_sig_len.key_pkcs8_pem).unwrap();
    let audit_bad_len = audit_certified_key_with_cas(
        &bad_sig_key,
        &["gosredirector.ea.com"],
        DIRTYSDK_8_18_PROTOSSL_CAS,
    )
    .unwrap();
    assert_eq!(audit_bad_len.matched_ca, Some(GOS_2011_CA));
    assert!(!audit_bad_len.ca_sig_len_matches);
    assert!(!audit_bad_len.old_protossl_ready_for_blaze());

    // File-based loading & error propagation.
    let unique = format!(
        "protossl-gos2011-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let dir = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(&dir).unwrap();
    let cert_path = dir.join("cert.pem");
    let key_path = dir.join("key.pem");
    let missing_cert = dir.join("missing_cert.pem");
    let bad_cert = dir.join("bad_cert.pem");
    let other_key = dir.join("other_key.pem");
    std::fs::write(&cert_path, &gos_leaf.cert_pem).unwrap();
    std::fs::write(&key_path, &gos_leaf.key_pkcs8_pem).unwrap();
    std::fs::write(
        &bad_cert,
        "-----BEGIN CERTIFICATE-----\n!!!not-base64!!!\n-----END CERTIFICATE-----\n",
    )
    .unwrap();
    let other_identity = generate_geotrust_identity("other.example.com", &[]);
    std::fs::write(&other_key, &other_identity.key_pkcs8_pem).unwrap();

    let ok_res = load_and_audit_pem_with_cas(
        &cert_path,
        &key_path,
        &["gosredirector.ea.com"],
        DIRTYSDK_8_18_PROTOSSL_CAS,
    );
    let err_missing = load_and_audit_pem(&missing_cert, &key_path, &["gosredirector.ea.com"]);
    let err_bad_pem = load_and_audit_pem(&bad_cert, &key_path, &["gosredirector.ea.com"]);
    let err_mismatch = load_and_audit_pem(&cert_path, &other_key, &["gosredirector.ea.com"]);

    let _ = std::fs::remove_dir_all(&dir);

    let (_, audit_disk) = ok_res.expect("load_and_audit_pem_with_cas should pass");
    assert_eq!(audit_disk.matched_ca, Some(GOS_2011_CA));
    assert!(audit_disk.old_protossl_ready_for_blaze());

    let missing_err = err_missing.unwrap_err();
    assert!(matches!(
        missing_err,
        CertError::Tls(legacy_tls::Error::InvalidCertificate(_))
    ));
    assert!(missing_err.to_string().contains("missing_cert.pem"));

    let bad_pem_err = err_bad_pem.unwrap_err();
    assert!(matches!(
        bad_pem_err,
        CertError::Tls(legacy_tls::Error::InvalidCertificate(_))
    ));
    assert!(bad_pem_err.to_string().contains("bad_cert.pem"));

    let mismatch_err = err_mismatch.unwrap_err();
    assert!(matches!(
        mismatch_err,
        CertError::Tls(legacy_tls::Error::InvalidPrivateKey(_))
    ));
    let mismatch_msg = mismatch_err.to_string();
    assert!(mismatch_msg.contains("other_key.pem"));
    assert!(mismatch_msg.contains("cert.pem"));
}

#[tokio::test]
async fn protossl_presets_negotiate_ssl3_and_tls1x_with_legacy_tls() {
    let cert = shared_test_cert();

    // 1. ssl3_old_protossl_acceptor: RC4-128-SHA & RC4-128-MD5 succeed, AES-only is rejected.
    for suite in [
        cipher_suite::TLS_RSA_WITH_RC4_128_SHA,
        cipher_suite::TLS_RSA_WITH_RC4_128_MD5,
    ] {
        let acceptor = ssl3_old_protossl_acceptor(Arc::clone(&cert));
        let connector = TlsConnector::new(
            ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
                .unwrap()
                .with_cipher_suites(&[suite])
                .unwrap()
                .with_dangerous_no_certificate_verification(),
        );
        let (s_io, c_io) = tokio::io::duplex(16 * 1024);
        let (srv_res, cli_res) =
            tokio::join!(acceptor.accept(s_io), connector.connect_anonymous(c_io));
        let mut srv = srv_res.expect("SSL 3.0 accept");
        let mut cli = cli_res.expect("SSL 3.0 connect");
        assert_eq!(
            srv.get_ref().1.protocol_version(),
            Some(ProtocolVersion::SSLv3)
        );
        assert_eq!(srv.get_ref().1.negotiated_cipher_suite(), Some(suite));

        cli.write_all(b"ping-ssl3").await.unwrap();
        cli.flush().await.unwrap();
        let mut buf = [0u8; 9];
        srv.read_exact(&mut buf).await.unwrap();
        assert_eq!(&buf, b"ping-ssl3");
    }

    // AES-only SSL 3.0 client is rejected by ssl3_old_protossl_acceptor.
    let aes_ssl3_client = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(version::SSL3_ONLY)
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_256_CBC_SHA])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let (s_io, c_io) = tokio::io::duplex(16 * 1024);
    let (srv_rej, _cli_rej) = tokio::join!(
        ssl3_old_protossl_acceptor(Arc::clone(&cert)).accept(s_io),
        aes_ssl3_client.connect_anonymous(c_io)
    );
    assert!(srv_rej.is_err());

    // 2. tls10_12_aes_cbc_acceptor rejects SSL 3.0 and negotiates TLS 1.2 + TLS 1.0 AES-CBC.
    let tls12_client = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(version::TLS1X_VERSIONS)
            .unwrap()
            .with_cipher_suites(TLS1X_AES_CBC_SUITES)
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let (s_io, c_io) = tokio::io::duplex(16 * 1024);
    let (srv_ssl3_rej, _cli_ssl3_rej) = tokio::join!(
        tls10_12_aes_cbc_acceptor(Arc::clone(&cert)).accept(s_io),
        aes_ssl3_client.connect_anonymous(c_io)
    );
    assert!(srv_ssl3_rej.is_err());

    let (s_io, c_io) = tokio::io::duplex(16 * 1024);
    let (srv_12, cli_12) = tokio::join!(
        tls10_12_aes_cbc_acceptor(Arc::clone(&cert)).accept(s_io),
        tls12_client.connect(
            ServerName::try_from("redirector.example.invalid").unwrap(),
            c_io
        )
    );
    let srv_12 = srv_12.expect("TLS 1.2 accept");
    let _cli_12 = cli_12.expect("TLS 1.2 connect");
    assert_eq!(
        srv_12.get_ref().1.protocol_version(),
        Some(ProtocolVersion::TLSv1_2)
    );
    assert_eq!(
        srv_12.get_ref().1.negotiated_cipher_suite(),
        Some(cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA256)
    );
    assert_eq!(
        srv_12.get_ref().1.server_name(),
        Some("redirector.example.invalid")
    );

    let tls10_client = TlsConnector::new(
        ClientConfig::builder_with_protocol_versions(&[&version::TLS10])
            .unwrap()
            .with_cipher_suites(&[cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA])
            .unwrap()
            .with_dangerous_no_certificate_verification(),
    );
    let (s_io, c_io) = tokio::io::duplex(16 * 1024);
    let (srv_10, cli_10) = tokio::join!(
        tls10_12_aes_cbc_acceptor(Arc::clone(&cert)).accept(s_io),
        tls10_client.connect_anonymous(c_io)
    );
    let srv_10 = srv_10.expect("TLS 1.0 fallback accept");
    let _cli_10 = cli_10.expect("TLS 1.0 fallback connect");
    assert_eq!(
        srv_10.get_ref().1.protocol_version(),
        Some(ProtocolVersion::TLSv1_0)
    );
    assert_eq!(
        srv_10.get_ref().1.negotiated_cipher_suite(),
        Some(cipher_suite::TLS_RSA_WITH_AES_128_CBC_SHA)
    );
}

#[test]
fn dirty_sdk_6_7_audit_enforces_4_cas_1024_bit_rsa_and_exact_case_sensitive_cn() {
    // 1024-bit OTG3 leaf with exact CN passes DirtySDK 6.4/7.0 audit.
    let otg3_exact = generate_synthetic_identity(&SyntheticCertSpec {
        subject_cn: "lobby.example.invalid",
        subject_sans: &["san-only.example.invalid"],
        issuer_rdns: &[
            (&[2, 5, 4, 6], "US"),
            (&[2, 5, 4, 8], "California"),
            (&[2, 5, 4, 7], "Redwood City"),
            (&[2, 5, 4, 10], "Electronic Arts, Inc."),
            (&[2, 5, 4, 3], "OTG3 Certificate Authority"),
        ],
        inner_sig_oid: &[1, 2, 840, 113549, 1, 1, 5],
        outer_sig_oid: &[1, 2, 840, 113549, 1, 1, 11],
        signature_len: 128,
        serial_bytes: &[0x01, 0x02, 0x03],
    });
    let key = CertifiedKey::from_pem_slice(
        otg3_exact.cert_pem.as_bytes(),
        otg3_exact.key_pkcs8_pem.as_bytes(),
    )
    .unwrap();

    let ok_audit = audit_certified_key_with_options(
        &key,
        &["lobby.example.invalid"],
        DIRTYSDK_6_7_PROTOSSL_CAS,
        ProtoSslAuditOptions::dirty_sdk_6_7(),
    )
    .unwrap();
    assert!(ok_audit.old_protossl_ready_for_blaze());
    assert_eq!(ok_audit.max_rsa_modulus_bits, 1024);

    // Case mismatch and SAN-only hostname fail under DirtySDK 6.4/7.0 exact strcmp.
    let case_mismatch = audit_certified_key_with_options(
        &key,
        &["LOBBY.example.invalid"],
        DIRTYSDK_6_7_PROTOSSL_CAS,
        ProtoSslAuditOptions::dirty_sdk_6_7(),
    )
    .unwrap();
    assert!(!case_mismatch.all_hostnames_matched());

    let san_only = audit_certified_key_with_options(
        &key,
        &["san-only.example.invalid"],
        DIRTYSDK_6_7_PROTOSSL_CAS,
        ProtoSslAuditOptions::dirty_sdk_6_7(),
    )
    .unwrap();
    assert!(!san_only.all_hostnames_matched());

    // GeoTrust CA (5th CA in Blaze 3.x) is NOT present in DirtySDK 6.4/7.0 4-CA table.
    let geotrust = generate_geotrust_identity("lobby.example.invalid", &[]);
    let gt_key = CertifiedKey::from_pem_slice(
        geotrust.cert_pem.as_bytes(),
        geotrust.key_pkcs8_pem.as_bytes(),
    )
    .unwrap();
    let gt_audit = audit_certified_key_with_options(
        &gt_key,
        &["lobby.example.invalid"],
        DIRTYSDK_6_7_PROTOSSL_CAS,
        ProtoSslAuditOptions::dirty_sdk_6_7(),
    )
    .unwrap();
    assert!(gt_audit.matched_ca.is_none());
    assert!(!gt_audit.old_protossl_ready_for_blaze());

    // 2048-bit RSA leaf is rejected by DirtySDK 6.4/7.0 1024-bit modulus cap.
    let mut params_2048 = SelfSignedParams::for_hostnames(["lobby.example.invalid"]);
    params_2048.key_size = RsaKeySize::Bits2048;
    let gen_2048 = params_2048.generate().unwrap();
    let key_2048 = CertifiedKey::from_pem_slice(
        gen_2048.cert_pem().as_bytes(),
        gen_2048.key_pem().unwrap().as_bytes(),
    )
    .unwrap();
    let audit_2048 = audit_certified_key_with_options(
        &key_2048,
        &["lobby.example.invalid"],
        DIRTYSDK_6_7_PROTOSSL_CAS,
        ProtoSslAuditOptions::dirty_sdk_6_7(),
    )
    .unwrap();
    assert!(!audit_2048.rsa_modulus_bits_ok);
    assert!(
        audit_2048
            .failure_reasons()
            .iter()
            .any(|r| r.contains("1024 bits"))
    );
}
