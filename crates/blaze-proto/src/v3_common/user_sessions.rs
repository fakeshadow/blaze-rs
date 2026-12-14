//! Blaze 3.15 `UserSessions` (`0x7802`) command IDs, notification IDs, error codes, and TDF builders.

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, WireType};

use super::util::NetworkQosData;

pub const CMD_FETCH_EXTENDED_DATA: u16 = 3;
pub const CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE: u16 = 5;
pub const CMD_UPDATE_HARDWARE_FLAGS: u16 = 8;
pub const CMD_LOOKUP_USER: u16 = 12;
pub const CMD_LOOKUP_USERS: u16 = 13;
pub const CMD_LOOKUP_USERS_BY_PREFIX: u16 = 14;
pub const CMD_UPDATE_NETWORK_INFO: u16 = 20;
pub const CMD_LOOKUP_USER_GEOIP_DATA: u16 = 23;
pub const CMD_OVERRIDE_USER_GEOIP_DATA: u16 = 24;
pub const CMD_UPDATE_USER_SESSION_CLIENT_DATA: u16 = 25;
pub const CMD_SET_USER_INFO_ATTRIBUTE: u16 = 26;
pub const CMD_RESET_USER_GEOIP_DATA: u16 = 27;
pub const CMD_LOOKUP_USER_SESSION_ID: u16 = 32;
pub const CMD_FETCH_LAST_LOCALE_USED_AND_AUTH_ERROR: u16 = 33;
pub const CMD_FETCH_USER_FIRST_LAST_AUTH_TIME: u16 = 34;
pub const CMD_RESUME_SESSION: u16 = 35;

/// All 16 standard Blaze 3.15 `UserSessions` (`0x7802`) RPC command IDs.
pub const ALL_US_COMMANDS: [u16; 16] = [
    CMD_FETCH_EXTENDED_DATA,
    CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE,
    CMD_UPDATE_HARDWARE_FLAGS,
    CMD_LOOKUP_USER,
    CMD_LOOKUP_USERS,
    CMD_LOOKUP_USERS_BY_PREFIX,
    CMD_UPDATE_NETWORK_INFO,
    CMD_LOOKUP_USER_GEOIP_DATA,
    CMD_OVERRIDE_USER_GEOIP_DATA,
    CMD_UPDATE_USER_SESSION_CLIENT_DATA,
    CMD_SET_USER_INFO_ATTRIBUTE,
    CMD_RESET_USER_GEOIP_DATA,
    CMD_LOOKUP_USER_SESSION_ID,
    CMD_FETCH_LAST_LOCALE_USED_AND_AUTH_ERROR,
    CMD_FETCH_USER_FIRST_LAST_AUTH_TIME,
    CMD_RESUME_SESSION,
];

pub fn us_command_name(id: u16) -> &'static str {
    match id {
        CMD_FETCH_EXTENDED_DATA => "fetchExtendedData",
        CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE => "updateExtendedDataAttribute",
        CMD_UPDATE_HARDWARE_FLAGS => "updateHardwareFlags",
        CMD_LOOKUP_USER => "lookupUser",
        CMD_LOOKUP_USERS => "lookupUsers",
        CMD_LOOKUP_USERS_BY_PREFIX => "lookupUsersByPrefix",
        CMD_UPDATE_NETWORK_INFO => "updateNetworkInfo",
        CMD_LOOKUP_USER_GEOIP_DATA => "lookupUserGeoIPData",
        CMD_OVERRIDE_USER_GEOIP_DATA => "overrideUserGeoIPData",
        CMD_UPDATE_USER_SESSION_CLIENT_DATA => "updateUserSessionClientData",
        CMD_SET_USER_INFO_ATTRIBUTE => "setUserInfoAttribute",
        CMD_RESET_USER_GEOIP_DATA => "resetUserGeoIPData",
        CMD_LOOKUP_USER_SESSION_ID => "lookupUserSessionId",
        CMD_FETCH_LAST_LOCALE_USED_AND_AUTH_ERROR => "fetchLastLocaleUsedAndAuthError",
        CMD_FETCH_USER_FIRST_LAST_AUTH_TIME => "fetchUserFirstLastAuthTime",
        CMD_RESUME_SESSION => "resumeSession",
        _ => "unknownUserSessionsCommand",
    }
}

