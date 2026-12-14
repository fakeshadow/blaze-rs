//! Blaze 3.19 `Util` (`0x0009`) command IDs, error codes, request parsers, and TDF builders.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub use crate::v3_common::util::{
    ALL_UTIL_COMMANDS, ALL_UTIL_ERRORS, CMD_DELETE_USER_SETTINGS, CMD_FETCH_CLIENT_CONFIG,
    CMD_FETCH_QOS_CONFIG, CMD_FILTER_FOR_PROFANITY, CMD_GET_PSS_CONFIG, CMD_GET_TELEMETRY_SERVER,
    CMD_GET_TICKER_SERVER, CMD_GET_USER_OPTIONS, CMD_LOCALIZE_STRINGS, CMD_PING, CMD_POST_AUTH,
    CMD_PRE_AUTH, CMD_SET_CLIENT_DATA, CMD_SET_CLIENT_METRICS, CMD_SET_CONNECTION_STATE,
    CMD_SET_USER_OPTIONS, CMD_SUSPEND_USER_PING, CMD_USER_SETTINGS_LOAD,
    CMD_USER_SETTINGS_LOAD_ALL, CMD_USER_SETTINGS_SAVE, ClientData, ClientMetrics,
    DEFAULT_PING_PERIOD_MS, DEFAULT_QOS_NUM_PROBES, ERR_UTIL_CONFIG_NOT_FOUND,
    ERR_UTIL_PING_SUSPENDED, ERR_UTIL_PSS_NO_SERVERS_AVAILABLE,
    ERR_UTIL_SUSPEND_PING_TIME_TOO_LARGE, ERR_UTIL_SUSPEND_PING_TIME_TOO_SMALL,
    ERR_UTIL_TELEMETRY_INVALID_MAC_ADDRESS, ERR_UTIL_TELEMETRY_KEY_TOO_LONG,
    ERR_UTIL_TELEMETRY_NO_SERVERS_AVAILABLE, ERR_UTIL_TELEMETRY_OUT_OF_MEMORY,
    ERR_UTIL_TICKER_KEY_TOO_LONG, ERR_UTIL_TICKER_NO_SERVERS_AVAILABLE, ERR_UTIL_USS_DB_ERROR,
    ERR_UTIL_USS_RECORD_NOT_FOUND, ERR_UTIL_USS_TOO_MANY_KEYS, ERR_UTIL_USS_USER_NO_EXTENDED_DATA,
    FetchClientConfigRequest, GetTelemetryServerRequest, MAX_USER_SETTINGS_DATA_LEN,
    MIN_PING_PERIOD_MS, NetworkQosData, PssConfig, QosConfigInfo, QosConfigParams, QosPingSiteInfo,
    UserOptions, UserSettingsLoadRequest, UserSettingsResponse, UserSettingsSaveRequest,
    build_fetch_client_config_response, build_ticker_server, build_user_settings_load_all_response,
    build_user_settings_response, encode_component_id_list, util_command_name, util_error_name,
};

use super::ClientPlatformType;

/// Default client RPC request timeout (`20_000 ms`, wire `"20000000"` microseconds).
pub const DEFAULT_REQUEST_TIMEOUT_MS: u32 = 20_000;
/// Default client idle connection timeout (`90_000 ms`, wire `"90000000"` microseconds).
pub const DEFAULT_CONN_IDLE_TIMEOUT_MS: u32 = 90_000;

/// Alias for [`ClientMetrics`] used by `Util::setClientMetrics` (`0x0009:22`).
pub type SetClientMetrics = ClientMetrics;

/// Blaze 3.19 `PreAuthResponse.CONF.CONF` timer configuration specified in milliseconds and
/// serialized on the wire in **microseconds** (`ms * 1_000`).
///
/// Unlike Blaze 3.15 (which sends milliseconds directly), Blaze 3.19 clients divide the string
/// values of `"pingPeriod"`, `"defaultRequestTimeout"`, and `"connIdleTimeout"` by `1_000` to
/// obtain milliseconds — falling back to `15_000 ms` if the resulting `pingPeriod` is `< 1_000 ms`.
/// With default values, this encodes `"pingPeriod" = "15000000"`,
/// `"defaultRequestTimeout" = "20000000"`, and `"connIdleTimeout" = "90000000"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreAuthTimersMs {
    pub ping_period_ms: u32,
    pub default_request_timeout_ms: u32,
    pub conn_idle_timeout_ms: u32,
}

