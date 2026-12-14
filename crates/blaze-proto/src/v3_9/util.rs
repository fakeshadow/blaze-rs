//! Blaze 3.9 `Util` (`0x0009`) command IDs, error codes, request parsers, and TDF builders.
//!
//! Overrides [`build_pre_auth_response`] and [`build_pre_auth_response_with_extras`] to format
//! `CONF["pingPeriod"]` as `"<secs>s"` (required by Blaze 3.9.x `TimeValue::parseTimeInterval`).

use crate::heat2::TdfStruct;

pub use crate::v3_common::util::{
    ALL_UTIL_COMMANDS, ALL_UTIL_ERRORS, CMD_DELETE_USER_SETTINGS, CMD_FETCH_CLIENT_CONFIG,
    CMD_FETCH_QOS_CONFIG, CMD_FILTER_FOR_PROFANITY, CMD_GET_PSS_CONFIG, CMD_GET_TELEMETRY_SERVER,
    CMD_GET_TICKER_SERVER, CMD_GET_USER_OPTIONS, CMD_LOCALIZE_STRINGS, CMD_PING, CMD_POST_AUTH,
    CMD_PRE_AUTH, CMD_SET_CLIENT_DATA, CMD_SET_CLIENT_METRICS, CMD_SET_CLIENT_METRICS_LEGACY,
    CMD_SET_CONNECTION_STATE, CMD_SET_USER_OPTIONS, CMD_SUSPEND_USER_PING, CMD_USER_SETTINGS_LOAD,
    CMD_USER_SETTINGS_LOAD_ALL, CMD_USER_SETTINGS_SAVE, ClientData, ClientInfo, ClientMetrics,
    DEFAULT_PING_PERIOD_MS, DEFAULT_QOS_NUM_PROBES, ERR_UTIL_CONFIG_NOT_FOUND,
    ERR_UTIL_PING_SUSPENDED, ERR_UTIL_PSS_NO_SERVERS_AVAILABLE,
    ERR_UTIL_SUSPEND_PING_TIME_TOO_LARGE, ERR_UTIL_SUSPEND_PING_TIME_TOO_SMALL,
    ERR_UTIL_TELEMETRY_INVALID_MAC_ADDRESS, ERR_UTIL_TELEMETRY_KEY_TOO_LONG,
    ERR_UTIL_TELEMETRY_NO_SERVERS_AVAILABLE, ERR_UTIL_TELEMETRY_OUT_OF_MEMORY,
    ERR_UTIL_TICKER_KEY_TOO_LONG, ERR_UTIL_TICKER_NO_SERVERS_AVAILABLE, ERR_UTIL_USS_DB_ERROR,
    ERR_UTIL_USS_RECORD_NOT_FOUND, ERR_UTIL_USS_TOO_MANY_KEYS, ERR_UTIL_USS_USER_NO_EXTENDED_DATA,
    FetchClientConfigRequest, GetTelemetryServerRequest, MAX_USER_SETTINGS_DATA_LEN,
    MIN_PING_PERIOD_MS, NetworkQosData, PingPeriodFormat, PostAuthParams, PreAuthExtras,
    PreAuthParams, PreAuthRequest, PreAuthResponse, PssConfig, QosConfigInfo, QosConfigParams,
    QosPingSiteInfo, TelemetryServerParams, UserOptions, UserSettingsLoadRequest,
    UserSettingsResponse, UserSettingsSaveRequest, build_fetch_client_config_response,
    build_ping_response, build_post_auth_response, build_pre_auth_response_with_options,
    build_telemetry_server, build_ticker_server, build_user_settings_load_all_response,
    build_user_settings_response, encode_component_id_list, util_command_name, util_error_name,
};

/// Build Blaze 3.9.x `Blaze::Util::PreAuthResponse` (`0x0009:7`) using `"<secs>s"` interval
/// formatting for `CONF["pingPeriod"]` (required by `TimeValue::parseTimeInterval`).
pub fn build_pre_auth_response(params: &PreAuthParams) -> TdfStruct {
    build_pre_auth_response_with_options(params, PingPeriodFormat::SecondsSuffix, false)
}

/// Build Blaze 3.9.x `Blaze::Util::PreAuthResponse` (`0x0009:7`) with `"<secs>s"` `pingPeriod`
/// formatting and an empty `QOSS` (`BWPS` empty, no `LTPS`) when `params.qos` is `None` so titles
/// bypass external QoS probing cleanly.
pub fn build_pre_auth_response_empty_qos(params: &PreAuthParams) -> TdfStruct {
    build_pre_auth_response_with_options(params, PingPeriodFormat::SecondsSuffix, true)
}

/// Build full 14-member Blaze 3.9.x `Blaze::Util::PreAuthResponse` (`0x0009:7`), including
/// `CNGN`, `PILD`, `PTAG`, and `RSRC`, with `"<secs>s"` `pingPeriod` formatting.
pub fn build_pre_auth_response_with_extras(
    params: &PreAuthParams,
    extras: &PreAuthExtras,
) -> TdfStruct {
    PreAuthResponse::from_params(params, PingPeriodFormat::SecondsSuffix)
        .with_extras(extras)
        .encode_tdf()
}