pub const NOTIF_EXTENDED_DATA_UPDATE: u16 = 1;
pub const NOTIF_USER_ADDED: u16 = 2;
pub const NOTIF_USER_REMOVED: u16 = 3;
pub const NOTIF_DISCONNECTED: u16 = 4;
pub const NOTIF_USER_UPDATED: u16 = 5;

/// All 5 Blaze 3.15 `UserSessions` (`0x7802`) async notification IDs.
pub const ALL_US_NOTIFICATIONS: [u16; 5] = [
    NOTIF_EXTENDED_DATA_UPDATE,
    NOTIF_USER_ADDED,
    NOTIF_USER_REMOVED,
    NOTIF_DISCONNECTED,
    NOTIF_USER_UPDATED,
];

pub fn us_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_EXTENDED_DATA_UPDATE => "UserSessionExtendedDataUpdate",
        NOTIF_USER_ADDED => "UserAdded",
        NOTIF_USER_REMOVED => "UserRemoved",
        NOTIF_DISCONNECTED => "UserSessionDisconnected",
        NOTIF_USER_UPDATED => "UserUpdated",
        _ => "UnknownUserSessionsNotification",
    }
}

/// Exact decoded TDF class name for each `UserSessions` (`0x7802`) notification ID.
pub fn us_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_EXTENDED_DATA_UPDATE => "Blaze::UserSessionExtendedDataUpdate",
        NOTIF_USER_ADDED => "Blaze::NotifyUserAdded",
        NOTIF_USER_REMOVED => "Blaze::NotifyUserRemoved",
        NOTIF_DISCONNECTED => "Blaze::UserSessionDisconnectReason",
        NOTIF_USER_UPDATED => "Blaze::UserStatus",
        _ => "UnknownUserSessionsNotificationTdf",
    }
}

pub const ERR_USER_NOT_FOUND: u16 = 0x0001;
pub const ERR_USER_SESSION_NOT_FOUND: u16 = 0x0002;
pub const ERR_USER_DUPLICATE_SESSION: u16 = 0x0003;
pub const ERR_USER_NO_EXTENDED_DATA: u16 = 0x0004;
pub const ERR_USER_MAX_DATA_REACHED: u16 = 0x0005;
pub const ERR_USER_KEY_NOT_FOUND: u16 = 0x0006;
pub const ERR_USER_INVALID_SESSION_INSTANCE: u16 = 0x0007;
pub const ERR_USER_INVALID_PARAM: u16 = 0x0008;
pub const ERR_USER_MINIMUM_CHARACTERS: u16 = 0x0009;
pub const ERR_ACCESS_GROUP_INVALID_GROUP: u16 = 0x000A;
pub const ERR_ACCESS_GROUP_DEFAULT_GROUP: u16 = 0x000B;
pub const ERR_ACCESS_GROUP_NOT_CURRENT_GROUP: u16 = 0x000C;
pub const ERR_ACCESS_GROUP_CURRENT_GROUP: u16 = 0x000D;
pub const ERR_ACCESS_GROUP_NO_GROUP_FOUND: u16 = 0x000E;
pub const ERR_GEOIP_INCOMPLETE_PARAMETERS: u16 = 0x000F;
pub const ERR_GEOIP_UNABLE_TO_RESOLVE: u16 = 0x0010;
pub const ERR_ENTITY_TYPE_NOT_FOUND: u16 = 0x0011;
pub const ERR_ENTITY_NOT_FOUND: u16 = 0x0012;
pub const ERR_NOT_SUPPORTED: u16 = 0x0013;
pub const ERR_USER_EXISTS: u16 = 0x0014;
pub const ERR_USER_RESUMABLE_SESSION_CONNECTION_INVALID: u16 = 0x0015;
pub const ERR_USER_RESUMABLE_SESSION_NOT_FOUND: u16 = 0x0016;

