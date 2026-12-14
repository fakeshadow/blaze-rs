# blaze-rs

Pure-Rust (`unsafe_code = "forbid"`) implementation of EA Blaze wire protocols, legacy ProtoSSL SSL/TLS transports, and an asynchronous Tokio server runtime.

## Workspace Crates

| Crate | Purpose | Runtime I/O |
| --- | --- | --- |
| `blaze-proto` | Sans-IO Heat2 TDF binary codecs (`heat2` + `tdf_struct!` for Blaze 3.x/14.x, `heat2_v2` fixed-width big-endian TLV for Blaze 2.x sharing `heat2::Tag`), `Fire1` (Blaze 2.x/3.x, including all-zero keepalives, `notification_for_user`, and Blaze 3.19+ 64-bit word-swapped context helpers) & `Fire2` v2 (Blaze 14.x, `Fire2Header` + `Fire2StreamDecoder`) framing, sans-IO HTTP/1.x parser & response formatter (`http`, backed by `httparse`), generic REST/XML2/JSON/base64 codecs (`rest`), HTTP Redirector codecs (`redirector_http`), and versioned SDK modules (`v2_4`, `v2_11`, `v3_9`, `v3_15`, `v3_19`, `v14_2` layered over shared internal Blaze codecs). | None (no `tokio`) |
| `blaze-runtime` | Imperative `BlazeListener`/`BlazeHandshake`/`BlazeSession` server API and handler-driven `BlazeServer<D>`, generic `DialectCodec<D>`, categorized `BlazeError` hierarchy, reconnect-safe `SessionHub<F, S>`, multi-protocol Redirector listener, DirtySDK QoS HTTP/HTTPS/UDP probe responders, DirtySDK `ProtoMangle` plaintext HTTP demangler rendezvous responder (`demangler`, `/getPeerAddress` + `POST /connectionStatus`), and `blaze_runtime::tls` integrating `legacy-tls` (`legacy_tls::tokio::{TlsAcceptor, LazyConfigAcceptor}`) with EA ProtoSSL `ServerConfig` presets and CA audit helpers (including DirtySDK 6.4/7.0 4-CA / 1024-bit RSA / exact-CN presets). | `tokio`, `tokio-util`, `legacy-tls` |
| `blaze-redirector` | Standalone stateless multi-title EA Blaze Redirector microservice (`check-config`, `serve`) driven by static TOML configuration (`[[listeners]]` + `[[routes]]`), supporting Blaze 2.x (`fire1_v2`), Blaze 3.x/13.x (`fire1`), and Blaze 14.x (`http_or_fire2`) listeners concurrently. | `blaze-runtime`, `tokio`, `clap`, `toml` |

## SDK Version Modules (Zero Feature Flags)

Blaze SDK eras differ in framing headers, Heat2 collection defaults, component/command/notification IDs, and struct schemas. `blaze-proto` exposes explicit versioned modules side by side instead of mutually exclusive Cargo features. All eras share the unified Heat2 codec (encoding `TimeValue` as `WireType::Integer (0)`, preserving untagged `HNET` union lists, sorting map keys with `cmp_tdf_string_ci`, and decoding Blaze 14 `TdfMap<K, TdfVector<V>>` `Struct`-typed value quirks).

