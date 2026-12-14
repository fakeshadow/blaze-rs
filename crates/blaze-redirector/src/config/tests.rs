use std::fs;
use std::path::Path;

use legacy_tls::self_signed::{RsaKeySize, SelfSignedParams};
use tempfile::tempdir;

use super::*;

#[test]
fn example_config_parses_and_validates_offline() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("blaze-redirector.example.toml");
    let cfg = ValidatedConfig::load_from_path(&example, false)
        .expect("example config should validate without PEM files on disk");
    assert_eq!(cfg.listeners.len(), 3);
    assert_eq!(cfg.routes.len(), 3);
    assert_eq!(cfg.routes_for_listener("blaze2").len(), 1);
    assert_eq!(cfg.routes_for_listener("blaze3").len(), 1);
    assert_eq!(cfg.routes_for_listener("blaze14").len(), 1);
}

#[test]
fn rejects_unknown_fields_traversal_collisions_and_overlapping_routes() {
    let dir = tempdir().unwrap();

    // 1. Unknown field
    let unknown = dir.path().join("unknown.toml");
    fs::write(
        &unknown,
        r#"
extra_key = true
[[listeners]]
name = "l1"
bind = "127.0.0.1:42100"
protocol = "fire1_v2"
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&unknown, false),
        Err(ConfigError::Parse { .. })
    ));

    // 2. Parent traversal in cert_pem
    let traversal = dir.path().join("traversal.toml");
    fs::write(
        &traversal,
        r#"
[[listeners]]
name = "l1"
bind = "127.0.0.1:42127"
protocol = "fire1"
[listeners.tls]
cert_pem = "../escape.pem"
key_pem = "key.pem"
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&traversal, false),
        Err(ConfigError::InvalidPath { .. })
    ));

    // 3. Colliding listener bind addresses
    let collide = dir.path().join("collide.toml");
    fs::write(
        &collide,
        r#"
[[listeners]]
name = "l1"
bind = "0.0.0.0:42100"
protocol = "fire1_v2"
[[listeners]]
name = "l2"
bind = "127.0.0.1:42100"
protocol = "fire1"
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&collide, false),
        Err(ConfigError::Validation { .. })
    ));

    // 4. Overlapping route selectors on same listener
    let overlap = dir.path().join("overlap.toml");
    fs::write(
        &overlap,
        r#"
[[listeners]]
name = "l1"
bind = "127.0.0.1:42100"
protocol = "fire1_v2"

[[routes]]
name = "r1"
service_names = ["Title-A"]
environments = ["PROD"]
[routes.target]
ip = "192.0.2.10"
port = 10041

[[routes]]
name = "r2"
service_names = ["title-a"]
environments = ["prod"]
[routes.target]
ip = "192.0.2.11"
port = 10042
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&overlap, false),
        Err(ConfigError::Validation { .. })
    ));

    // 5. Wildcard target IP rejected
    let wildcard_target = dir.path().join("wildcard.toml");
    fs::write(
        &wildcard_target,
        r#"
[[listeners]]
name = "l1"
bind = "127.0.0.1:42100"
protocol = "fire1_v2"
[[routes]]
name = "r1"
service_names = ["title-a"]
[routes.target]
ip = "0.0.0.0"
port = 10041
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&wildcard_target, false),
        Err(ConfigError::Validation { .. })
    ));
}

#[test]
fn validates_pem_files_and_strict_protossl_audit() {
    let dir = tempdir().unwrap();
    let mut params = SelfSignedParams::for_hostnames(["gosredirector.ea.com"]);
    params.key_size = RsaKeySize::Bits1024;
    let id = params.generate().unwrap();
    let cert_path = dir.path().join("cert.pem");
    let key_path = dir.path().join("key.pem");
    id.write_pem_files(&cert_path, &key_path).unwrap();

    // Non-strict succeeds with ProtoSSL warnings recorded; strict fails.
    let cfg_path = dir.path().join("redir.toml");
    fs::write(
        &cfg_path,
        r#"
[[listeners]]
name = "blaze3"
bind = "127.0.0.1:0"
protocol = "fire1"
[listeners.tls]
cert_pem = "cert.pem"
key_pem = "key.pem"
audit_profile = "dirty_sdk_8_18"
strict_audit = false
expected_hostnames = ["gosredirector.ea.com"]
"#,
    )
    .unwrap();
    let loaded = ValidatedConfig::load_from_path(&cfg_path, true).unwrap();
    let tls = loaded.listeners[0].tls.as_ref().unwrap();
    assert!(!tls.warnings.is_empty());

    let strict_path = dir.path().join("strict.toml");
    fs::write(
        &strict_path,
        r#"
[[listeners]]
name = "blaze3"
bind = "127.0.0.1:0"
protocol = "fire1"
[listeners.tls]
cert_pem = "cert.pem"
key_pem = "key.pem"
audit_profile = "dirty_sdk_8_18"
strict_audit = true
expected_hostnames = ["gosredirector.ea.com"]
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&strict_path, true),
        Err(ConfigError::StrictProtoSslAudit { .. })
    ));
}