/// All 22 Blaze 3.15 `UserSessions` (`0x7802`) component error codes.
pub const ALL_US_ERRORS: [u16; 22] = [
    ERR_USER_NOT_FOUND,
    ERR_USER_SESSION_NOT_FOUND,
    ERR_USER_DUPLICATE_SESSION,
    ERR_USER_NO_EXTENDED_DATA,
    ERR_USER_MAX_DATA_REACHED,
    ERR_USER_KEY_NOT_FOUND,
    ERR_USER_INVALID_SESSION_INSTANCE,
    ERR_USER_INVALID_PARAM,
    ERR_USER_MINIMUM_CHARACTERS,
    ERR_ACCESS_GROUP_INVALID_GROUP,
    ERR_ACCESS_GROUP_DEFAULT_GROUP,
    ERR_ACCESS_GROUP_NOT_CURRENT_GROUP,
    ERR_ACCESS_GROUP_CURRENT_GROUP,
    ERR_ACCESS_GROUP_NO_GROUP_FOUND,
    ERR_GEOIP_INCOMPLETE_PARAMETERS,
    ERR_GEOIP_UNABLE_TO_RESOLVE,
    ERR_ENTITY_TYPE_NOT_FOUND,
    ERR_ENTITY_NOT_FOUND,
    ERR_NOT_SUPPORTED,
    ERR_USER_EXISTS,
    ERR_USER_RESUMABLE_SESSION_CONNECTION_INVALID,
    ERR_USER_RESUMABLE_SESSION_NOT_FOUND,
];

pub fn us_error_name(err: u16) -> &'static str {
    match err {
        ERR_USER_NOT_FOUND => "USER_ERR_USER_NOT_FOUND",
        ERR_USER_SESSION_NOT_FOUND => "USER_ERR_SESSION_NOT_FOUND",
        ERR_USER_DUPLICATE_SESSION => "USER_ERR_DUPLICATE_SESSION",
        ERR_USER_NO_EXTENDED_DATA => "USER_ERR_NO_EXTENDED_DATA",
        ERR_USER_MAX_DATA_REACHED => "USER_ERR_MAX_DATA_REACHED",
        ERR_USER_KEY_NOT_FOUND => "USER_ERR_KEY_NOT_FOUND",
        ERR_USER_INVALID_SESSION_INSTANCE => "USER_ERR_INVALID_SESSION_INSTANCE",
        ERR_USER_INVALID_PARAM => "USER_ERR_INVALID_PARAM",
        ERR_USER_MINIMUM_CHARACTERS => "USER_ERR_MINIMUM_CHARACTERS",
        ERR_ACCESS_GROUP_INVALID_GROUP => "ACCESS_GROUP_ERR_INVALID_GROUP",
        ERR_ACCESS_GROUP_DEFAULT_GROUP => "ACCESS_GROUP_ERR_DEFAULT_GROUP",
        ERR_ACCESS_GROUP_NOT_CURRENT_GROUP => "ACCESS_GROUP_ERR_NOT_CURRENT_GROUP",
        ERR_ACCESS_GROUP_CURRENT_GROUP => "ACCESS_GROUP_ERR_CURRENT_GROUP",
        ERR_ACCESS_GROUP_NO_GROUP_FOUND => "ACCESS_GROUP_ERR_NO_GROUP_FOUND",
        ERR_GEOIP_INCOMPLETE_PARAMETERS => "GEOIP_INCOMPLETE_PARAMETERS",
        ERR_GEOIP_UNABLE_TO_RESOLVE => "GEOIP_UNABLE_TO_RESOLVE",
        ERR_ENTITY_TYPE_NOT_FOUND => "ERR_ENTITY_TYPE_NOT_FOUND",
        ERR_ENTITY_NOT_FOUND => "ERR_ENTITY_NOT_FOUND",
        ERR_NOT_SUPPORTED => "ERR_NOT_SUPPORTED",
        ERR_USER_EXISTS => "USER_ERR_EXISTS",
        ERR_USER_RESUMABLE_SESSION_CONNECTION_INVALID => {
            "USER_ERR_RESUMABLE_SESSION_CONNECTION_INVALID"
        }
        ERR_USER_RESUMABLE_SESSION_NOT_FOUND => "USER_ERR_RESUMABLE_SESSION_NOT_FOUND",
        _ => "USER_ERR_UNKNOWN",
    }
}

/// `Blaze::UserIdentification` (`AID`, `ALOC`, `EXBB`, `EXID`, `ID`, `NAME[256]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserIdentification {
    pub account_id: i64,
    pub account_locale: u32,
    pub external_blob: Vec<u8>,
    pub external_id: u64,
    pub blaze_id: i64,
    pub name: String,
}