- **`blaze_proto::v2_4`** (`Blaze24 = Fire1Dialect`):
  - Covers early Blaze 2.x PS3/360 titles (e.g., Blaze 2.4.1.0, DirtySDK 7.0) using `Fire1` 12-byte framing and fixed-width big-endian Heat2 TLV (`blaze_proto::heat2_v2`).
  - Layers Blaze 2.4 wire deltas over `v2_11` / `v3_common`: 1-field `Ps3LoginRequest { TCKT }`, 5-field `SessionInfo` (`BUID`/`KEY`/`MAIL`/`PDTL`/`UID`), 3-field `ConsoleLoginResponse` (`SESS`/`THST`/`TURI`), 4-field `LoginResponse` (`AUTH`/`SESS`/`THST`/`TURI`), 8-field `TelemetryServer` (no `ANON`/`LOC`), 6-field `UserIdentification` (no `AID`/`ONLN`), 8-field `UserSessionExtendedData` (no `CTY`/`UATT`), and additional Blaze 2.4 component IDs (`GAME_MANAGER`, `LEAGUE`, `MAIL`, `ROOMS`, `REGISTRATION`, `TOURNAMENTS`).
  - Paired with `blaze_runtime::BlazeServerConfig::blaze_2_4`, `blaze_runtime::redirector::RedirectorConfig::blaze_2_4`, and `blaze_runtime::tls::{DIRTYSDK_6_7_PROTOSSL_CAS, ProtoSslAuditOptions::dirty_sdk_6_7, load_and_audit_pem_dirty_sdk_6_7}`.
- **`blaze_proto::v2_11`** (`Blaze211 = Fire1Dialect`):
  - Covers Blaze 2.x PS3/360 titles (e.g., Blaze 2.11.5.2) using `Fire1` 12-byte framing (`keepalive_zero`, `notification_for_user`) and fixed-width big-endian Heat2 TLV (`blaze_proto::heat2_v2`, sharing `heat2::Tag`).
  - Reuses shared component/command/notification/error constants, Sony PS3 `SceNpId` (`EXBB`) helpers, and wire-identical TDF structs (`ClientInfo`, `FetchClientConfigRequest`, `QosPingSiteInfo`, `QosConfigInfo`, `NetworkQosData`, `UserSettings*`, `Ps3LoginRequest`, `IpAddress`, `IpPairAddress`, `UpdateHardwareFlagsRequest`, `GetStatGroupRequest`, `LeaderboardGroupRequest`, `EntityStatAggregates`) from `v3_common`, while layering Blaze 2.11 wire deltas (`GameReporting` `0x000C` with attribute-map `SubmitGameReportRequest` and error `0x012F`, 4-field `PreAuthResponse`, 32-bit `BUID`/`ENID`/`EID`/`USID`, 8-field `UserIdentification` with `ONLN`/`PID`, and string-keyed `Stats` keyscopes).
  - Paired with `blaze_runtime::BlazeServerConfig::blaze_2_11` and `blaze_runtime::redirector::{RedirectorConfig::blaze_2_11, RedirectorProtocol::Fire1V2, RedirectorTargetProvider::try_target_with_context}`.
- **`blaze_proto::v3_9`** (`Blaze39 = Fire1Dialect`):
  - Covers early Blaze 3.x PS3/360 titles (3.9.x–3.14.x) by layering Blaze 3.9 wire deltas over shared internal Blaze 3.x codecs (`v3_common`).
  - `Heat2EncodeOptions::blaze_3_9()` (omits empty lists/maps, sorts map keys).
  - 6-field `Stats::LeaderboardStatValuesRow` (`ENAM`, `ENID`, `RANK`, `RSTA`, `STAT`, `UATT` — no `RWFG`/`RWOT`/`RWST`), `"<secs>s"` interval formatting for `Util::PreAuthResponse.CONF["pingPeriod"]` (`TimeValue::parseTimeInterval`), optional empty-`QOSS` preset (`BWPS` empty, no `LTPS`), typed `SessionInfo`/`ConsoleLoginResponse` (explicit `PDTL.STAS`, `PDTL.XTYP`, distinct `BUID`/`PID`/`UID` vs 64-bit `XREF`), `SendMessageResponse` (`MGID: u32`, `MIDS: list<u32>`), `UpdateExtendedDataAttributeRequest` (`ATID`, `OPER`, `VALU`), `FetchExtendedDataRequest` (`BUID`), and distinct `IpPairAddress` (`ex_ip`/`ex_port`/`in_ip`/`in_port`) helpers.
  - Paired with `blaze_runtime::tls::{load_and_audit_pem, ssl3_old_protossl_acceptor}` and `blaze_runtime::redirector::{RedirectorConfig::blaze_3_9, RedirectorContext, RedirectorTargetProvider::on_fire1_request}`.
