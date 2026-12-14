//! Blaze 14.2 `Util` (`0x0009`) command IDs and TDF builders.

use std::collections::BTreeMap;

use crate::heat2::TdfStruct;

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
pub const CMD_USER_SETTINGS_LOAD_MULTIPLE: u16 = 15;
pub const CMD_FILTER_FOR_PROFANITY: u16 = 20;
pub const CMD_FETCH_QOS_CONFIG: u16 = 21;
pub const CMD_SET_CLIENT_METRICS: u16 = 22;
pub const CMD_SET_CONNECTION_STATE: u16 = 23;
pub const CMD_GET_USER_OPTIONS: u16 = 25;
pub const CMD_SET_USER_OPTIONS: u16 = 26;
pub const CMD_SUSPEND_USER_PING: u16 = 27;
pub const CMD_SET_CLIENT_STATE: u16 = 28;

/// All 21 standard Blaze 14.2 `Util` (`0x0009`) RPC command IDs.
pub const ALL_UTIL_COMMANDS: [u16; 21] = [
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
    CMD_USER_SETTINGS_LOAD_MULTIPLE,
    CMD_FILTER_FOR_PROFANITY,
    CMD_FETCH_QOS_CONFIG,
    CMD_SET_CLIENT_METRICS,
    CMD_SET_CONNECTION_STATE,
    CMD_GET_USER_OPTIONS,
    CMD_SET_USER_OPTIONS,
    CMD_SUSPEND_USER_PING,
    CMD_SET_CLIENT_STATE,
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
        CMD_USER_SETTINGS_LOAD_MULTIPLE => "userSettingsLoadMultiple",
        CMD_FILTER_FOR_PROFANITY => "filterForProfanity",
        CMD_FETCH_QOS_CONFIG => "fetchQosConfig",
        CMD_SET_CLIENT_METRICS => "setClientMetrics",
        CMD_SET_CONNECTION_STATE => "setConnectionState",
        CMD_GET_USER_OPTIONS => "getUserOptions",
        CMD_SET_USER_OPTIONS => "setUserOptions",
        CMD_SUSPEND_USER_PING => "suspendUserPing",
        CMD_SET_CLIENT_STATE => "setClientState",
        _ => "unknownUtilCommand",
    }
}

/// Well-known `PreAuthResponse.CONF` keys consumed by Blaze 14 `LoginStateMachineConsole`.
pub const CONF_KEY_NUCLEUS_CONNECT: &str = "nucleusConnect";
pub const CONF_KEY_REDIRECT_URI: &str = "redirect_uri";
pub const CONF_KEY_PING_PERIOD: &str = "pingPeriod";

#[derive(Debug, Clone)]
pub struct QosPingSite {
    pub alias: String,
    pub address: String,
    pub port: u16,
    pub site_name: String,
}

impl QosPingSite {
    fn encode_tdf(&self) -> TdfStruct {
        build_qos_ping_site_info(&self.address, self.port, &self.site_name)
    }
}

#[derive(Debug, Clone)]
pub struct QosConfigParams {
    pub bandwidth_site: QosPingSite,
    pub latency_sites: Vec<QosPingSite>,
    pub num_probes: u32,
    pub service_id: u32,
    pub timeout_us: i64,
}

/// Build `Blaze::QosPingSiteInfo` (`PSA`, `PSP`, `SNA`).
pub fn build_qos_ping_site_info(address: &str, port: u16, site_name: &str) -> TdfStruct {
    TdfStruct::new()
        .with_str("PSA", address)
        .with_u16("PSP", port)
        .with_str("SNA", site_name)
}

/// Build `Blaze::QosConfigInfo` (`BWPS`, `LNP`, `LTPS`, `SVID`, `TIME`).
pub fn build_qos_config_info(params: &QosConfigParams) -> TdfStruct {
    TdfStruct::new()
        .with_struct("BWPS", params.bandwidth_site.encode_tdf())
        .with_u32("LNP", params.num_probes)
        .with_str_struct_map(
            "LTPS",
            params
                .latency_sites
                .iter()
                .map(|s| (s.alias.clone(), s.encode_tdf())),
        )
        .with_u32("SVID", params.service_id)
        .with_time_us("TIME", params.timeout_us)
}

#[derive(Debug, Clone)]
pub struct PreAuthParams {
    pub asrc: String,
    pub esrc: String,
    pub rsrc: String,
    pub component_ids: Vec<u16>,
    pub config_entries: Vec<(String, String)>,
    pub instance_name: String,
    pub machine_id: u32,
    pub minor: bool,
    pub nasp: String,
    pub persona_id_list_domain: String,
    pub platform: String,
    pub qos: QosConfigParams,
    pub server_version: String,
}