impl UserIdentification {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            account_id: fields.get_i64("AID").unwrap_or(0),
            account_locale: fields.get_u32("ALOC").unwrap_or(0),
            external_blob: fields.get_blob("EXBB").unwrap_or(&[]).to_vec(),
            external_id: fields.get_u64("EXID").unwrap_or(0),
            blaze_id: fields.get_i64("ID").unwrap_or(0),
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("AID", self.account_id)
            .with_u32("ALOC", self.account_locale)
            .with_blob("EXBB", self.external_blob.clone())
            .with_u64("EXID", self.external_id)
            .with_i64("ID", self.blaze_id)
            .with_str_capped("NAME", &self.name, 256)
    }
}

/// Build `Blaze::UserIdentification` (`AID`, `ALOC`, `EXBB`, `EXID`, `ID`, `NAME`),
/// setting `EXID` equal to `account_id as u64`.
pub fn build_user_identification(
    blaze_id: i64,
    account_id: i64,
    persona_name: &str,
    locale: u32,
    external_blob: &[u8],
) -> TdfStruct {
    build_user_identification_with_ext_id(
        blaze_id,
        account_id,
        account_id as u64,
        persona_name,
        locale,
        external_blob,
    )
}

/// Build `Blaze::UserIdentification` (`AID`, `ALOC`, `EXBB`, `EXID`, `ID`, `NAME`) with a distinct
/// 64-bit `external_id` (`EXID`, e.g., raw PSN AccountId) separate from `blaze_id` and `account_id`.
pub fn build_user_identification_with_ext_id(
    blaze_id: i64,
    account_id: i64,
    external_id: u64,
    persona_name: &str,
    locale: u32,
    external_blob: &[u8],
) -> TdfStruct {
    TdfStruct::new()
        .with_i64("AID", account_id)
        .with_u32("ALOC", locale)
        .with_blob("EXBB", external_blob.to_vec())
        .with_u64("EXID", external_id)
        .with_i64("ID", blaze_id)
        .with_str_capped("NAME", persona_name, 256)
}

/// Blaze 3.x `Blaze::IpAddress` (`IP: u32`, `PORT: u16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpAddress {
    pub ip: Ipv4Addr,
    pub port: u16,
}

impl Default for IpAddress {
    fn default() -> Self {
        Self {
            ip: Ipv4Addr::UNSPECIFIED,
            port: 0,
        }
    }
}

impl IpAddress {
    pub const fn new(ip: Ipv4Addr, port: u16) -> Self {
        Self { ip, port }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            ip: Ipv4Addr::from(fields.get_u32("IP").unwrap_or(0)),
            port: fields.get_u16("PORT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("IP", u32::from(self.ip))
            .with_u16("PORT", self.port)
    }

    /// Encode as `Blaze::NetworkAddress` union member `3` (`IpAddress`).
    pub fn encode_network_address(self) -> TdfValue {
        TdfValue::union_struct(3, self.encode_tdf())
    }

    /// Decode from a `Blaze::NetworkAddress` union (`member = 3`).
    pub fn decode_network_address(val: &TdfValue) -> Option<Self> {
        let (3, Some(TdfValue::Struct(s))) = val.as_union()? else {
            return None;
        };
        Some(Self::parse(s))
    }
}

/// Blaze 3.x `Blaze::IpPairAddress` (`EXIP: IpAddress`, `INIP: IpAddress`) supporting distinct
/// observed external (`EXIP`) and client LAN (`INIP`) endpoints for NAT-aware console titles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpPairAddress {
    pub ex_ip: Ipv4Addr,
    pub ex_port: u16,
    pub in_ip: Ipv4Addr,
    pub in_port: u16,
}

impl Default for IpPairAddress {
    fn default() -> Self {
        Self {
            ex_ip: Ipv4Addr::UNSPECIFIED,
            ex_port: 0,
            in_ip: Ipv4Addr::UNSPECIFIED,
            in_port: 0,
        }
    }
}

impl IpPairAddress {
    pub const fn new(ex_ip: Ipv4Addr, ex_port: u16, in_ip: Ipv4Addr, in_port: u16) -> Self {
        Self {
            ex_ip,
            ex_port,
            in_ip,
            in_port,
        }
    }