impl Default for PreAuthTimersMs {
    fn default() -> Self {
        Self {
            ping_period_ms: DEFAULT_PING_PERIOD_MS,
            default_request_timeout_ms: DEFAULT_REQUEST_TIMEOUT_MS,
            conn_idle_timeout_ms: DEFAULT_CONN_IDLE_TIMEOUT_MS,
        }
    }
}

impl PreAuthTimersMs {
    /// Serialize all three timers into Blaze 3.19 `PreAuthResponse.CONF.CONF` microsecond strings.
    pub fn to_wire_microsecond_map(self) -> BTreeMap<String, String> {
        let mut map = BTreeMap::new();
        map.insert(
            "connIdleTimeout".to_owned(),
            (u64::from(self.conn_idle_timeout_ms) * 1_000).to_string(),
        );
        map.insert(
            "defaultRequestTimeout".to_owned(),
            (u64::from(self.default_request_timeout_ms) * 1_000).to_string(),
        );
        map.insert(
            "pingPeriod".to_owned(),
            (u64::from(self.ping_period_ms) * 1_000).to_string(),
        );
        map
    }

    /// Parse `PreAuthResponse.CONF.CONF` microsecond strings back into millisecond timers,
    /// falling back to [`Default`] for any missing or non-numeric key.
    pub fn from_wire_microsecond_map(map: &BTreeMap<String, String>) -> Self {
        let def = Self::default();
        let parse_us_to_ms = |key: &str, fallback: u32| -> u32 {
            map.get(key)
                .and_then(|s| s.parse::<u64>().ok())
                .map_or(fallback, |us| (us / 1_000).min(u64::from(u32::MAX)) as u32)
        };
        Self {
            ping_period_ms: parse_us_to_ms("pingPeriod", def.ping_period_ms),
            default_request_timeout_ms: parse_us_to_ms(
                "defaultRequestTimeout",
                def.default_request_timeout_ms,
            ),
            conn_idle_timeout_ms: parse_us_to_ms("connIdleTimeout", def.conn_idle_timeout_ms),
        }
    }
}

/// 11-field Blaze 3.19 `Blaze::ClientInfo`
/// (`BSDK`, `BTIM`, `CLNT`, `CPFT`, `CSKU`, `CVER`, `DSDK`, `ENV`, `HWID`, `LOC`, `MAC`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientInfo {
    pub blaze_sdk_version: String,
    pub blaze_sdk_build_date: String,
    pub client_name: String,
    /// `CPFT` — `Blaze::ClientPlatformType` enum (`0=INVALID`, `2=PS3`, `4=PC`, etc.).
    pub client_platform: i32,
    pub client_sku_id: String,
    pub client_version: String,
    pub dirty_sdk_version: String,
    pub environment: String,
    /// `HWID` — client hardware identifier string.
    pub hardware_id: String,
    pub client_locale: u32,
    pub mac_address: String,
}

impl Default for ClientInfo {
    fn default() -> Self {
        Self {
            blaze_sdk_version: String::new(),
            blaze_sdk_build_date: String::new(),
            client_name: String::new(),
            client_platform: ClientPlatformType::Invalid.as_i32(),
            client_sku_id: String::new(),
            client_version: String::new(),
            dirty_sdk_version: String::new(),
            environment: String::new(),
            hardware_id: String::new(),
            client_locale: 0,
            mac_address: String::new(),
        }
    }
}

impl ClientInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_sdk_version: fields.get_str("BSDK").unwrap_or("").to_owned(),
            blaze_sdk_build_date: fields.get_str("BTIM").unwrap_or("").to_owned(),
            client_name: fields.get_str("CLNT").unwrap_or("").to_owned(),
            client_platform: fields
                .get_i32("CPFT")
                .unwrap_or(ClientPlatformType::Invalid.as_i32()),
            client_sku_id: fields.get_str("CSKU").unwrap_or("").to_owned(),
            client_version: fields.get_str("CVER").unwrap_or("").to_owned(),
            dirty_sdk_version: fields.get_str("DSDK").unwrap_or("").to_owned(),
            environment: fields.get_str("ENV").unwrap_or("").to_owned(),
            hardware_id: fields.get_str("HWID").unwrap_or("").to_owned(),
            client_locale: fields.get_u32("LOC").unwrap_or(0),
            mac_address: fields.get_str("MAC").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "BSDK" => capped(&self.blaze_sdk_version, 64),
            "BTIM" => capped(&self.blaze_sdk_build_date, 64),
            "CLNT" => capped(&self.client_name, 64),
            "CPFT" => self.client_platform,
            "CSKU" => capped(&self.client_sku_id, 64),
            "CVER" => capped(&self.client_version, 64),
            "DSDK" => capped(&self.dirty_sdk_version, 64),
            "ENV"  => capped(&self.environment, 16),
            "HWID" => capped(&self.hardware_id, 128),
            "LOC"  => self.client_locale,
            "MAC"  => capped(&self.mac_address, 32),
        }
    }
}