/// Build `Blaze::Util::PreAuthResponse` (`ASRC`, `CIDS`, `CONF`, `ESRC`, `INST`, `MAID`, `MINR`,
/// `NASP`, `PILD`, `PLAT`, `QOSS`, `RSRC`, `SVER`).
pub fn build_pre_auth_response(params: &PreAuthParams) -> TdfStruct {
    let fetch_cfg = TdfStruct::new().with_str_map("CONF", params.config_entries.iter().cloned());

    TdfStruct::new()
        .with_str("ASRC", &params.asrc)
        .with_i64_list("CIDS", params.component_ids.iter().map(|&c| i64::from(c)))
        .with_struct("CONF", fetch_cfg)
        .with_str("ESRC", &params.esrc)
        .with_str("INST", &params.instance_name)
        .with_u32("MAID", params.machine_id)
        .with_bool("MINR", params.minor)
        .with_str("NASP", &params.nasp)
        .with_str("PILD", &params.persona_id_list_domain)
        .with_str("PLAT", &params.platform)
        .with_struct("QOSS", build_qos_config_info(&params.qos))
        .with_str("RSRC", &params.rsrc)
        .with_str("SVER", &params.server_version)
}

#[derive(Debug, Clone)]
pub struct PostAuthParams {
    pub telemetry_address: String,
    pub telemetry_port: u16,
    pub telemetry_anonymous: bool,
    pub telemetry_locale: u32,
    pub telemetry_no_toggle_ok: String,
    pub telemetry_send_delay_ms: u32,
    pub telemetry_session: String,
    pub telemetry_key: String,
    pub telemetry_send_percentage: u32,
    pub telemetry_use_server_time: String,
    pub service_name: String,
    pub ticker_address: String,
    pub ticker_port: u16,
    pub ticker_key: String,
    pub telemetry_opt: i64,
}

/// Build `Blaze::Util::PostAuthResponse` (`TELE`, `TICK`, `UROP`).
pub fn build_post_auth_response(params: &PostAuthParams) -> TdfStruct {
    let tele = TdfStruct::new()
        .with_str("ADRS", &params.telemetry_address)
        .with_bool("ANON", params.telemetry_anonymous)
        .with_str("DISA", "")
        .with_str("FILT", "")
        .with_u32("LOC", params.telemetry_locale)
        .with_str("NOOK", &params.telemetry_no_toggle_ok)
        .with_u16("PORT", params.telemetry_port)
        .with_u32("SDLY", params.telemetry_send_delay_ms)
        .with_str("SESS", &params.telemetry_session)
        .with_str("SKEY", &params.telemetry_key)
        .with_u32("SPCT", params.telemetry_send_percentage)
        .with_str("STIM", &params.telemetry_use_server_time)
        .with_str("SVNM", &params.service_name);

    let tick = TdfStruct::new()
        .with_str("ADRS", &params.ticker_address)
        .with_u16("PORT", params.ticker_port)
        .with_str("SKEY", &params.ticker_key);

    let urop = TdfStruct::new().with_i64("TMOP", params.telemetry_opt);

    TdfStruct::new()
        .with_struct("TELE", tele)
        .with_struct("TICK", tick)
        .with_struct("UROP", urop)
}

/// Build `Blaze::Util::PingResponse` (`STIM`).
pub fn build_ping_response(unix_epoch_secs: u64) -> TdfStruct {
    TdfStruct::new().with_u64("STIM", unix_epoch_secs)
}

/// Build `Blaze::Util::FetchConfigResponse` (`0x0009:1`, `CONF`).
pub fn build_fetch_client_config_response(entries: &[(String, String)]) -> TdfStruct {
    TdfStruct::new().with_str_map("CONF", entries.iter().cloned())
}

/// Build `Blaze::Util::UserSettingsResponse` (`0x0009:10`, `DATA`, `KEY`).
pub fn build_user_settings_response(key: &str, data: &str) -> TdfStruct {
    TdfStruct::new().with_str("DATA", data).with_str("KEY", key)
}

/// Build `Blaze::Util::UserSettingsLoadAllResponse` (`0x0009:12`, `SMAP`).
pub fn build_user_settings_load_all_response(entries: &BTreeMap<String, String>) -> TdfStruct {
    TdfStruct::new().with_str_btree("SMAP", entries)
}
