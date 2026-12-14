//! Blaze 3.15 `Util` (`0x0009`) command IDs, error codes, request parsers, and TDF builders.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const CMD_FETCH_CLIENT_CONFIG: u16 = 1;
pub const CMD_PING: u16 = 2;
pub const CMD_SET_CLIENT_DATA: u16 = 3;
pub const CMD_LOCALIZE_STRINGS: u16 = 4;
pub const CMD_GET_TELEMETRY_SERVER: u16 = 5;
pub const CMD_GET_TICKER_SERVER: u16 = 6;
pub const CMD_PRE_AUTH: u16 = 7;
pub const CMD_POST_AUTH: u16 = 8;
pub const CMD_USER_SETTINGS_LOAD: u16 = 10;
pub const CMD_USER_SETTINGS_SAVE: u16 = 11;
pub const CMD_USER_SETTINGS_LOAD_ALL: u16 = 12;
pub const CMD_DELETE_USER_SETTINGS: u16 = 14;
/// Legacy alias retained for callers expecting the older Blaze 3.x client-metrics command ID.
pub const CMD_SET_CLIENT_METRICS_LEGACY: u16 = 15;
pub const CMD_FILTER_FOR_PROFANITY: u16 = 20;
pub const CMD_FETCH_QOS_CONFIG: u16 = 21;
pub const CMD_SET_CLIENT_METRICS: u16 = 22;
pub const CMD_SET_CONNECTION_STATE: u16 = 23;
pub const CMD_GET_PSS_CONFIG: u16 = 24;
pub const CMD_GET_USER_OPTIONS: u16 = 25;
pub const CMD_SET_USER_OPTIONS: u16 = 26;
pub const CMD_SUSPEND_USER_PING: u16 = 27;

/// All 20 standard Blaze 3.15 `Util` (`0x0009`) RPC command IDs.
pub const ALL_UTIL_COMMANDS: [u16; 20] = [
    CMD_FETCH_CLIENT_CONFIG,
    CMD_PING,
    CMD_SET_CLIENT_DATA,
    CMD_LOCALIZE_STRINGS,
    CMD_GET_TELEMETRY_SERVER,
    CMD_GET_TICKER_SERVER,
    CMD_PRE_AUTH,
    CMD_POST_AUTH,
    CMD_USER_SETTINGS_LOAD,
    CMD_USER_SETTINGS_SAVE,
    CMD_USER_SETTINGS_LOAD_ALL,
    CMD_DELETE_USER_SETTINGS,
    CMD_FILTER_FOR_PROFANITY,
    CMD_FETCH_QOS_CONFIG,
    CMD_SET_CLIENT_METRICS,
    CMD_SET_CONNECTION_STATE,
    CMD_GET_PSS_CONFIG,
    CMD_GET_USER_OPTIONS,
    CMD_SET_USER_OPTIONS,
    CMD_SUSPEND_USER_PING,
];

pub fn util_command_name(id: u16) -> &'static str {
    match id {
        CMD_FETCH_CLIENT_CONFIG => "fetchClientConfig",
        CMD_PING => "ping",
        CMD_SET_CLIENT_DATA => "setClientData",
        CMD_LOCALIZE_STRINGS => "localizeStrings",
        CMD_GET_TELEMETRY_SERVER => "getTelemetryServer",
        CMD_GET_TICKER_SERVER => "getTickerServer",
        CMD_PRE_AUTH => "preAuth",
        CMD_POST_AUTH => "postAuth",
        CMD_USER_SETTINGS_LOAD => "userSettingsLoad",
        CMD_USER_SETTINGS_SAVE => "userSettingsSave",
        CMD_USER_SETTINGS_LOAD_ALL => "userSettingsLoadAll",
        CMD_DELETE_USER_SETTINGS => "deleteUserSettings",
        CMD_FILTER_FOR_PROFANITY => "filterForProfanity",
        CMD_FETCH_QOS_CONFIG => "fetchQosConfig",
        CMD_SET_CLIENT_METRICS => "setClientMetrics",
        CMD_SET_CONNECTION_STATE => "setConnectionState",
        CMD_GET_PSS_CONFIG => "getPssConfig",
        CMD_GET_USER_OPTIONS => "getUserOptions",
        CMD_SET_USER_OPTIONS => "setUserOptions",
        CMD_SUSPEND_USER_PING => "suspendUserPing",
        _ => "unknownUtilCommand",
    }
}