    /// Construct a symmetric `IpPairAddress` with `EXIP == INIP`.
    pub const fn symmetric(ip: Ipv4Addr, port: u16) -> Self {
        Self {
            ex_ip: ip,
            ex_port: port,
            in_ip: ip,
            in_port: port,
        }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let ex = fields
            .get_struct("EXIP")
            .map(IpAddress::parse)
            .unwrap_or_default();
        let inn = fields
            .get_struct("INIP")
            .map(IpAddress::parse)
            .unwrap_or_default();
        Self {
            ex_ip: ex.ip,
            ex_port: ex.port,
            in_ip: inn.ip,
            in_port: inn.port,
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_struct(
                "EXIP",
                IpAddress::new(self.ex_ip, self.ex_port).encode_tdf(),
            )
            .with_struct(
                "INIP",
                IpAddress::new(self.in_ip, self.in_port).encode_tdf(),
            )
    }

    /// Encode as `Blaze::NetworkAddress` union member `2` (`IpPairAddress`).
    pub fn encode_network_address(self) -> TdfValue {
        TdfValue::union_struct(2, self.encode_tdf())
    }

    /// Decode from a `Blaze::NetworkAddress` union (`member = 2`).
    pub fn decode_network_address(val: &TdfValue) -> Option<Self> {
        let (2, Some(TdfValue::Struct(s))) = val.as_union()? else {
            return None;
        };
        Some(Self::parse(s))
    }
}

/// Encode `Blaze::NetworkAddress` union member `2` (`IpPairAddress`) with distinct external
/// (`EXIP`) and internal (`INIP`) IPv4 endpoints.
pub fn encode_ip_pair_network_address_distinct(
    ex_ip: Ipv4Addr,
    ex_port: u16,
    in_ip: Ipv4Addr,
    in_port: u16,
) -> TdfValue {
    IpPairAddress::new(ex_ip, ex_port, in_ip, in_port).encode_network_address()
}

/// Decode `Blaze::NetworkAddress` union member `2` (`IpPairAddress`).
pub fn decode_ip_pair_network_address(val: &TdfValue) -> Option<IpPairAddress> {
    IpPairAddress::decode_network_address(val)
}

/// Decode `Blaze::NetworkAddress` union member `3` (`IpAddress`).
pub fn decode_ip_network_address(val: &TdfValue) -> Option<IpAddress> {
    IpAddress::decode_network_address(val)
}

/// Complete 11-member `Blaze::UserSessionExtendedData`.
#[derive(Debug, Clone)]
pub struct UserSessionExtendedData {
    pub address: TdfValue,
    pub best_ping_site: String,
    pub client_attributes: BTreeMap<u32, i64>,
    pub country: String,
    pub custom_data: Option<(u32, TdfStruct)>,
    pub data_map: BTreeMap<u32, i64>,
    pub hardware_flags: u32,
    pub ping_site_latencies: Vec<i32>,
    pub qos_data: NetworkQosData,
    pub user_info_attribute: u64,
    pub blaze_object_ids: Vec<(u16, u16, i64)>,
}

impl Default for UserSessionExtendedData {
    fn default() -> Self {
        Self {
            address: TdfValue::unset_union(),
            best_ping_site: String::new(),
            client_attributes: BTreeMap::new(),
            country: String::new(),
            custom_data: None,
            data_map: BTreeMap::new(),
            hardware_flags: 0,
            ping_site_latencies: Vec::new(),
            qos_data: NetworkQosData {
                downstream_bps: 0,
                nat_type: 4,
                upstream_bps: 0,
            },
            user_info_attribute: 0,
            blaze_object_ids: Vec::new(),
        }
    }
}

impl UserSessionExtendedData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let cmap = TdfValue::Map {
            key_type: WireType::Integer,
            val_type: WireType::Integer,
            entries: self
                .client_attributes
                .iter()
                .map(|(&k, &v)| (TdfValue::Int(i64::from(k)), TdfValue::Int(v)))
                .collect(),
        };
        let dmap = TdfValue::Map {
            key_type: WireType::Integer,
            val_type: WireType::Integer,
            entries: self
                .data_map
                .iter()
                .map(|(&k, &v)| (TdfValue::Int(i64::from(k)), TdfValue::Int(v)))
                .collect(),
        };
        let ulst: Vec<TdfValue> = self
            .blaze_object_ids
            .iter()
            .map(|&(comp, etype, eid)| TdfValue::ObjectId {
                component: comp,
                entity_type: etype,
                entity_id: eid,
            })
            .collect();

