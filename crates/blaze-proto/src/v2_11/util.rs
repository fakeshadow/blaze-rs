//! Blaze 2.11 `Util` (`0x0009`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Shares command/error constants and wire-identical TDF structs ([`ClientInfo`],
//! [`FetchClientConfigRequest`], [`QosPingSiteInfo`], [`QosConfigInfo`], [`NetworkQosData`],
//! [`UserSettingsLoadRequest`], [`UserSettingsSaveRequest`], [`UserSettingsResponse`]) directly
//! with Blaze 3.x, implementing Blaze 2.x [`TdfMessage`] on those shared types.

use std::collections::BTreeMap;

pub use crate::v3_common::util::{
    CMD_FETCH_CLIENT_CONFIG, CMD_FETCH_QOS_CONFIG, CMD_GET_TELEMETRY_SERVER, CMD_GET_TICKER_SERVER,
    CMD_PING, CMD_POST_AUTH, CMD_PRE_AUTH, CMD_SET_CLIENT_DATA, CMD_SET_CLIENT_METRICS,
    CMD_SET_CONNECTION_STATE, CMD_USER_SETTINGS_LOAD, CMD_USER_SETTINGS_LOAD_ALL,
    CMD_USER_SETTINGS_SAVE, ClientInfo, ERR_UTIL_CONFIG_NOT_FOUND, ERR_UTIL_USS_RECORD_NOT_FOUND,
    FetchClientConfigRequest, NetworkQosData, QosConfigInfo, QosPingSiteInfo,
    UserSettingsLoadRequest, UserSettingsResponse, UserSettingsSaveRequest, util_command_name,
    util_error_name,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, Heat2Value, TdfMessage};

use super::tags;

// Blaze 2.x fixed-width Heat2 codec implementations for structs shared with Blaze 3.x.

impl TdfMessage for ClientInfo {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::BSDK, &self.blaze_sdk_version);
        s.insert_string(tags::BTIM, &self.blaze_sdk_build_date);
        s.insert_string(tags::CLNT, &self.client_name);
        s.insert_string(tags::CSKU, &self.client_sku_id);
        s.insert_string(tags::CVER, &self.client_version);
        s.insert_string(tags::DSDK, &self.dirty_sdk_version);
        s.insert_string(tags::ENV, &self.environment);
        s.insert_u32(tags::LOC, self.client_locale);
        s.insert_string(tags::MAC, &self.mac_address);
        s.insert_string(tags::PLAT, &self.platform);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            blaze_sdk_version: s.get_string(tags::BSDK)?.unwrap_or_default().to_owned(),
            blaze_sdk_build_date: s.get_string(tags::BTIM)?.unwrap_or_default().to_owned(),
            client_name: s.get_string(tags::CLNT)?.unwrap_or_default().to_owned(),
            client_sku_id: s.get_string(tags::CSKU)?.unwrap_or_default().to_owned(),
            client_version: s.get_string(tags::CVER)?.unwrap_or_default().to_owned(),
            dirty_sdk_version: s.get_string(tags::DSDK)?.unwrap_or_default().to_owned(),
            environment: s.get_string(tags::ENV)?.unwrap_or_default().to_owned(),
            client_locale: s.get_u32(tags::LOC)?.unwrap_or(0),
            mac_address: s.get_string(tags::MAC)?.unwrap_or_default().to_owned(),
            platform: s.get_string(tags::PLAT)?.unwrap_or_default().to_owned(),
        })
    }
}

impl TdfMessage for FetchClientConfigRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::CFID, &self.config_section);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            config_section: s.get_string(tags::CFID)?.unwrap_or_default().to_owned(),
        })
    }
}

impl TdfMessage for QosPingSiteInfo {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::PSA, &self.address);
        s.insert_u16(tags::PSP, self.port);
        s.insert_string(tags::SNA, &self.site_name);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            address: s.get_string(tags::PSA)?.unwrap_or_default().to_owned(),
            port: s.get_u16(tags::PSP)?.unwrap_or(0),
            site_name: s.get_string(tags::SNA)?.unwrap_or_default().to_owned(),
        })
    }
}

impl TdfMessage for QosConfigInfo {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_struct(tags::BWPS, self.bandwidth_ping_site.to_heat2());
        s.insert_u16(tags::LNP, self.num_probes);
        let entries: Vec<(Heat2Value, Heat2Value)> = self
            .latency_ping_sites
            .iter()
            .map(|(k, v)| {
                (
                    Heat2Value::String(k.clone()),
                    Heat2Value::Struct(v.to_heat2()),
                )
            })
            .collect();
        s.insert_map(tags::LTPS, entries);
        s.insert_u32(tags::SVID, self.service_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let bandwidth_ping_site = match s.get_struct(tags::BWPS)? {
            Some(inner) => QosPingSiteInfo::from_heat2(inner)?,
            None => QosPingSiteInfo::default(),
        };
        let mut latency_ping_sites = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::LTPS)? {
            for (k, v) in entries {
                if let (Some(name), Heat2Value::Struct(site_s)) = (k.to_lossy_string(), v) {
                    latency_ping_sites.insert(name, QosPingSiteInfo::from_heat2(site_s)?);
                }
            }
        }
        Ok(Self {
            bandwidth_ping_site,
            num_probes: s.get_u16(tags::LNP)?.unwrap_or(0),
            latency_ping_sites,
            service_id: s.get_u32(tags::SVID)?.unwrap_or(0),
        })
    }
}