pub const ERR_UTIL_CONFIG_NOT_FOUND: u16 = 0x0064;
pub const ERR_UTIL_PSS_NO_SERVERS_AVAILABLE: u16 = 0x0091;
pub const ERR_UTIL_TELEMETRY_NO_SERVERS_AVAILABLE: u16 = 0x0096;
pub const ERR_UTIL_TELEMETRY_OUT_OF_MEMORY: u16 = 0x0097;
pub const ERR_UTIL_TELEMETRY_KEY_TOO_LONG: u16 = 0x0098;
pub const ERR_UTIL_TELEMETRY_INVALID_MAC_ADDRESS: u16 = 0x0099;
pub const ERR_UTIL_TICKER_NO_SERVERS_AVAILABLE: u16 = 0x009B;
pub const ERR_UTIL_TICKER_KEY_TOO_LONG: u16 = 0x009C;
pub const ERR_UTIL_USS_RECORD_NOT_FOUND: u16 = 0x00C8;
pub const ERR_UTIL_USS_TOO_MANY_KEYS: u16 = 0x00C9;
pub const ERR_UTIL_USS_DB_ERROR: u16 = 0x00CA;
pub const ERR_UTIL_USS_USER_NO_EXTENDED_DATA: u16 = 0x00FA;
pub const ERR_UTIL_SUSPEND_PING_TIME_TOO_LARGE: u16 = 0x012C;
pub const ERR_UTIL_SUSPEND_PING_TIME_TOO_SMALL: u16 = 0x012D;
pub const ERR_UTIL_PING_SUSPENDED: u16 = 0x012E;

/// All 15 Blaze 3.15 `Util` (`0x0009`) component error codes.
pub const ALL_UTIL_ERRORS: [u16; 15] = [
    ERR_UTIL_CONFIG_NOT_FOUND,
    ERR_UTIL_PSS_NO_SERVERS_AVAILABLE,
    ERR_UTIL_TELEMETRY_NO_SERVERS_AVAILABLE,
    ERR_UTIL_TELEMETRY_OUT_OF_MEMORY,
    ERR_UTIL_TELEMETRY_KEY_TOO_LONG,
    ERR_UTIL_TELEMETRY_INVALID_MAC_ADDRESS,
    ERR_UTIL_TICKER_NO_SERVERS_AVAILABLE,
    ERR_UTIL_TICKER_KEY_TOO_LONG,
    ERR_UTIL_USS_RECORD_NOT_FOUND,
    ERR_UTIL_USS_TOO_MANY_KEYS,
    ERR_UTIL_USS_DB_ERROR,
    ERR_UTIL_USS_USER_NO_EXTENDED_DATA,
    ERR_UTIL_SUSPEND_PING_TIME_TOO_LARGE,
    ERR_UTIL_SUSPEND_PING_TIME_TOO_SMALL,
    ERR_UTIL_PING_SUSPENDED,
];

pub fn util_error_name(err: u16) -> &'static str {
    match err {
        ERR_UTIL_CONFIG_NOT_FOUND => "UTIL_CONFIG_NOT_FOUND",
        ERR_UTIL_PSS_NO_SERVERS_AVAILABLE => "UTIL_PSS_NO_SERVERS_AVAILABLE",
        ERR_UTIL_TELEMETRY_NO_SERVERS_AVAILABLE => "UTIL_TELEMETRY_NO_SERVERS_AVAILABLE",
        ERR_UTIL_TELEMETRY_OUT_OF_MEMORY => "UTIL_TELEMETRY_OUT_OF_MEMORY",
        ERR_UTIL_TELEMETRY_KEY_TOO_LONG => "UTIL_TELEMETRY_KEY_TOO_LONG",
        ERR_UTIL_TELEMETRY_INVALID_MAC_ADDRESS => "UTIL_TELEMETRY_INVALID_MAC_ADDRESS",
        ERR_UTIL_TICKER_NO_SERVERS_AVAILABLE => "UTIL_TICKER_NO_SERVERS_AVAILABLE",
        ERR_UTIL_TICKER_KEY_TOO_LONG => "UTIL_TICKER_KEY_TOO_LONG",
        ERR_UTIL_USS_RECORD_NOT_FOUND => "UTIL_USS_RECORD_NOT_FOUND",
        ERR_UTIL_USS_TOO_MANY_KEYS => "UTIL_USS_TOO_MANY_KEYS",
        ERR_UTIL_USS_DB_ERROR => "UTIL_USS_DB_ERROR",
        ERR_UTIL_USS_USER_NO_EXTENDED_DATA => "UTIL_USS_USER_NO_EXTENDED_DATA",
        ERR_UTIL_SUSPEND_PING_TIME_TOO_LARGE => "UTIL_SUSPEND_PING_TIME_TOO_LARGE",
        ERR_UTIL_SUSPEND_PING_TIME_TOO_SMALL => "UTIL_SUSPEND_PING_TIME_TOO_SMALL",
        ERR_UTIL_PING_SUSPENDED => "UTIL_PING_SUSPENDED",
        _ => "UTIL_ERR_UNKNOWN",
    }
}