#[test]
fn validates_filter_strict_none_preview_certs_and_emits_topology_warnings() {
    let dir = tempdir().unwrap();
    let mut params = SelfSignedParams::for_hostnames(["gosredirector.ea.com"]);
    params.key_size = RsaKeySize::Bits1024;
    let id = params.generate().unwrap();
    let cert_path = dir.path().join("cert.pem");
    let key_path = dir.path().join("key.pem");
    id.write_pem_files(&cert_path, &key_path).unwrap();

    // 1. Invalid logging.filter syntax rejected
    let bad_filter = dir.path().join("bad_filter.toml");
    fs::write(
        &bad_filter,
        r#"
[logging]
filter = "blaze_redirector[invalid_bracket"
[[listeners]]
name = "l1"
bind = "127.0.0.1:0"
protocol = "fire1_v2"
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&bad_filter, false),
        Err(ConfigError::Validation { ref field, .. }) if field == "logging.filter"
    ));

    // 2. strict_audit = true with audit_profile = "none" rejected
    let bad_strict = dir.path().join("bad_strict.toml");
    fs::write(
        &bad_strict,
        r#"
[[listeners]]
name = "l1"
bind = "127.0.0.1:0"
protocol = "fire1"
[listeners.tls]
cert_pem = "cert.pem"
key_pem = "key.pem"
audit_profile = "none"
strict_audit = true
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&bad_strict, true),
        Err(ConfigError::Validation { ref field, .. }) if field.ends_with(".strict_audit")
    ));

    // 3. payload_preview_bytes > max_frame_bytes rejected
    let bad_preview = dir.path().join("bad_preview.toml");
    fs::write(
        &bad_preview,
        r#"
[limits]
max_frame_bytes = 4096
payload_preview_bytes = 8192
[[listeners]]
name = "l1"
bind = "127.0.0.1:0"
protocol = "fire1_v2"
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&bad_preview, false),
        Err(ConfigError::Validation { ref field, .. }) if field == "limits.payload_preview_bytes"
    ));

    // 4. ca_cert_pems on fire1_v2 route rejected
    let bad_v2_cert = dir.path().join("bad_v2_cert.toml");
    fs::write(
        &bad_v2_cert,
        r#"
[[listeners]]
name = "b2"
bind = "127.0.0.1:0"
protocol = "fire1_v2"
[[routes]]
name = "r1"
service_names = ["title-v2"]
listeners = ["b2"]
[routes.target]
ip = "192.0.2.10"
port = 10041
ca_cert_pems = ["cert.pem"]
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&bad_v2_cert, true),
        Err(ConfigError::Validation { ref field, .. }) if field.ends_with(".ca_cert_pems")
    ));

    // 5. Loaded PEM bundle exceeding listener max_frame_bytes rejected
    let big_bundle = dir.path().join("big_bundle.pem");
    let cert_text = fs::read_to_string(&cert_path).unwrap();
    fs::write(&big_bundle, cert_text.repeat(10)).unwrap();
    let bad_cert_size = dir.path().join("bad_cert_size.toml");
    fs::write(
        &bad_cert_size,
        r#"
[[listeners]]
name = "b14"
bind = "127.0.0.1:0"
protocol = "http_or_fire2"
max_frame_bytes = 4096
[[routes]]
name = "r1"
service_names = ["title-v14"]
listeners = ["b14"]
[routes.target]
ip = "192.0.2.15"
port = 10046
ca_cert_pems = ["big_bundle.pem"]
"#,
    )
    .unwrap();
    assert!(matches!(
        ValidatedConfig::load_from_path(&bad_cert_size, true),
        Err(ConfigError::Validation { ref field, .. }) if field.ends_with(".ca_cert_pems")
    ));

    // 6. Topology warnings recorded for listener with 0 routes and route on disabled listener
    let warn_cfg = dir.path().join("warn.toml");
    fs::write(
        &warn_cfg,
        r#"
[[listeners]]
name = "active-empty"
bind = "127.0.0.1:0"
protocol = "fire1_v2"
[[listeners]]
name = "disabled-l"
enabled = false
bind = "127.0.0.1:0"
protocol = "fire1_v2"
[[routes]]
name = "orphan-route"
service_names = ["title-disabled"]
listeners = ["disabled-l"]
[routes.target]
ip = "192.0.2.10"
port = 10041
"#,
    )
    .unwrap();
    let loaded = ValidatedConfig::load_from_path(&warn_cfg, false).unwrap();
    assert!(
        loaded
            .warnings
            .iter()
            .any(|w| w.contains("active-empty") && w.contains("no active routes"))
    );
    assert!(
        loaded
            .warnings
            .iter()
            .any(|w| w.contains("orphan-route") && w.contains("disabled listeners"))
    );
}