impl TdfMessage for NetworkQosData {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::DBPS, self.downstream_bps);
        s.insert_i32(tags::NATT, self.nat_type);
        s.insert_u32(tags::UBPS, self.upstream_bps);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            downstream_bps: s.get_u32(tags::DBPS)?.unwrap_or(0),
            nat_type: s.get_i32(tags::NATT)?.unwrap_or(0),
            upstream_bps: s.get_u32(tags::UBPS)?.unwrap_or(0),
        })
    }
}

impl TdfMessage for UserSettingsLoadRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::KEY, &self.key);
        s.insert_i64(tags::UID, self.user_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            key: s.get_string(tags::KEY)?.unwrap_or_default().to_owned(),
            user_id: s.get_i64(tags::UID)?.unwrap_or(0),
        })
    }
}

impl TdfMessage for UserSettingsSaveRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::DATA, &self.data);
        s.insert_string(tags::KEY, &self.key);
        s.insert_i64(tags::UID, self.user_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            data: s.get_string(tags::DATA)?.unwrap_or_default().to_owned(),
            key: s.get_string(tags::KEY)?.unwrap_or_default().to_owned(),
            user_id: s.get_i64(tags::UID)?.unwrap_or(0),
        })
    }
}

impl TdfMessage for UserSettingsResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::DATA, &self.data);
        s.insert_string(tags::KEY, &self.key);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            data: s.get_string(tags::DATA)?.unwrap_or_default().to_owned(),
            key: s.get_string(tags::KEY)?.unwrap_or_default().to_owned(),
        })
    }
}

// Blaze 2.11 schema-specific Util types.

/// Blaze 2.11 `Blaze::Util::ClientData` (`LANG: u32`, `TYPE: i32`; omits Blaze 3.x `IITO`/`SVCN`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientData {
    pub lang: u32,
    pub client_type: i32,
}

impl TdfMessage for ClientData {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::LANG, self.lang);
        s.insert_i32(tags::TYPE, self.client_type);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            lang: s.get_u32(tags::LANG)?.unwrap_or(0),
            client_type: s.get_i32(tags::TYPE)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::FetchClientConfigResponse` (`CONF: map<String, String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchClientConfigResponse {
    pub config: BTreeMap<String, String>,
}

impl TdfMessage for FetchClientConfigResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let entries: Vec<(Heat2Value, Heat2Value)> = self
            .config
            .iter()
            .map(|(k, v)| (Heat2Value::String(k.clone()), Heat2Value::String(v.clone())))
            .collect();
        s.insert_map(tags::CONF, entries);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut config = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::CONF)? {
            for (k, v) in entries {
                if let (Some(ks), Some(vs)) = (k.to_lossy_string(), v.to_lossy_string()) {
                    config.insert(ks, vs);
                }
            }
        }
        Ok(Self { config })
    }
}

/// Blaze 2.11 `Blaze::Util::PreAuthRequest` (`CDAT`, `CINF`, `FCCR`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreAuthRequest {
    pub client_data: ClientData,
    pub client_info: ClientInfo,
    pub fetch_client_config: FetchClientConfigRequest,
}

impl TdfMessage for PreAuthRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_struct(tags::CDAT, self.client_data.to_heat2());
        s.insert_struct(tags::CINF, self.client_info.to_heat2());
        s.insert_struct(tags::FCCR, self.fetch_client_config.to_heat2());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let client_data = match s.get_struct(tags::CDAT)? {
            Some(inner) => ClientData::from_heat2(inner)?,
            None => ClientData::default(),
        };
        let client_info = match s.get_struct(tags::CINF)? {
            Some(inner) => ClientInfo::from_heat2(inner)?,
            None => ClientInfo::default(),
        };
        let fetch_client_config = match s.get_struct(tags::FCCR)? {
            Some(inner) => FetchClientConfigRequest::from_heat2(inner)?,
            None => FetchClientConfigRequest::default(),
        };
        Ok(Self {
            client_data,
            client_info,
            fetch_client_config,
        })
    }
}

/// Blaze 2.11 `Blaze::Util::PreAuthResponse` (4-field schema: `CIDS`, `CONF`, `QOSS`, `SVER`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreAuthResponse {
    pub component_ids: Vec<u16>,
    pub config: FetchClientConfigResponse,
    pub qos_settings: QosConfigInfo,
    pub server_version: String,
}

impl Default for PreAuthResponse {
    fn default() -> Self {
        Self {
            component_ids: Vec::new(),
            config: FetchClientConfigResponse::default(),
            qos_settings: QosConfigInfo::empty(),
            server_version: String::new(),
        }
    }
}