/// Default `QosConfigInfo.LNP` probe count in Blaze 3.15 (`10`).
pub const DEFAULT_QOS_NUM_PROBES: u16 = 10;
/// Maximum UTF-8 byte length for `UserSettingsSaveRequest.DATA` / `UserSettingsResponse.DATA` (`20000`).
pub const MAX_USER_SETTINGS_DATA_LEN: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QosConfigParams {
    pub advertise_ip: String,
    pub advertise_port: u16,
    pub site_name: String,
    pub num_probes: u32,
    pub service_id: u32,
}

/// `Blaze::QosPingSiteInfo` (`PSA[64]`, `PSP: u16`, `SNA[64]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QosPingSiteInfo {
    pub address: String,
    pub port: u16,
    pub site_name: String,
}

impl QosPingSiteInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("PSA", &self.address, 64)
            .with_u16("PSP", self.port)
            .with_str_capped("SNA", &self.site_name, 64)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            address: fields.get_str("PSA").unwrap_or("").to_owned(),
            port: fields.get_u16("PSP").unwrap_or(0),
            site_name: fields.get_str("SNA").unwrap_or("").to_owned(),
        }
    }
}

/// `Blaze::QosConfigInfo` (`BWPS`, `LNP: u16` def `10`, `LTPS`, `SVID: u32`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QosConfigInfo {
    pub bandwidth_ping_site: QosPingSiteInfo,
    pub num_probes: u16,
    pub latency_ping_sites: BTreeMap<String, QosPingSiteInfo>,
    pub service_id: u32,
}

impl Default for QosConfigInfo {
    fn default() -> Self {
        Self {
            bandwidth_ping_site: QosPingSiteInfo::default(),
            num_probes: DEFAULT_QOS_NUM_PROBES,
            latency_ping_sites: BTreeMap::new(),
            service_id: 0,
        }
    }
}

impl QosConfigInfo {
    /// Empty `QosConfigInfo` preset (`BWPS` empty, no `LTPS`, `LNP = 0`, `SVID = 0`) for titles
    /// that bypass external QoS probing.
    pub fn empty() -> Self {
        Self {
            bandwidth_ping_site: QosPingSiteInfo::default(),
            num_probes: 0,
            latency_ping_sites: BTreeMap::new(),
            service_id: 0,
        }
    }

    /// Build a single-site `QosConfigInfo` from [`QosConfigParams`].
    pub fn from_single_site(params: &QosConfigParams) -> Self {
        let site = QosPingSiteInfo {
            address: params.advertise_ip.clone(),
            port: params.advertise_port,
            site_name: params.site_name.clone(),
        };
        let mut latency_ping_sites = BTreeMap::new();
        if !params.site_name.is_empty() {
            latency_ping_sites.insert(params.site_name.clone(), site.clone());
        }
        Self {
            bandwidth_ping_site: site,
            num_probes: params.num_probes.min(u32::from(u16::MAX)) as u16,
            latency_ping_sites,
            service_id: params.service_id,
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_struct("BWPS", self.bandwidth_ping_site.encode_tdf())
            .with_u16("LNP", self.num_probes)
            .with_u32("SVID", self.service_id);
        if !self.latency_ping_sites.is_empty() {
            s = s.with_str_struct_map(
                "LTPS",
                self.latency_ping_sites
                    .iter()
                    .map(|(k, v)| (k.clone(), v.encode_tdf())),
            );
        }
        s
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let mut ltps = BTreeMap::new();
        if let Some(entries) = fields.get_map("LTPS") {
            for (k, v) in entries {
                if let (Some(key), Some(sub)) = (k.as_str(), v.as_struct()) {
                    ltps.insert(key.to_owned(), QosPingSiteInfo::parse(sub));
                }
            }
        }
        Self {
            bandwidth_ping_site: fields
                .get_struct("BWPS")
                .map(QosPingSiteInfo::parse)
                .unwrap_or_default(),
            num_probes: fields.get_u16("LNP").unwrap_or(DEFAULT_QOS_NUM_PROBES),
            latency_ping_sites: ltps,
            service_id: fields.get_u32("SVID").unwrap_or(0),
        }
    }
}

/// `Blaze::Util::NetworkQosData` (`DBPS: u32`, `NATT: i32`, `UBPS: u32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetworkQosData {
    pub downstream_bps: u32,
    pub nat_type: i32,
    pub upstream_bps: u32,
}