        let mut s = TdfStruct::new()
            .with("ADDR", self.address.clone())
            .with_str_capped("BPS", &self.best_ping_site, 64)
            .with("CMAP", cmap)
            .with_str_capped("CTY", &self.country, 4)
            .with("DMAP", dmap)
            .with_u32("HWFG", self.hardware_flags)
            .with_i64_list(
                "PSLM",
                self.ping_site_latencies.iter().map(|&v| i64::from(v)),
            )
            .with_struct("QDAT", self.qos_data.encode_tdf())
            .with_u64("UATT", self.user_info_attribute)
            .with_list("ULST", WireType::ObjectId, ulst);

        if let Some((tdf_id, body)) = &self.custom_data {
            s = s.with_var_tdf("CVAR", *tdf_id, Some(body.clone()));
        } else {
            s = s.with_var_tdf("CVAR", 0, None);
        }
        s
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let mut out = Self::default();
        if let Some(addr) = fields.get("ADDR") {
            out.address = addr.clone();
        }
        out.best_ping_site = fields.get_str("BPS").unwrap_or("").to_owned();
        if let Some(entries) = fields.get_map("CMAP") {
            for (k, v) in entries {
                if let (Some(ki), Some(vi)) = (k.as_i64(), v.as_i64()) {
                    out.client_attributes.insert(ki as u32, vi);
                }
            }
        }
        out.country = fields.get_str("CTY").unwrap_or("").to_owned();
        if let Some((tdf_id, sub)) = fields.get_var_tdf("CVAR") {
            out.custom_data = Some((tdf_id, sub.clone()));
        }
        if let Some(entries) = fields.get_map("DMAP") {
            for (k, v) in entries {
                if let (Some(ki), Some(vi)) = (k.as_i64(), v.as_i64()) {
                    out.data_map.insert(ki as u32, vi);
                }
            }
        }
        out.hardware_flags = fields.get_u32("HWFG").unwrap_or(0);
        out.ping_site_latencies = fields
            .get_i64_list("PSLM")
            .into_iter()
            .map(|v| v as i32)
            .collect();
        if let Some(qdat) = fields.get_struct("QDAT") {
            out.qos_data = NetworkQosData::parse(qdat);
        }
        out.user_info_attribute = fields.get_u64("UATT").unwrap_or(0);
        if let Some(list) = fields.get_list("ULST") {
            out.blaze_object_ids = list.iter().filter_map(TdfValue::as_object_id).collect();
        }
        out
    }
}

/// Build `Blaze::UserSessionExtendedData` (`ADDR`, `BPS`, `CTY`, `HWFG`, `QDAT`, `UATT`, `ULST`).
pub fn build_extended_data(
    network_addr: &TdfValue,
    best_ping_site: &str,
    country: &str,
    hardware_flags: u32,
    ulst: &[(u16, u16, i64)],
) -> TdfStruct {
    let qdat = TdfStruct::new()
        .with_u32("DBPS", 0)
        .with_i32("NATT", 4)
        .with_u32("UBPS", 0);
    let ulst_items: Vec<TdfValue> = ulst
        .iter()
        .map(|&(comp, etype, eid)| TdfValue::ObjectId {
            component: comp,
            entity_type: etype,
            entity_id: eid,
        })
        .collect();

    TdfStruct::new()
        .with("ADDR", network_addr.clone())
        .with_str_capped("BPS", best_ping_site, 64)
        .with_str_capped("CTY", country, 4)
        .with_u32("HWFG", hardware_flags)
        .with_struct("QDAT", qdat)
        .with_u64("UATT", 0)
        .with_list("ULST", WireType::ObjectId, ulst_items)
}

/// Build `Blaze::UserData` (`EDAT`, `FLGS`, `USER`).
pub fn build_user_data(
    user_ident: TdfStruct,
    extended_data: TdfStruct,
    is_online: bool,
) -> TdfStruct {
    build_user_data_with_flags(user_ident, extended_data, u32::from(is_online))
}

