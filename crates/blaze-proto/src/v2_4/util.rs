//! Blaze 2.4 `Util` (`0x0009`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Re-exports all wire-identical `Util` commands, errors, and TDF structs from
//! [`crate::v2_11::util`], while providing the Blaze 2.4 8-field [`TelemetryServer`] (omitting
//! `ANON` and `LOC`) and matching [`PostAuthResponse`].

pub use crate::v2_11::util::{
    CMD_FETCH_CLIENT_CONFIG, CMD_FETCH_QOS_CONFIG, CMD_GET_TELEMETRY_SERVER, CMD_GET_TICKER_SERVER,
    CMD_PING, CMD_POST_AUTH, CMD_PRE_AUTH, CMD_SET_CLIENT_DATA, CMD_SET_CLIENT_METRICS,
    CMD_SET_CONNECTION_STATE, CMD_USER_SETTINGS_LOAD, CMD_USER_SETTINGS_LOAD_ALL,
    CMD_USER_SETTINGS_SAVE, ClientData, ClientInfo, ERR_UTIL_CONFIG_NOT_FOUND,
    ERR_UTIL_USS_RECORD_NOT_FOUND, FetchClientConfigRequest, FetchClientConfigResponse,
    NetworkQosData, PingResponse, PostAuthRequest, PreAuthRequest, PreAuthResponse, QosConfigInfo,
    QosPingSiteInfo, TickerServer, UserSettingsLoadAllRequest, UserSettingsLoadAllResponse,
    UserSettingsLoadRequest, UserSettingsResponse, UserSettingsSaveRequest, util_command_name,
    util_error_name,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, TdfMessage};

use super::tags;

/// Blaze 2.4 `Blaze::Util::TelemetryServer` (8 fields: `ADRS`, `DISA`, `FILT`, `NOOK`, `PORT`,
/// `SDLY`, `SKEY`, `SPCT`; omits `ANON` and `LOC` added in later Blaze 2.x revisions).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TelemetryServer {
    pub address: String,
    pub disable: String,
    pub filter: String,
    pub no_toggle_ok: String,
    pub port: u32,
    pub send_delay: u32,
    pub session_key: String,
    pub send_percentage: u32,
}

impl TelemetryServer {
    /// Disabled telemetry server preset (`PORT = 0`, `SPCT = 0`).
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            address: String::new(),
            disable: "AD,AF,AG".to_owned(),
            filter: "-UION/****".to_owned(),
            no_toggle_ok: "US,CA,MX".to_owned(),
            port: 0,
            send_delay: 15_000,
            session_key: String::new(),
            send_percentage: 0,
        }
    }
}

impl TdfMessage for TelemetryServer {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::ADRS, &self.address);
        s.insert_string(tags::DISA, &self.disable);
        s.insert_string(tags::FILT, &self.filter);
        s.insert_string(tags::NOOK, &self.no_toggle_ok);
        s.insert_u32(tags::PORT, self.port);
        s.insert_u32(tags::SDLY, self.send_delay);
        s.insert_string(tags::SKEY, &self.session_key);
        s.insert_u32(tags::SPCT, self.send_percentage);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            address: s.get_string(tags::ADRS)?.unwrap_or_default().to_owned(),
            disable: s.get_string(tags::DISA)?.unwrap_or_default().to_owned(),
            filter: s.get_string(tags::FILT)?.unwrap_or_default().to_owned(),
            no_toggle_ok: s.get_string(tags::NOOK)?.unwrap_or_default().to_owned(),
            port: s.get_u32(tags::PORT)?.unwrap_or(0),
            send_delay: s.get_u32(tags::SDLY)?.unwrap_or(0),
            session_key: s.get_string(tags::SKEY)?.unwrap_or_default().to_owned(),
            send_percentage: s.get_u32(tags::SPCT)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.4 `Blaze::Util::PostAuthResponse` (`TELE`, `TICK`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostAuthResponse {
    pub telemetry: TelemetryServer,
    pub ticker: TickerServer,
}

impl TdfMessage for PostAuthResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_struct(tags::TELE, self.telemetry.to_heat2());
        s.insert_struct(tags::TICK, self.ticker.to_heat2());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let telemetry = match s.get_struct(tags::TELE)? {
            Some(inner) => TelemetryServer::from_heat2(inner)?,
            None => TelemetryServer::default(),
        };
        let ticker = match s.get_struct(tags::TICK)? {
            Some(inner) => TickerServer::from_heat2(inner)?,
            None => TickerServer::default(),
        };
        Ok(Self { telemetry, ticker })
    }
}