impl NetworkQosData {
    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("DBPS", self.downstream_bps)
            .with_i32("NATT", self.nat_type)
            .with_u32("UBPS", self.upstream_bps)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            downstream_bps: fields.get_u32("DBPS").unwrap_or(0),
            nat_type: fields.get_i32("NATT").unwrap_or(0),
            upstream_bps: fields.get_u32("UBPS").unwrap_or(0),
        }
    }
}

/// `Blaze::ClientInfo` (10 fields: `BSDK`, `BTIM`, `CLNT`, `CSKU`, `CVER`, `DSDK`, `ENV`, `LOC`, `MAC`, `PLAT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientInfo {
    pub blaze_sdk_version: String,
    pub blaze_sdk_build_date: String,
    pub client_name: String,
    pub client_sku_id: String,
    pub client_version: String,
    pub dirty_sdk_version: String,
    pub environment: String,
    pub client_locale: u32,
    pub mac_address: String,
    pub platform: String,
}

impl ClientInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_sdk_version: fields.get_str("BSDK").unwrap_or("").to_owned(),
            blaze_sdk_build_date: fields.get_str("BTIM").unwrap_or("").to_owned(),
            client_name: fields.get_str("CLNT").unwrap_or("").to_owned(),
            client_sku_id: fields.get_str("CSKU").unwrap_or("").to_owned(),
            client_version: fields.get_str("CVER").unwrap_or("").to_owned(),
            dirty_sdk_version: fields.get_str("DSDK").unwrap_or("").to_owned(),
            environment: fields.get_str("ENV").unwrap_or("").to_owned(),
            client_locale: fields.get_u32("LOC").unwrap_or(0),
            mac_address: fields.get_str("MAC").unwrap_or("").to_owned(),
            platform: fields.get_str("PLAT").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("BSDK", &self.blaze_sdk_version, 64)
            .with_str_capped("BTIM", &self.blaze_sdk_build_date, 64)
            .with_str_capped("CLNT", &self.client_name, 64)
            .with_str_capped("CSKU", &self.client_sku_id, 64)
            .with_str_capped("CVER", &self.client_version, 64)
            .with_str_capped("DSDK", &self.dirty_sdk_version, 64)
            .with_str_capped("ENV", &self.environment, 16)
            .with_u32("LOC", self.client_locale)
            .with_str_capped("MAC", &self.mac_address, 32)
            .with_str_capped("PLAT", &self.platform, 16)
    }
}

/// `Blaze::Util::ClientData` (`IITO: bool`, `LANG: u32`, `SVCN[64]`, `TYPE: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientData {
    pub ignore_inactivity_timeout: bool,
    pub lang: u32,
    pub service_name: String,
    pub client_type: i32,
}

impl ClientData {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            ignore_inactivity_timeout: fields.get_bool("IITO").unwrap_or(false),
            lang: fields.get_u32("LANG").unwrap_or(0),
            service_name: fields.get_str("SVCN").unwrap_or("").to_owned(),
            client_type: fields.get_i32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_bool("IITO", self.ignore_inactivity_timeout)
            .with_u32("LANG", self.lang)
            .with_str_capped("SVCN", &self.service_name, 64)
            .with_i32("TYPE", self.client_type)
    }
}

/// `Blaze::Util::FetchClientConfigRequest` (`CFID[64]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchClientConfigRequest {
    pub config_section: String,
}

impl FetchClientConfigRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            config_section: fields.get_str("CFID").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_capped("CFID", &self.config_section, 64)
    }
}

/// `Blaze::Util::PreAuthRequest` (`CDAT`, `CINF`, `FCCR`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreAuthRequest {
    pub client_data: ClientData,
    pub client_info: ClientInfo,
    pub fetch_client_config: FetchClientConfigRequest,
}

impl PreAuthRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            client_data: fields
                .get_struct("CDAT")
                .map(ClientData::parse)
                .unwrap_or_default(),
            client_info: fields
                .get_struct("CINF")
                .map(ClientInfo::parse)
                .unwrap_or_default(),
            fetch_client_config: fields
                .get_struct("FCCR")
                .map(FetchClientConfigRequest::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("CDAT", self.client_data.encode_tdf())
            .with_struct("CINF", self.client_info.encode_tdf())
            .with_struct("FCCR", self.fetch_client_config.encode_tdf())
    }
}

/// `Blaze::ClientMetrics` (`UBFL: u32`, `UDEV[127]`, `UFLG: u16`, `ULRC: i32`, `UNAT: u16`, `USTA: i32`, `UWAN: u32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientMetrics {
    pub upnp_flags_bitfield: u32,
    pub upnp_device_info: String,
    pub upnp_flags: u16,
    pub upnp_last_result_code: i32,
    pub upnp_nat_type: u16,
    pub upnp_status: i32,
    pub upnp_wan_ip: u32,
}