/// Build `Blaze::UserData` (`EDAT`, `FLGS: u32 bitfield`, `USER`).
pub fn build_user_data_with_flags(
    user_ident: TdfStruct,
    extended_data: TdfStruct,
    flags: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_struct("EDAT", extended_data)
        .with_u32("FLGS", flags)
        .with_struct("USER", user_ident)
}

/// Build `Blaze::UserDataResponse` (`ULST: list<UserData>`).
pub fn build_user_data_response(users: Vec<TdfStruct>) -> TdfStruct {
    TdfStruct::new().with_list(
        "ULST",
        WireType::Struct,
        users.into_iter().map(TdfValue::Struct).collect(),
    )
}

/// `Blaze::NetworkInfo` (`ADDR`, `NLMP: map<String, i32>`, `NQOS`).
#[derive(Debug, Clone)]
pub struct NetworkInfo {
    pub address: TdfValue,
    pub ping_site_latencies: BTreeMap<String, i32>,
    pub qos_data: NetworkQosData,
}

impl Default for NetworkInfo {
    fn default() -> Self {
        Self {
            address: TdfValue::unset_union(),
            ping_site_latencies: BTreeMap::new(),
            qos_data: NetworkQosData::default(),
        }
    }
}

impl NetworkInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut nlmp = BTreeMap::new();
        if let Some(entries) = fields.get_map("NLMP") {
            for (k, v) in entries {
                if let (Some(site), Some(ms)) = (k.as_str(), v.as_i64()) {
                    nlmp.insert(site.to_owned(), ms as i32);
                }
            }
        }
        Self {
            address: fields
                .get("ADDR")
                .cloned()
                .unwrap_or_else(TdfValue::unset_union),
            ping_site_latencies: nlmp,
            qos_data: fields
                .get_struct("NQOS")
                .map(NetworkQosData::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let nlmp = TdfValue::Map {
            key_type: WireType::String,
            val_type: WireType::Integer,
            entries: self
                .ping_site_latencies
                .iter()
                .map(|(k, &v)| (TdfValue::String(k.clone()), TdfValue::Int(i64::from(v))))
                .collect(),
        };
        TdfStruct::new()
            .with("ADDR", self.address.clone())
            .with("NLMP", nlmp)
            .with_struct("NQOS", self.qos_data.encode_tdf())
    }
}

/// `Blaze::LookupUsersRequest` (`LTYP: i32`, `ULST: list<UserIdentification>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookupUsersRequest {
    pub lookup_type: i32,
    pub users: Vec<UserIdentification>,
}

impl LookupUsersRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let users = fields
            .get_list("ULST")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(UserIdentification::parse)
            .collect();
        Self {
            lookup_type: fields.get_i32("LTYP").unwrap_or(0),
            users,
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i32("LTYP", self.lookup_type)
            .with_list(
                "ULST",
                WireType::Struct,
                self.users
                    .iter()
                    .map(|u| TdfValue::Struct(u.encode_tdf()))
                    .collect(),
            )
    }
}

/// `Blaze::ResumeSessionRequest` (`SKEY[64]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResumeSessionRequest {
    pub session_key: String,
}

impl ResumeSessionRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            session_key: fields.get_str("SKEY").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_capped("SKEY", &self.session_key, 64)
    }
}

/// `Blaze::FetchExtendedDataRequest` (`0x7802:3`: `BUID: i64`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FetchExtendedDataRequest {
    pub blaze_id: i64,
}

impl FetchExtendedDataRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new().with_i64("BUID", self.blaze_id)
    }
}

/// Blaze 3.9–3.15 `Blaze::UpdateExtendedDataAttributeRequest`
/// (`0x7802:5`: `ATID: u32`, `OPER: i32`, `VALU: i64`).
///
/// Note: Blaze 3.19 replaced these wire tags with `FLGS`, `KEY`, `VALU`
/// (see [`crate::v3_19::user_sessions::UpdateExtendedDataAttributeRequest`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateExtendedDataAttributeRequest {
    pub attribute_id: u32,
    pub operation: i32,
    pub value: i64,
}

impl UpdateExtendedDataAttributeRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            attribute_id: fields.get_u32("ATID").unwrap_or(0),
            operation: fields.get_i32("OPER").unwrap_or(0),
            value: fields.get_i64("VALU").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("ATID", self.attribute_id)
            .with_i32("OPER", self.operation)
            .with_i64("VALU", self.value)
    }
}