impl TdfMessage for PreAuthResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let cids: Vec<Heat2Value> = self
            .component_ids
            .iter()
            .copied()
            .map(Heat2Value::UInt16)
            .collect();
        s.insert_list(tags::CIDS, cids);
        s.insert_struct(tags::CONF, self.config.to_heat2());
        s.insert_struct(tags::QOSS, self.qos_settings.to_heat2());
        s.insert_string(tags::SVER, &self.server_version);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut component_ids = Vec::new();
        if let Some(items) = s.get_list(tags::CIDS)? {
            for item in items {
                match item {
                    Heat2Value::UInt16(v) => component_ids.push(*v),
                    other => {
                        return Err(Heat2V2Error::TypeMismatch {
                            tag: "CIDS".to_owned(),
                            expected: "uint16",
                            actual: other.wire_type().name(),
                        });
                    }
                }
            }
        }
        let config = match s.get_struct(tags::CONF)? {
            Some(inner) => FetchClientConfigResponse::from_heat2(inner)?,
            None => FetchClientConfigResponse::default(),
        };
        let qos_settings = match s.get_struct(tags::QOSS)? {
            Some(inner) => QosConfigInfo::from_heat2(inner)?,
            None => QosConfigInfo::empty(),
        };
        Ok(Self {
            component_ids,
            config,
            qos_settings,
            server_version: s.get_string(tags::SVER)?.unwrap_or_default().to_owned(),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::PostAuthRequest` (`CMAC: String`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostAuthRequest {
    pub client_mac: String,
}

impl TdfMessage for PostAuthRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::CMAC, &self.client_mac);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            client_mac: s.get_string(tags::CMAC)?.unwrap_or_default().to_owned(),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::TelemetryServer` (10 fields; omits Blaze 3.x `SESS`/`STIM`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TelemetryServer {
    pub address: String,
    pub is_anonymous: bool,
    pub disable: String,
    pub filter: String,
    pub locale: u32,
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
            is_anonymous: false,
            disable: "AD,AF,AG".to_owned(),
            filter: "-UION/****".to_owned(),
            locale: 0x656E_5553,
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
        s.insert_bool(tags::ANON, self.is_anonymous);
        s.insert_string(tags::DISA, &self.disable);
        s.insert_string(tags::FILT, &self.filter);
        s.insert_u32(tags::LOC, self.locale);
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
            is_anonymous: s.get_bool(tags::ANON)?.unwrap_or(false),
            disable: s.get_string(tags::DISA)?.unwrap_or_default().to_owned(),
            filter: s.get_string(tags::FILT)?.unwrap_or_default().to_owned(),
            locale: s.get_u32(tags::LOC)?.unwrap_or(0),
            no_toggle_ok: s.get_string(tags::NOOK)?.unwrap_or_default().to_owned(),
            port: s.get_u32(tags::PORT)?.unwrap_or(0),
            send_delay: s.get_u32(tags::SDLY)?.unwrap_or(0),
            session_key: s.get_string(tags::SKEY)?.unwrap_or_default().to_owned(),
            send_percentage: s.get_u32(tags::SPCT)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::TickerServer` (`ADRS`, `PORT: u32`, `SKEY`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TickerServer {
    pub address: String,
    pub port: u32,
    pub session_key: String,
}

impl TickerServer {
    #[must_use]
    pub fn disabled() -> Self {
        Self::default()
    }
}

impl TdfMessage for TickerServer {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::ADRS, &self.address);
        s.insert_u32(tags::PORT, self.port);
        s.insert_string(tags::SKEY, &self.session_key);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            address: s.get_string(tags::ADRS)?.unwrap_or_default().to_owned(),
            port: s.get_u32(tags::PORT)?.unwrap_or(0),
            session_key: s.get_string(tags::SKEY)?.unwrap_or_default().to_owned(),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::PostAuthResponse` (`TELE`, `TICK`; omits Blaze 3.x `PSS`/`UROP`).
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

/// Blaze 2.11 `Blaze::Util::PingResponse` (`STIM: u32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PingResponse {
    pub server_time: u32,
}

impl TdfMessage for PingResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::STIM, self.server_time);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            server_time: s.get_u32(tags::STIM)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::UserSettingsLoadAllRequest` (`UID: i64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSettingsLoadAllRequest {
    pub user_id: i64,
}

impl TdfMessage for UserSettingsLoadAllRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i64(tags::UID, self.user_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            user_id: s.get_i64(tags::UID)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Util::UserSettingsLoadAllResponse` (`SMAP: map<String, String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSettingsLoadAllResponse {
    pub settings: BTreeMap<String, String>,
}

impl TdfMessage for UserSettingsLoadAllResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let entries: Vec<(Heat2Value, Heat2Value)> = self
            .settings
            .iter()
            .map(|(k, v)| (Heat2Value::String(k.clone()), Heat2Value::String(v.clone())))
            .collect();
        s.insert_map(tags::SMAP, entries);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut settings = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::SMAP)? {
            for (k, v) in entries {
                if let (Some(ks), Some(vs)) = (k.to_lossy_string(), v.to_lossy_string()) {
                    settings.insert(ks, vs);
                }
            }
        }
        Ok(Self { settings })
    }
}