impl ClientMetrics {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            upnp_flags_bitfield: fields.get_u32("UBFL").unwrap_or(0),
            upnp_device_info: fields.get_str("UDEV").unwrap_or("").to_owned(),
            upnp_flags: fields.get_u16("UFLG").unwrap_or(0),
            upnp_last_result_code: fields.get_i32("ULRC").unwrap_or(0),
            upnp_nat_type: fields.get_u16("UNAT").unwrap_or(0),
            upnp_status: fields.get_i32("USTA").unwrap_or(0),
            upnp_wan_ip: fields.get_u32("UWAN").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("UBFL", self.upnp_flags_bitfield)
            .with_str_capped("UDEV", &self.upnp_device_info, 127)
            .with_u16("UFLG", self.upnp_flags)
            .with_i32("ULRC", self.upnp_last_result_code)
            .with_u16("UNAT", self.upnp_nat_type)
            .with_i32("USTA", self.upnp_status)
            .with_u32("UWAN", self.upnp_wan_ip)
    }
}

/// Minimum client keepalive ping period accepted by Blaze 3.15 (`preAuth_cb`).
pub const MIN_PING_PERIOD_MS: u32 = 1_000;
/// Default client keepalive ping period used by Blaze 3.15 when `CONF["pingPeriod"]` is omitted
/// or `< 1000` ms (`preAuth_cb`).
pub const DEFAULT_PING_PERIOD_MS: u32 = 15_000;

#[derive(Debug, Clone)]
pub struct PreAuthParams {
    pub component_ids: Vec<u16>,
    pub ping_period_ms: u32,
    pub asrc: String,
    pub instance_name: String,
    pub nasp: String,
    pub platform: String,
    pub server_version: String,
    pub anonymous: bool,
    /// Non-zero sets `PreAuthResponse.MINR` (`bool`, Blaze 3.15 underage-supported flag).
    pub minor_version: u32,
    pub qos: Option<QosConfigParams>,
}

/// Optional extra string fields on the full 14-member `Blaze::Util::PreAuthResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreAuthExtras {
    /// `CNGN[64]` — Nucleus registration/config name.
    pub config_name: String,
    /// `PILD[64]` — Persona/platform identifier.
    pub pild: String,
    /// `PTAG[64]` — Platform tag.
    pub platform_tag: String,
    /// `RSRC[64]` — Registration source.
    pub registration_source: String,
}

/// Wire formatting for `PreAuthResponse.CONF.CONF["pingPeriod"]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PingPeriodFormat {
    /// Raw decimal milliseconds (e.g. `"15000"`), used by Blaze 3.15.
    #[default]
    Milliseconds,
    /// Seconds with trailing `'s'` suffix (e.g. `"15s"`), required by Blaze 3.9.x
    /// `TimeValue::parseTimeInterval`.
    SecondsSuffix,
}

impl PingPeriodFormat {
    pub fn format_ms(self, ping_period_ms: u32) -> String {
        match self {
            Self::Milliseconds => ping_period_ms.to_string(),
            Self::SecondsSuffix => {
                let secs = if ping_period_ms == 0 {
                    0
                } else {
                    (ping_period_ms / 1_000).max(1)
                };
                format!("{secs}s")
            }
        }
    }
}

/// Full configurable `Blaze::Util::PreAuthResponse` (`0x0009:7`) supporting `"<secs>s"` vs
/// millisecond `CONF["pingPeriod"]` formatting, extra `CONF` entries, optional extras
/// (`CNGN`, `PILD`, `PTAG`, `RSRC`), and explicit `QOSS` (including [`QosConfigInfo::empty()`]
/// for titles that bypass external QoS probing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreAuthResponse {
    pub anonymous: bool,
    pub asrc: String,
    pub component_ids: Vec<u16>,
    pub ping_period_ms: u32,
    pub ping_period_format: PingPeriodFormat,
    pub extra_config: BTreeMap<String, String>,
    pub config_name: Option<String>,
    pub instance_name: String,
    pub underage_supported: bool,
    pub nasp: String,
    pub pild: Option<String>,
    pub platform: String,
    pub platform_tag: Option<String>,
    pub qos: Option<QosConfigInfo>,
    pub registration_source: Option<String>,
    pub server_version: String,
}

impl Default for PreAuthResponse {
    fn default() -> Self {
        Self {
            anonymous: false,
            asrc: String::new(),
            component_ids: Vec::new(),
            ping_period_ms: DEFAULT_PING_PERIOD_MS,
            ping_period_format: PingPeriodFormat::Milliseconds,
            extra_config: BTreeMap::new(),
            config_name: None,
            instance_name: String::new(),
            underage_supported: false,
            nasp: String::new(),
            pild: None,
            platform: String::new(),
            platform_tag: None,
            qos: None,
            registration_source: None,
            server_version: String::new(),
        }
    }
}