/// `Blaze::Util::FetchConfigResponse` (`CONF: map<String, String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchClientConfigResponse {
    pub config: BTreeMap<String, String>,
}

impl FetchClientConfigResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            config: fields.get_str_map("CONF"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_btree("CONF", &self.config)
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
        crate::tdf_struct! {
            "CDAT" => self.client_data.encode_tdf(),
            "CINF" => self.client_info.encode_tdf(),
            "FCCR" => self.fetch_client_config.encode_tdf(),
        }
    }
}

/// 13-field Blaze 3.19 `Blaze::Util::PreAuthResponse` (`0x0009:7`):
/// `ASRC`, `CIDS`, `CONF`, `EEFA`, `ESRC`, `INST`, `MINR`, `NASP`, `PILD`, `PLAT`, `QOSS`, `RSRC`, `SVER`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreAuthResponse {
    pub asrc: String,
    pub component_ids: Vec<u16>,
    /// Timer configuration encoded into `CONF.CONF` in **microseconds** (`ms * 1_000`).
    pub timers: PreAuthTimersMs,
    /// Optional additional string entries merged into `CONF.CONF` alongside timer keys.
    pub extra_config: BTreeMap<String, String>,
    /// `EEFA` — entitlement enabled for anonymous / external entitlement flag (default `true`).
    pub enable_external_entitlements: bool,
    /// `ESRC` — entitlement source string.
    pub entitlement_source: String,
    pub instance_name: String,
    /// `MINR` — underage-supported flag (`bool`).
    pub underage_supported: bool,
    pub nasp: String,
    pub pild: String,
    pub platform: String,
    pub qos: Option<QosConfigInfo>,
    pub registration_source: String,
    pub server_version: String,
}

impl Default for PreAuthResponse {
    fn default() -> Self {
        Self {
            asrc: String::new(),
            component_ids: Vec::new(),
            timers: PreAuthTimersMs::default(),
            extra_config: BTreeMap::new(),
            enable_external_entitlements: true,
            entitlement_source: String::new(),
            instance_name: String::new(),
            underage_supported: false,
            nasp: String::new(),
            pild: String::new(),
            platform: String::new(),
            qos: None,
            registration_source: String::new(),
            server_version: String::new(),
        }
    }
}

impl PreAuthResponse {
    pub fn encode_tdf(&self) -> TdfStruct {
        let mut conf_map = self.extra_config.clone();
        conf_map.extend(self.timers.to_wire_microsecond_map());
        let conf_struct = TdfStruct::new().with_str_btree("CONF", &conf_map);

        let mut resp = TdfStruct::new()
            .with_str_capped("ASRC", &self.asrc, 64)
            .with_u16_list("CIDS", self.component_ids.iter().copied())
            .with_struct("CONF", conf_struct)
            .with_bool("EEFA", self.enable_external_entitlements)
            .with_str_capped("ESRC", &self.entitlement_source, 64)
            .with_str_capped("INST", &self.instance_name, 256)
            .with_bool("MINR", self.underage_supported)
            .with_str_capped("NASP", &self.nasp, 32)
            .with_str_capped("PILD", &self.pild, 64)
            .with_str_capped("PLAT", &self.platform, 256)
            .with_str_capped("RSRC", &self.registration_source, 64)
            .with_str_capped("SVER", &self.server_version, 256);

        if let Some(qos) = &self.qos {
            resp = resp.with_struct("QOSS", qos.encode_tdf());
        }
        resp
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let conf_map = fields
            .get_struct("CONF")
            .map(|c| c.get_str_map("CONF"))
            .unwrap_or_default();
        let timers = PreAuthTimersMs::from_wire_microsecond_map(&conf_map);
        let mut extra_config = conf_map;
        extra_config.remove("pingPeriod");
        extra_config.remove("defaultRequestTimeout");
        extra_config.remove("connIdleTimeout");

        Self {
            asrc: fields.get_str("ASRC").unwrap_or("").to_owned(),
            component_ids: fields
                .get_i64_list("CIDS")
                .into_iter()
                .map(|v| v as u16)
                .collect(),
            timers,
            extra_config,
            enable_external_entitlements: fields.get_bool("EEFA").unwrap_or(true),
            entitlement_source: fields.get_str("ESRC").unwrap_or("").to_owned(),
            instance_name: fields.get_str("INST").unwrap_or("").to_owned(),
            underage_supported: fields.get_bool("MINR").unwrap_or(false),
            nasp: fields.get_str("NASP").unwrap_or("").to_owned(),
            pild: fields.get_str("PILD").unwrap_or("").to_owned(),
            platform: fields.get_str("PLAT").unwrap_or("").to_owned(),
            qos: fields.get_struct("QOSS").map(QosConfigInfo::parse),
            registration_source: fields.get_str("RSRC").unwrap_or("").to_owned(),
            server_version: fields.get_str("SVER").unwrap_or("").to_owned(),
        }
    }
}