- **`blaze_proto::v3_15`** (`Blaze315 = Fire1Dialect`):
  - 12-byte base `Fire1` frames with `OPT_JUMBO_FRAME` / `OPT_JUMBO_CONTEXT` options and all 6 `MsgType` values (`0..=5`).
  - `Heat2EncodeOptions::blaze_3_15()` (omits empty lists/maps, sorts map keys, supports unsigned 64-bit varints, `0x02` struct markers, `0x01` struct-list stub flags, and per-field string length enforcement).
  - Full title-neutral catalogs, request parsers, error tables, TDF builders (including 9-field `LeaderboardStatValuesRow`, 6-field `StatGroupResponse`, `KeyScopes`/`KeyScopeItem`, `GetStatsByGroupRequest`, `LeaderboardStatsRequest`, `CenteredLeaderboardStatsRequest`, `SendMessageResponse`, `UpdateExtendedDataAttributeRequest`, `FetchExtendedDataRequest`, `IpPairAddress`, `SessionInfo`, `ConsoleLoginResponse`, and `PreAuthResponse`), and all 55 async server notifications (`ALL_NOTIFICATIONS`) across the standard Blaze 3.15 components.
- **`blaze_proto::v3_19`** (`Blaze319 = Fire1Dialect`):
  - `Fire1` frames with `OPT_JUMBO_CONTEXT_HI` (`0x08`) 64-bit word-swapped context helpers (`encode_into_with_context64` / `decode_from_with_context64`) while preserving 100% compatibility with 8-field `Fire1Frame` and `decode_from`.
  - `Heat2EncodeOptions::blaze_3_19()` (omits empty lists/maps, sorts map keys) and `error::expand_sdk_error(component_id, local_code)` (`0x012D` -> `0x012D_0004`).
  - Full title-neutral catalogs, request parsers, error tables, TDF builders, and all 58 async server notifications (`ALL_NOTIFICATIONS`) across all 12 standard Blaze 3.19 components: `Redirector` (14-field `ServerInstanceRequest` with `CPLT`, 7-field `ServerInstanceInfo` with `CERT`), `Util` (microsecond `PreAuthTimersMs`, 11-field `ClientInfo`, 13-field `PreAuthResponse`, 15-field `TelemetryServer`, `FilterUserText`), `Authentication` (`PLAT` on `PersonaDetails`, 6-field `ConsoleLoginResponse`, `CreateWalUserSessionResponse { SKEY }`, `listEntitlements`), `UserSessions` (7 notifs including `UserAuthenticated`/`UserUnauthenticated`, `ORIG`, `SUBS`, `SetUserInfoAttribute`), `GameManager` (typed `GameState`/`GameNetworkTopology`, 35-field `ReplicatedGameData` with `GURL`, 35 notifs including `NotifyQueueChanged` / `NotifyGameRecreateRequested` / `NotifyAdminListChange`), `Playgroups`, `Stats` (23 cmds), `GpsContentController` (`0x001B`), `AssociationLists`, `Messaging`, `Locker`, and generic `GameReporting`.
  - Paired with `blaze_runtime::tls::ssl3_old_protossl_acceptor` and `blaze_runtime::demangler` (`run_demangler_listener` for `/getPeerAddress` + `Cookie: sessionID=...` with 60s TTL eviction and `CancellationToken` shutdown).