impl PreAuthResponse {
    /// Default [`PreAuthResponse`] configured for Blaze 3.9.x (`CONF["pingPeriod"]` formatted as
    /// `"<secs>s"` for `TimeValue::parseTimeInterval`).
    pub fn blaze_3_9_default() -> Self {
        Self {
            ping_period_format: PingPeriodFormat::SecondsSuffix,
            ..Self::default()
        }
    }

    /// Construct from [`PreAuthParams`] using the chosen [`PingPeriodFormat`].
    pub fn from_params(params: &PreAuthParams, ping_period_format: PingPeriodFormat) -> Self {
        Self {
            anonymous: params.anonymous,
            asrc: params.asrc.clone(),
            component_ids: params.component_ids.clone(),
            ping_period_ms: params.ping_period_ms,
            ping_period_format,
            extra_config: BTreeMap::new(),
            config_name: None,
            instance_name: params.instance_name.clone(),
            underage_supported: params.minor_version != 0,
            nasp: params.nasp.clone(),
            pild: None,
            platform: params.platform.clone(),
            platform_tag: None,
            qos: params.qos.as_ref().map(QosConfigInfo::from_single_site),
            registration_source: None,
            server_version: params.server_version.clone(),
        }
    }

    /// Set the `"pingPeriod"` wire formatting mode.
    pub fn with_ping_period_format(mut self, format: PingPeriodFormat) -> Self {
        self.ping_period_format = format;
        self
    }

    /// Populate `QOSS` with [`QosConfigInfo::empty()`] (`BWPS` empty, no `LTPS`) for titles that
    /// bypass external QoS probing.
    pub fn with_empty_qos(mut self) -> Self {
        self.qos = Some(QosConfigInfo::empty());
        self
    }

    /// Attach the 4 optional string fields (`CNGN`, `PILD`, `PTAG`, `RSRC`).
    pub fn with_extras(mut self, extras: &PreAuthExtras) -> Self {
        self.config_name = Some(extras.config_name.clone());
        self.pild = Some(extras.pild.clone());
        self.platform_tag = Some(extras.platform_tag.clone());
        self.registration_source = Some(extras.registration_source.clone());
        self
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut conf_map = self.extra_config.clone();
        conf_map.insert(
            "pingPeriod".to_owned(),
            self.ping_period_format.format_ms(self.ping_period_ms),
        );
        let conf_struct = TdfStruct::new().with_str_btree("CONF", &conf_map);

        let mut resp = TdfStruct::new()
            .with_bool("ANON", self.anonymous)
            .with_str_capped("ASRC", &self.asrc, 64)
            .with_u16_list("CIDS", self.component_ids.iter().copied())
            .with_struct("CONF", conf_struct)
            .with_str_capped("INST", &self.instance_name, 256)
            .with_bool("MINR", self.underage_supported)
            .with_str_capped("NASP", &self.nasp, 32)
            .with_str_capped("PLAT", &self.platform, 256)
            .with_str_capped("SVER", &self.server_version, 256);

        if let Some(ref v) = self.config_name {
            resp = resp.with_str_capped("CNGN", v, 64);
        }
        if let Some(ref v) = self.pild {
            resp = resp.with_str_capped("PILD", v, 64);
        }
        if let Some(ref v) = self.platform_tag {
            resp = resp.with_str_capped("PTAG", v, 64);
        }
        if let Some(ref v) = self.registration_source {
            resp = resp.with_str_capped("RSRC", v, 64);
        }
        if let Some(ref qos) = self.qos {
            resp = resp.with_struct("QOSS", qos.encode_tdf());
        }
        resp
    }
}

/// Build `Blaze::Util::PreAuthResponse` (`0x0009:7`) using explicit [`PingPeriodFormat`] and
/// optional empty-`QOSS` fallback when `params.qos` is `None`.
pub fn build_pre_auth_response_with_options(
    params: &PreAuthParams,
    ping_period_format: PingPeriodFormat,
    empty_qos_when_none: bool,
) -> TdfStruct {
    let mut resp = PreAuthResponse::from_params(params, ping_period_format);
    if empty_qos_when_none && resp.qos.is_none() {
        resp = resp.with_empty_qos();
    }
    resp.encode_tdf()
}

/// Build `Blaze::Util::PreAuthResponse` (`0x0009:7`).
pub fn build_pre_auth_response(params: &PreAuthParams) -> TdfStruct {
    build_pre_auth_response_with_options(params, PingPeriodFormat::Milliseconds, false)
}