/// Build `Blaze::Util::PreAuthResponse` (`0x0009:7`).
pub fn build_pre_auth_response(params: &PreAuthResponse) -> TdfStruct {
    params.encode_tdf()
}

/// `Blaze::Util::PingResponse` (`0x0009:2`, `STIM: u32` Unix epoch seconds).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PingResponse {
    pub server_time: u32,
}

impl PingResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            server_time: fields.get_u32("STIM").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new().with_u32("STIM", self.server_time)
    }
}

/// Build `Blaze::Util::PingResponse` (`0x0009:2`, `STIM: u32`).
pub fn build_ping_response(unix_epoch_secs: u32) -> TdfStruct {
    PingResponse {
        server_time: unix_epoch_secs,
    }
    .encode_tdf()
}

/// 15-field Blaze 3.19 `Blaze::Util::GetTelemetryServerResponse` (`0x0009:5`):
/// `ADRS`, `ANON`, `DISA`, `EDCT`, `FILT`, `LOC`, `MINR`, `NOOK`, `PORT`, `SDLY`, `SESS`, `SKEY`,
/// `SPCT`, `STIM`, `SVNM`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TelemetryServer {
    pub address: String,
    pub anonymous: bool,
    pub disable: String,
    /// `EDCT` — enable domain/data-collection telemetry flag.
    pub enable_data_collection: bool,
    pub filter: String,
    pub locale: u32,
    /// `MINR` — underage/minor telemetry flag.
    pub underage: bool,
    pub no_toggle_ok: String,
    pub port: u32,
    pub send_delay_ms: u32,
    pub session_id: String,
    pub key: String,
    pub send_percentage: u32,
    pub use_server_time: String,
    /// `SVNM` — Blaze service name.
    pub service_name: String,
}

impl TelemetryServer {
    pub fn disabled(session_key: impl Into<String>) -> Self {
        Self {
            anonymous: true,
            send_delay_ms: 15_000,
            session_id: session_key.into(),
            ..Self::default()
        }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            address: fields.get_str("ADRS").unwrap_or("").to_owned(),
            anonymous: fields.get_bool("ANON").unwrap_or(false),
            disable: fields.get_str("DISA").unwrap_or("").to_owned(),
            enable_data_collection: fields.get_bool("EDCT").unwrap_or(false),
            filter: fields.get_str("FILT").unwrap_or("").to_owned(),
            locale: fields.get_u32("LOC").unwrap_or(0),
            underage: fields.get_bool("MINR").unwrap_or(false),
            no_toggle_ok: fields.get_str("NOOK").unwrap_or("").to_owned(),
            port: fields.get_u32("PORT").unwrap_or(0),
            send_delay_ms: fields.get_u32("SDLY").unwrap_or(0),
            session_id: fields.get_str("SESS").unwrap_or("").to_owned(),
            key: fields.get_str("SKEY").unwrap_or("").to_owned(),
            send_percentage: fields.get_u32("SPCT").unwrap_or(0),
            use_server_time: fields.get_str("STIM").unwrap_or("").to_owned(),
            service_name: fields.get_str("SVNM").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "ADRS" => capped(&self.address, 64),
            "ANON" => self.anonymous,
            "DISA" => capped(&self.disable, 1024),
            "EDCT" => self.enable_data_collection,
            "FILT" => capped(&self.filter, 1024),
            "LOC"  => self.locale,
            "MINR" => self.underage,
            "NOOK" => capped(&self.no_toggle_ok, 1024),
            "PORT" => self.port,
            "SDLY" => self.send_delay_ms,
            "SESS" => capped(&self.session_id, 32),
            "SKEY" => capped(&self.key, 512),
            "SPCT" => self.send_percentage,
            "STIM" => capped(&self.use_server_time, 8),
            "SVNM" => capped(&self.service_name, 64),
        }
    }
}