- **`blaze_proto::v14_2`** (`Blaze142 = Fire2Dialect`):
  - 16-byte `Fire2` v2 frames (`0x80000` / 512 KiB default max frame size, `4 MiB` extended limit, `Fire2Header`, `Fire2StreamDecoder`, default timers `ping=15s`, `reconnect_ping=3s`, `idle=20s`) carrying Heat2-encoded `Fire2Metadata` (`CNTX`, `ERRC`, `SKEY`).
  - `Heat2EncodeOptions::blaze_14_2()` (preserves empty lists/maps, sorts map keys), `ClientPlatformType`, full 29 global server errors + client SDK transport error codes (`blaze_err::name`), and unified `command_name` / `notification_name` lookup tables across all 23 standard EA Blaze 14.2 components (`component::ALL_STANDARD`).
  - Complete title-neutral catalogs and TDF codecs for `Redirector` (4 cmds `1/9/10/17`, 14-field `ServerInstanceRequest`, 7-field `ServerInstanceInfo` with `AMAP`/`CERT`/`MSGS`/`NMAP`), `Util` (21 cmds + Nucleus PreAuth keys), `Authentication` (43 legacy cmds) & `Authentication2` (`10=login`, `11=trustedLogin`, `20=getUserAccessToken`, `ConsoleLoginRequest`, `PersonaDetails`, `SessionInfo`), `UserSessions` (all 25 cmds & 7 notifs, 16-field `UserSessionLoginInfo`, owned `UserIdentification` / `IpAddress` / `IpPairAddress`), `Playgroups` (23-field `PlaygroupInfo`, 11 cmds & 11 notifs), `GameManager` (45-field `ReplicatedGameData`, 25-field `ReplicatedGamePlayer`, 9-field `NotifyGameSetup`, 53 cmds including `113=getGameDataByUser` & `152=getGameListSnapshotSync`, 43 notifs), `Stats` (23 cmds, notifs `50/51`), `Messaging` (6 cmds, notif `1`), `AssociationLists` (11 cmds, notifs `1` & v14 `100`), `GpsContentController` (`0x001b`), and `GameReporting` (`0x001c`, 15 cmds, notif `114`).
  - Paired with `blaze_runtime::tls::tls10_12_aes_cbc_acceptor` and `blaze_runtime::demangler::run_demangler_listener`.

## Quick Start

```rust
use std::net::Ipv4Addr;
use blaze_proto::heat2::decode_tdf_root;
use blaze_proto::{v3_15, v14_2};

// Encode a Blaze 3.15 Redirector ServerInstanceInfo payload:
let info_315 = v3_15::redirector::build_server_instance_info(
    "blaze.example.invalid",
    Ipv4Addr::new(192, 0, 2, 10),
    10041,
    true,
);
let wire_315 = v3_15::encode_tdf(&info_315);
assert_eq!(decode_tdf_root(&wire_315).unwrap().len(), 3);

// Encode a Blaze 14.2 Redirector ServerInstanceInfo payload (includes AMAP/CERT/MSGS/NMAP):
let info_142 = v14_2::redirector::build_server_instance_info(
    "blaze14.example.invalid",
    Ipv4Addr::new(192, 0, 2, 20),
    10071,
    false,
);
let wire_142 = v14_2::encode_tdf(&info_142);
assert_eq!(decode_tdf_root(&wire_142).unwrap().len(), 7);
```

## Standalone Redirector (`blaze-redirector`)

Copy [`crates/blaze-redirector/blaze-redirector.example.toml`](crates/blaze-redirector/blaze-redirector.example.toml) to an ignored local `blaze-redirector.toml`, adjust bind addresses, TLS PEM paths, and title routes, then validate and run:

```bash
cargo run -p blaze-redirector -- check-config --config blaze-redirector.toml
cargo run -p blaze-redirector -- serve --config blaze-redirector.toml
```

## Verification

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## Scope & Security Boundaries

- **Pure Rust, no `unsafe`**: enforced across all crates via `[workspace.lints.rust] unsafe_code = "forbid"`.
- **Title-neutral**: provides only generic EA Blaze / DirtySDK / ProtoSSL primitives and never embeds title-specific game IDs, playlist GUIDs, custom components, private DNS hostnames, or platform auth tickets.
- **Legacy crypto scope**: SSL 3.0 RC4 and TLS 1.0/1.1 CBC implementations exist strictly for interoperability with historical console ProtoSSL clients in controlled private-server environments and are not intended for general-purpose internet TLS.

## License

Licensed under the [MIT License](LICENSE).