/// Build full 14-member `Blaze::Util::PreAuthResponse` (`0x0009:7`), including `CNGN`, `PILD`, `PTAG`, `RSRC`.
pub fn build_pre_auth_response_with_extras(
    params: &PreAuthParams,
    extras: &PreAuthExtras,
) -> TdfStruct {
    PreAuthResponse::from_params(params, PingPeriodFormat::Milliseconds)
        .with_extras(extras)
        .encode_tdf()
}

/// Build `Blaze::Util::PingResponse` (`0x0009:2`).
pub fn build_ping_response(unix_epoch_secs: u64) -> TdfStruct {
    TdfStruct::new().with_u64("STIM", unix_epoch_secs)
}

/// `Blaze::Util::GetTelemetryServerRequest` (`CMAC[32]`, `SNAM[64]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetTelemetryServerRequest {
    pub client_mac: String,
    pub service_name: String,
}

impl GetTelemetryServerRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            client_mac: fields.get_str("CMAC").unwrap_or("").to_owned(),
            service_name: fields.get_str("SNAM").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CMAC", &self.client_mac, 32)
            .with_str_capped("SNAM", &self.service_name, 64)
    }
}

#[derive(Debug, Clone)]
pub struct TelemetryServerParams {
    pub address: String,
    pub anonymous: bool,
    pub disable: String,
    pub filter: String,
    pub locale: u32,
    pub no_toggle_ok: String,
    pub port: u16,
    pub send_delay_ms: u32,
    pub session_id: String,
    pub key: String,
    pub send_percentage: u32,
    pub use_server_time: String,
}

impl TelemetryServerParams {
    pub fn disabled(session_key: impl Into<String>) -> Self {
        Self {
            address: String::new(),
            anonymous: true,
            disable: String::new(),
            filter: String::new(),
            locale: 0,
            no_toggle_ok: String::new(),
            port: 0,
            send_delay_ms: 15_000,
            session_id: session_key.into(),
            key: String::new(),
            send_percentage: 0,
            use_server_time: String::new(),
        }
    }
}

/// Build `Blaze::Util::GetTelemetryServerResponse` (`0x0009:5`).
pub fn build_telemetry_server(params: &TelemetryServerParams) -> TdfStruct {
    TdfStruct::new()
        .with_str_capped("ADRS", &params.address, 64)
        .with_bool("ANON", params.anonymous)
        .with_str_capped("DISA", &params.disable, 1024)
        .with_str_capped("FILT", &params.filter, 1024)
        .with_u32("LOC", params.locale)
        .with_str_capped("NOOK", &params.no_toggle_ok, 1024)
        .with_u32("PORT", u32::from(params.port))
        .with_u32("SDLY", params.send_delay_ms)
        .with_str_capped("SESS", &params.session_id, 32)
        .with_str_capped("SKEY", &params.key, 512)
        .with_u32("SPCT", params.send_percentage)
        .with_str_capped("STIM", &params.use_server_time, 8)
}

/// `Blaze::Util::GetTickerServerResponse` (`ADRS[64]`, `PORT: u32`, `SKEY[512]`).
pub fn build_ticker_server(address: &str, port: u32, key: &str) -> TdfStruct {
    TdfStruct::new()
        .with_str_capped("ADRS", address, 64)
        .with_u32("PORT", port)
        .with_str_capped("SKEY", key, 512)
}

/// Full 7-field `Blaze::Util::PssConfig` (`ADRS[64]`, `CSIG: blob`, `OIDS: list<u32>`, `PJID[64]`, `PORT: u32`, `RPRT: u32`, `TIID: u32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PssConfig {
    pub address: String,
    pub client_signature: Vec<u8>,
    pub offer_ids: Vec<u32>,
    pub project_id: String,
    pub port: u32,
    pub report_types: u32,
    pub title_id: u32,
}

impl PssConfig {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("ADRS", &self.address, 64)
            .with_blob("CSIG", self.client_signature.clone())
            .with_u32_list("OIDS", self.offer_ids.iter().copied())
            .with_str_capped("PJID", &self.project_id, 64)
            .with_u32("PORT", self.port)
            .with_u32("RPRT", self.report_types)
            .with_u32("TIID", self.title_id)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            address: fields.get_str("ADRS").unwrap_or("").to_owned(),
            client_signature: fields.get_blob("CSIG").unwrap_or(&[]).to_vec(),
            offer_ids: fields
                .get_i64_list("OIDS")
                .into_iter()
                .map(|v| v as u32)
                .collect(),
            project_id: fields.get_str("PJID").unwrap_or("").to_owned(),
            port: fields.get_u32("PORT").unwrap_or(0),
            report_types: fields.get_u32("RPRT").unwrap_or(0),
            title_id: fields.get_u32("TIID").unwrap_or(0),
        }
    }
}