/// Build `Blaze::Util::GetTelemetryServerResponse` (`0x0009:5`).
pub fn build_telemetry_server(params: &TelemetryServer) -> TdfStruct {
    params.encode_tdf()
}

/// `Blaze::Util::GetTickerServerResponse` (`0x0009:6`: `ADRS[64]`, `PORT: u32`, `SKEY[512]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TickerServer {
    pub address: String,
    pub port: u32,
    pub key: String,
}

impl TickerServer {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            address: fields.get_str("ADRS").unwrap_or("").to_owned(),
            port: fields.get_u32("PORT").unwrap_or(0),
            key: fields.get_str("SKEY").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        build_ticker_server(&self.address, self.port, &self.key)
    }
}

/// Empty request placeholder for `Util::postAuth` (`0x0009:8`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PostAuthRequest;

impl PostAuthRequest {
    pub fn parse(_fields: &TdfStruct) -> Self {
        Self
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
    }
}

/// `Blaze::Util::PostAuthResponse` (`0x0009:8`: `PSS`, `TELE`, `TICK`, `UROP`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostAuthResponse {
    pub pss: PssConfig,
    pub telemetry: TelemetryServer,
    pub ticker: TickerServer,
    pub user_options: UserOptions,
}

impl PostAuthResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            pss: fields
                .get_struct("PSS")
                .map(PssConfig::parse)
                .unwrap_or_default(),
            telemetry: fields
                .get_struct("TELE")
                .map(TelemetryServer::parse)
                .unwrap_or_default(),
            ticker: fields
                .get_struct("TICK")
                .map(TickerServer::parse)
                .unwrap_or_default(),
            user_options: fields
                .get_struct("UROP")
                .map(UserOptions::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "PSS"  => self.pss.encode_tdf(),
            "TELE" => self.telemetry.encode_tdf(),
            "TICK" => self.ticker.encode_tdf(),
            "UROP" => self.user_options.encode_tdf(),
        }
    }
}

/// Build `Blaze::Util::PostAuthResponse` (`0x0009:8`).
pub fn build_post_auth_response(params: &PostAuthResponse) -> TdfStruct {
    params.encode_tdf()
}

/// `Blaze::Util::UserText` (`UTXT: string`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserText {
    pub text: String,
}

impl UserText {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            text: fields.get_str("UTXT").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str("UTXT", &self.text)
    }
}

/// `Blaze::Util::UserStringList` (`0x0009:20` `filterForProfanity` request: `UTXT: list<UserText>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterUserTextRequest {
    pub texts: Vec<UserText>,
}

impl FilterUserTextRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let texts = fields
            .get_list("UTXT")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(UserText::parse)
            .collect();
        Self { texts }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_list(
            "UTXT",
            WireType::Struct,
            self.texts
                .iter()
                .map(|t| TdfValue::Struct(t.encode_tdf()))
                .collect(),
        )
    }
}

/// `Blaze::Util::FilteredUserText` (`DIRT: i32` filter result enum, `UTXT: string`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilteredUserText {
    pub result: i32,
    pub filtered_text: String,
}

impl FilteredUserText {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            result: fields.get_i32("DIRT").unwrap_or(0),
            filtered_text: fields.get_str("UTXT").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "DIRT" => self.result,
            "UTXT" => self.filtered_text.as_str(),
        }
    }
}

/// `Blaze::Util::FilterUserTextResponse` (`0x0009:20` response: `TLST: list<FilteredUserText>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterUserTextResponse {
    pub filtered_texts: Vec<FilteredUserText>,
}

impl FilterUserTextResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        let filtered_texts = fields
            .get_list("TLST")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(FilteredUserText::parse)
            .collect();
        Self { filtered_texts }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_list(
            "TLST",
            WireType::Struct,
            self.filtered_texts
                .iter()
                .map(|t| TdfValue::Struct(t.encode_tdf()))
                .collect(),
        )
    }
}

/// `Blaze::Util::UserSettingsLoadAllResponse` (`0x0009:12`: `SMAP: map<String, String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSettingsLoadAllResponse {
    pub data_map: BTreeMap<String, String>,
}

impl UserSettingsLoadAllResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            data_map: fields.get_str_map("SMAP"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_btree("SMAP", &self.data_map)
    }
}