/// `Blaze::UpdateHardwareFlagsRequest` (`HWFG: u32 bitfield`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateHardwareFlagsRequest {
    pub hardware_flags: u32,
}

impl UpdateHardwareFlagsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            hardware_flags: fields.get_u32("HWFG").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new().with_u32("HWFG", self.hardware_flags)
    }
}

/// Build `Blaze::UserSessionExtendedDataUpdate` (`0x7802:1`, fields `DATA`, `USID`).
pub fn build_notify_extended_data_update(blaze_id: i64, extended_data: TdfStruct) -> TdfStruct {
    TdfStruct::new()
        .with_struct("DATA", extended_data)
        .with_i64("USID", blaze_id)
}

/// Build `Blaze::NotifyUserAdded` (`0x7802:2`, fields `DATA`, `USER`).
pub fn build_notify_user_added(user_ident: TdfStruct, extended_data: TdfStruct) -> TdfStruct {
    TdfStruct::new()
        .with_struct("DATA", extended_data)
        .with_struct("USER", user_ident)
}

/// Build `Blaze::NotifyUserRemoved` (`0x7802:3`, field `BUID`).
pub fn build_notify_user_removed(blaze_id: i64) -> TdfStruct {
    TdfStruct::new().with_i64("BUID", blaze_id)
}

/// Build `Blaze::UserSessionDisconnectReason` (`0x7802:4`, field `SDR`).
pub fn build_notify_user_disconnected(reason: i32) -> TdfStruct {
    TdfStruct::new().with_i32("SDR", reason)
}

/// Build `Blaze::UserStatus` (`0x7802:5`, fields `FLGS`, `ID`).
pub fn build_notify_user_updated(blaze_id: i64, flags: u32) -> TdfStruct {
    TdfStruct::new()
        .with_u32("FLGS", flags)
        .with_i64("ID", blaze_id)
}

/// Sony PS3 `SceNpId` binary size in bytes (`SceNpOnlineId` 20B + `opt[8]` + `reserved[8]`).
pub const SCE_NP_ID_SIZE: usize = 36;
/// Maximum ASCII length of a PS3 PSN Online ID inside `SceNpOnlineId.data[16]`.
pub const SCE_NP_ONLINE_ID_MAX_LEN: usize = 16;

/// Encode a PSN Online ID into a 36-byte Sony `SceNpId` blob for `UserIdentification.EXBB`.
///
/// Layout: `handle.data[16]`, `handle.term` (`0x00`), `handle.dummy[3]`, `opt[8]`, `reserved[8]`.
#[must_use]
pub fn encode_sce_np_id(online_id: &str) -> Vec<u8> {
    let mut buf = vec![0u8; SCE_NP_ID_SIZE];
    let bytes = online_id.as_bytes();
    let copy_len = bytes.len().min(SCE_NP_ONLINE_ID_MAX_LEN);
    buf[..copy_len].copy_from_slice(&bytes[..copy_len]);
    buf
}

/// Extract the PSN Online ID handle from a PS3 `SceNpId` / `SceNpOnlineId` `EXBB` blob.
///
/// Returns `None` if the blob is empty, missing its NUL terminator after 16 bytes, or contains
/// non-printable / invalid UTF-8 bytes in the handle field.
#[must_use]
pub fn decode_sce_np_id_online_id(blob: &[u8]) -> Option<String> {
    if blob.is_empty() {
        return None;
    }
    let scan_len = blob.len().min(SCE_NP_ONLINE_ID_MAX_LEN);
    let nul_pos = blob[..scan_len]
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(scan_len);
    if nul_pos == 0 {
        return None;
    }
    if nul_pos == SCE_NP_ONLINE_ID_MAX_LEN
        && blob.len() > SCE_NP_ONLINE_ID_MAX_LEN
        && blob[SCE_NP_ONLINE_ID_MAX_LEN] != 0
    {
        return None;
    }
    let handle = std::str::from_utf8(&blob[..nul_pos]).ok()?.trim();
    if handle.is_empty() || !handle.bytes().all(|b| b.is_ascii_graphic()) {
        return None;
    }
    Some(handle.to_owned())
}