/// `Blaze::Util::UserOptions` (`TMOP: i32`, `UID: i64`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UserOptions {
    pub telemetry_opt: i32,
    pub user_id: i64,
}

impl UserOptions {
    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_i32("TMOP", self.telemetry_opt)
            .with_i64("UID", self.user_id)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            telemetry_opt: fields.get_i32("TMOP").unwrap_or(0),
            user_id: fields.get_i64("UID").unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PostAuthParams {
    pub project_id: String,
    pub pss_address: String,
    pub pss_port: u16,
    pub telemetry: TelemetryServerParams,
    pub ticker_address: String,
    pub ticker_port: u16,
    pub ticker_key: String,
    pub user_id: i64,
    pub telemetry_opt: i64,
}

/// Build `Blaze::Util::PostAuthResponse` (`0x0009:8`).
pub fn build_post_auth_response(params: &PostAuthParams) -> TdfStruct {
    let pss = TdfStruct::new()
        .with_str_capped("ADRS", &params.pss_address, 64)
        .with_str_capped("PJID", &params.project_id, 64)
        .with_u32("PORT", u32::from(params.pss_port))
        .with_u32("RPRT", 0)
        .with_u32("TIID", 0);
    let tick = build_ticker_server(
        &params.ticker_address,
        u32::from(params.ticker_port),
        &params.ticker_key,
    );
    let urop = TdfStruct::new()
        .with_i32("TMOP", params.telemetry_opt as i32)
        .with_i64("UID", params.user_id);

    TdfStruct::new()
        .with_struct("PSS", pss)
        .with_struct("TELE", build_telemetry_server(&params.telemetry))
        .with_struct("TICK", tick)
        .with_struct("UROP", urop)
}

/// Build `Blaze::Util::FetchConfigResponse` (`0x0009:1`).
pub fn build_fetch_client_config_response(entries: &[(String, String)]) -> TdfStruct {
    TdfStruct::new().with_str_map("CONF", entries.iter().cloned())
}

/// `Blaze::Util::UserSettingsLoadRequest` (`KEY[32]`, `UID: i64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSettingsLoadRequest {
    pub key: String,
    pub user_id: i64,
}

impl UserSettingsLoadRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            key: fields.get_str("KEY").unwrap_or("").to_owned(),
            user_id: fields.get_i64("UID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("KEY", &self.key, 32)
            .with_i64("UID", self.user_id)
    }
}

/// `Blaze::Util::UserSettingsSaveRequest` (`DATA[20000]`, `KEY[32]`, `UID: i64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSettingsSaveRequest {
    pub data: String,
    pub key: String,
    pub user_id: i64,
}

impl UserSettingsSaveRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            data: fields.get_str("DATA").unwrap_or("").to_owned(),
            key: fields.get_str("KEY").unwrap_or("").to_owned(),
            user_id: fields.get_i64("UID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("DATA", &self.data, MAX_USER_SETTINGS_DATA_LEN)
            .with_str_capped("KEY", &self.key, 32)
            .with_i64("UID", self.user_id)
    }
}

/// `Blaze::Util::UserSettingsResponse` (`DATA[20000]`, `KEY[32]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSettingsResponse {
    pub data: String,
    pub key: String,
}

impl UserSettingsResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            data: fields.get_str("DATA").unwrap_or("").to_owned(),
            key: fields.get_str("KEY").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("DATA", &self.data, MAX_USER_SETTINGS_DATA_LEN)
            .with_str_capped("KEY", &self.key, 32)
    }
}

/// Build `Blaze::Util::UserSettingsLoadAllResponse` (`SMAP: map<String, String>`).
pub fn build_user_settings_load_all_response(entries: &BTreeMap<String, String>) -> TdfStruct {
    TdfStruct::new().with_str_btree("SMAP", entries)
}

/// Build `Blaze::Util::UserSettingsResponse` (`0x0009:10`).
pub fn build_user_settings_response(key: &str, data: &str) -> TdfStruct {
    TdfStruct::new()
        .with_str_capped("DATA", data, MAX_USER_SETTINGS_DATA_LEN)
        .with_str_capped("KEY", key, 32)
}

/// Helper to build a `Blaze::Util::PreAuthResponse` `CIDS` list value directly.
pub fn encode_component_id_list(ids: &[u16]) -> TdfValue {
    TdfValue::list(
        WireType::Integer,
        ids.iter().map(|&id| TdfValue::Int(i64::from(id))).collect(),
    )
}
