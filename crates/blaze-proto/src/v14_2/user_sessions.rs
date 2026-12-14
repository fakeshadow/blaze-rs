//! Blaze 14.2 `UserSessions` (`0x7802`) command IDs, notification IDs, and TDF codecs.
//!
//! Covers all 25 standard Blaze 14.2 `UserSessions` commands and all 7 async notifications
//! (plus `CMD_RESUME_SESSION = 35` and `NOTIF_DISCONNECTED = 4` for cross-version compatibility).

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, WireType};
use crate::v14_2::component;

pub const CMD_FETCH_EXTENDED_DATA: u16 = 3;
pub const CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE: u16 = 5;
pub const CMD_UPDATE_HARDWARE_FLAGS: u16 = 8;
pub const CMD_LOOKUP_USER: u16 = 12;
pub const CMD_LOOKUP_USERS: u16 = 13;
pub const CMD_LOOKUP_USERS_BY_PREFIX: u16 = 14;
pub const CMD_LOOKUP_USERS_IDENTIFICATION: u16 = 15;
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
pub const CMD_SET_USER_GEO_OPT_IN: u16 = 37;
pub const CMD_ENABLE_USER_AUDIT_LOGGING: u16 = 41;
pub const CMD_DISABLE_USER_AUDIT_LOGGING: u16 = 42;
pub const CMD_GET_UNIQUE_DEVICE_ID: u16 = 45;
pub const CMD_LOOKUP_USERS_BY_PREFIX_MULTI_NAMESPACE: u16 = 47;
pub const CMD_LOOKUP_USERS_BY_PERSONA_NAME_MULTI_NAMESPACE: u16 = 48;
pub const CMD_LOOKUP_USERS_BY_PERSONA_NAMES_MULTI_NAMESPACE: u16 = 49;
pub const CMD_LOOKUP_USERS_BY_PERSONA_NAMES: u16 = 50;
pub const CMD_FORCE_OWN_SESSION_LOGOUT: u16 = 54;

/// All 25 standard Blaze 14.2 `UserSessions` (`0x7802`) command IDs.
pub const ALL_US_COMMANDS: [u16; 25] = [
    CMD_FETCH_EXTENDED_DATA,
    CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE,
    CMD_UPDATE_HARDWARE_FLAGS,
    CMD_LOOKUP_USER,
    CMD_LOOKUP_USERS,
    CMD_LOOKUP_USERS_BY_PREFIX,
    CMD_LOOKUP_USERS_IDENTIFICATION,
    CMD_UPDATE_NETWORK_INFO,
    CMD_LOOKUP_USER_GEOIP_DATA,
    CMD_OVERRIDE_USER_GEOIP_DATA,
    CMD_UPDATE_USER_SESSION_CLIENT_DATA,
    CMD_SET_USER_INFO_ATTRIBUTE,
    CMD_RESET_USER_GEOIP_DATA,
    CMD_LOOKUP_USER_SESSION_ID,
    CMD_FETCH_LAST_LOCALE_USED_AND_AUTH_ERROR,
    CMD_FETCH_USER_FIRST_LAST_AUTH_TIME,
    CMD_SET_USER_GEO_OPT_IN,
    CMD_ENABLE_USER_AUDIT_LOGGING,
    CMD_DISABLE_USER_AUDIT_LOGGING,
    CMD_GET_UNIQUE_DEVICE_ID,
    CMD_LOOKUP_USERS_BY_PREFIX_MULTI_NAMESPACE,
    CMD_LOOKUP_USERS_BY_PERSONA_NAME_MULTI_NAMESPACE,
    CMD_LOOKUP_USERS_BY_PERSONA_NAMES_MULTI_NAMESPACE,
    CMD_LOOKUP_USERS_BY_PERSONA_NAMES,
    CMD_FORCE_OWN_SESSION_LOGOUT,
];

pub const NOTIF_EXTENDED_DATA_UPDATE: u16 = 1;
pub const NOTIF_USER_ADDED: u16 = 2;
pub const NOTIF_USER_REMOVED: u16 = 3;
pub const NOTIF_DISCONNECTED: u16 = 4;
pub const NOTIF_USER_UPDATED: u16 = 5;
pub const NOTIF_USER_AUTHENTICATED: u16 = 8;
pub const NOTIF_USER_UNAUTHENTICATED: u16 = 9;
pub const NOTIF_SERVER_DRAINING: u16 = 12;

/// All 7 standard Blaze 14.2 `UserSessions` (`0x7802`) async notification IDs.
pub const ALL_US_NOTIFICATIONS: [u16; 7] = [
    NOTIF_EXTENDED_DATA_UPDATE,
    NOTIF_USER_ADDED,
    NOTIF_USER_REMOVED,
    NOTIF_USER_UPDATED,
    NOTIF_USER_AUTHENTICATED,
    NOTIF_USER_UNAUTHENTICATED,
    NOTIF_SERVER_DRAINING,
];

pub fn us_command_name(id: u16) -> &'static str {
    match id {
        CMD_FETCH_EXTENDED_DATA => "fetchExtendedData",
        CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE => "updateExtendedDataAttribute",
        CMD_UPDATE_HARDWARE_FLAGS => "updateHardwareFlags",
        CMD_LOOKUP_USER => "lookupUser",
        CMD_LOOKUP_USERS => "lookupUsers",
        CMD_LOOKUP_USERS_BY_PREFIX => "lookupUsersByPrefix",
        CMD_LOOKUP_USERS_IDENTIFICATION => "lookupUsersIdentification",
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
        CMD_SET_USER_GEO_OPT_IN => "setUserGeoOptIn",
        CMD_ENABLE_USER_AUDIT_LOGGING => "enableUserAuditLogging",
        CMD_DISABLE_USER_AUDIT_LOGGING => "disableUserAuditLogging",
        CMD_GET_UNIQUE_DEVICE_ID => "getUniqueDeviceId",
        CMD_LOOKUP_USERS_BY_PREFIX_MULTI_NAMESPACE => "lookupUsersByPrefixMultiNamespace",
        CMD_LOOKUP_USERS_BY_PERSONA_NAME_MULTI_NAMESPACE => {
            "lookupUsersByPersonaNameMultiNamespace"
        }
        CMD_LOOKUP_USERS_BY_PERSONA_NAMES_MULTI_NAMESPACE => {
            "lookupUsersByPersonaNamesMultiNamespace"
        }
        CMD_LOOKUP_USERS_BY_PERSONA_NAMES => "lookupUsersByPersonaNames",
        CMD_FORCE_OWN_SESSION_LOGOUT => "forceOwnSessionLogout",
        _ => "unknownUserSessionsCommand",
    }
}

pub fn us_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_EXTENDED_DATA_UPDATE => "UserSessionExtendedDataUpdate",
        NOTIF_USER_ADDED => "UserAdded",
        NOTIF_USER_REMOVED => "UserRemoved",
        NOTIF_DISCONNECTED => "UserSessionDisconnected",
        NOTIF_USER_UPDATED => "UserUpdated",
        NOTIF_USER_AUTHENTICATED => "UserAuthenticated",
        NOTIF_USER_UNAUTHENTICATED => "UserUnauthenticated",
        NOTIF_SERVER_DRAINING => "ServerDraining",
        _ => "UnknownUserSessionsNotification",
    }
}

/// Blaze 14 `ClientPlatformType` values (`i64` convenience constants).
pub const PLATFORM_XBL2: i64 = 1;
pub const PLATFORM_PS3: i64 = 2;
pub const PLATFORM_WII: i64 = 3;
pub const PLATFORM_PC: i64 = 4;
pub const PLATFORM_XONE: i64 = 10;
pub const PLATFORM_PS4: i64 = 11;

/// Owned `Blaze::UserIdentification` (9 fields: `AID`, `ALOC`, `EXBB`, `EXID`, `ID`, `NAME`,
/// `NASP`, `ORIG`, `PIDI`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserIdentification {
    pub account_id: i64,
    pub account_locale: u32,
    pub external_blob: Vec<u8>,
    pub external_id: u64,
    pub blaze_id: i64,
    pub name: String,
    pub persona_namespace: String,
    pub origin_persona_id: u64,
    pub pid_id: i64,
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
            persona_namespace: fields.get_str("NASP").unwrap_or("").to_owned(),
            origin_persona_id: fields.get_u64("ORIG").unwrap_or(0),
            pid_id: fields.get_i64("PIDI").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("AID", self.account_id)
            .with_u32("ALOC", self.account_locale)
            .with_blob("EXBB", self.external_blob.clone())
            .with_u64("EXID", self.external_id)
            .with_i64("ID", self.blaze_id)
            .with_str("NAME", &self.name)
            .with_str("NASP", &self.persona_namespace)
            .with_u64("ORIG", self.origin_persona_id)
            .with_i64("PIDI", self.pid_id)
    }
}

/// Owned `Blaze::IpAddress` (`IP`, `MACI`, `PORT`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IpAddress {
    pub ip: u32,
    pub mac_address: u64,
    pub port: u16,
}

impl IpAddress {
    pub fn from_ipv4(ip: Ipv4Addr, port: u16, mac_address: u64) -> Self {
        Self {
            ip: u32::from(ip),
            mac_address,
            port,
        }
    }

    pub fn ipv4(&self) -> Ipv4Addr {
        Ipv4Addr::from(self.ip)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            ip: fields.get_u32("IP").unwrap_or(0),
            mac_address: fields.get_u64("MACI").unwrap_or(0),
            port: fields.get_u16("PORT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("IP", self.ip)
            .with_u64("MACI", self.mac_address)
            .with_u16("PORT", self.port)
    }
}

/// Owned `Blaze::IpPairAddress` (`EXIP`, `INIP`, `MACI`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IpPairAddress {
    pub external: IpAddress,
    pub internal: IpAddress,
    pub mac_address: u64,
}

impl IpPairAddress {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            external: fields
                .get_struct("EXIP")
                .map(IpAddress::parse)
                .unwrap_or_default(),
            internal: fields
                .get_struct("INIP")
                .map(IpAddress::parse)
                .unwrap_or_default(),
            mac_address: fields.get_u64("MACI").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("EXIP", self.external.encode_tdf())
            .with_struct("INIP", self.internal.encode_tdf())
            .with_u64("MACI", self.mac_address)
    }
}

#[derive(Debug, Clone)]
pub struct UserSessionLoginInfoParams<'a> {
    pub blaze_id: i64,
    pub session_id: u64,
    pub account_id: i64,
    pub external_id: u64,
    pub display_name: &'a str,
    pub session_key: &'a str,
    pub email: &'a str,
    pub nasp: &'a str,
    pub platform: i64,
    pub locale: u32,
    pub now_secs: i64,
    pub is_first_login: bool,
}

/// Build `Blaze::UserSessionLoginInfo` (16 fields).
pub fn build_user_session_login_info(params: &UserSessionLoginInfoParams<'_>) -> TdfStruct {
    TdfStruct::new()
        .with_bool("1CON", params.is_first_login)
        .with_u32("ALOC", params.locale)
        .with_i64("BUID", params.blaze_id)
        .with_object_id(
            "CGID",
            component::USER_SESSIONS,
            2,
            params.session_id as i64,
        )
        .with_str("DSNM", params.display_name)
        .with_bool("FRST", params.is_first_login)
        .with_str("KEY", params.session_key)
        .with_u64("LAST", params.now_secs as u64)
        .with_i64("LLOG", params.now_secs)
        .with_str("MAIL", params.email)
        .with_str("NASP", params.nasp)
        .with_i64("PID", params.blaze_id)
        .with_i64("PLAT", params.platform)
        .with_i64("UID", params.account_id)
        .with_i64("USTP", 0)
        .with_u64("XREF", params.external_id)
}

/// Build `Blaze::UserIdentification` (9 fields).
pub fn build_user_identification(
    blaze_id: i64,
    account_id: i64,
    external_id: u64,
    name: &str,
    external_blob: &[u8],
    nasp: &str,
    locale: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_i64("AID", account_id)
        .with_u32("ALOC", locale)
        .with_blob("EXBB", external_blob.to_vec())
        .with_u64("EXID", external_id)
        .with_i64("ID", blaze_id)
        .with_str("NAME", name)
        .with_str("NASP", nasp)
        .with_u64("ORIG", account_id as u64)
        .with_i64("PIDI", account_id)
}

/// Build `Blaze::IpAddress` (`IP`, `MACI`, `PORT`).
pub fn build_ip_address(ip: Ipv4Addr, port: u16, mac_id: u64) -> TdfStruct {
    TdfStruct::new()
        .with_u32("IP", u32::from(ip))
        .with_u64("MACI", mac_id)
        .with_u16("PORT", port)
}

/// Build `Blaze::NetworkAddress` union (`member = 2`: `IpPairAddress`).
pub fn build_network_address_ip_pair(
    ext_ip: Ipv4Addr,
    ext_port: u16,
    int_ip: Ipv4Addr,
    int_port: u16,
    mac_id: u64,
) -> TdfValue {
    let pair = TdfStruct::new()
        .with_struct("EXIP", build_ip_address(ext_ip, ext_port, mac_id))
        .with_struct("INIP", build_ip_address(int_ip, int_port, mac_id))
        .with_u64("MACI", mac_id);
    TdfValue::union_struct(2, pair)
}

/// Build `Blaze::NetworkAddress` union (`member = 3`: `IpAddress`).
pub fn build_network_address_ip(ip: Ipv4Addr, port: u16, mac_id: u64) -> TdfValue {
    TdfValue::union_struct(3, build_ip_address(ip, port, mac_id))
}

/// Build an unset `TdfValue::Union`.
pub fn unset_union() -> TdfValue {
    TdfValue::unset_union()
}

#[derive(Debug, Clone)]
pub struct UserSessionExtendedDataParams<'a> {
    pub ip: Ipv4Addr,
    pub port: u16,
    pub best_ping_site: &'a str,
    pub country: &'a str,
    pub latencies_ms: &'a [i32],
    pub data_map: &'a [(i64, i64)],
    pub hardware_flags: u32,
    pub object_ids: &'a [(u16, u16, i64)],
}

/// Build `Blaze::UserSessionExtendedData` (`ADDR`, `BPS`, `CTY`, `DMAP`, `HWFG`, `PSLM`, `QDAT`, `UATT`, `ULST`).
pub fn build_user_session_extended_data(params: &UserSessionExtendedDataParams<'_>) -> TdfStruct {
    let qdat = TdfStruct::new()
        .with_i64("DBPS", 1000)
        .with_i64("NATT", 1)
        .with_i64("UBPS", 1000);

    let dmap_entries = params
        .data_map
        .iter()
        .map(|&(k, v)| (TdfValue::Int(k), TdfValue::Int(v)))
        .collect();

    let ulst = params
        .object_ids
        .iter()
        .map(|&(component, entity_type, entity_id)| TdfValue::ObjectId {
            component,
            entity_type,
            entity_id,
        })
        .collect();

    TdfStruct::new()
        .with(
            "ADDR",
            build_network_address_ip_pair(params.ip, params.port, params.ip, params.port, 0),
        )
        .with_str("BPS", params.best_ping_site)
        .with_str("CTY", params.country)
        .with(
            "DMAP",
            TdfValue::Map {
                key_type: WireType::Integer,
                val_type: WireType::Integer,
                entries: dmap_entries,
            },
        )
        .with_u32("HWFG", params.hardware_flags)
        .with_i64_list("PSLM", params.latencies_ms.iter().map(|&ms| i64::from(ms)))
        .with_struct("QDAT", qdat)
        .with_i64("UATT", 0)
        .with_list("ULST", WireType::ObjectId, ulst)
}

/// Build `Blaze::UserData` (`EDAT`, `FLGS`, `USER`).
pub fn build_user_data(user_ident: TdfStruct, extended_data: TdfStruct) -> TdfStruct {
    TdfStruct::new()
        .with_struct("EDAT", extended_data)
        .with_i64("FLGS", 1)
        .with_struct("USER", user_ident)
}

/// Build `Blaze::UserSessionExtendedDataUpdate` (`DATA`, `SUBS`, `USID`).
pub fn build_user_session_extended_data_update(
    session_id: i64,
    extended_data: TdfStruct,
) -> TdfStruct {
    TdfStruct::new()
        .with_struct("DATA", extended_data)
        .with_bool("SUBS", true)
        .with_i64("USID", session_id)
}

/// Build `UserSessions::NotifyUserRemoved` (`0x7802:3`, `BUID`).
pub fn build_notify_user_removed(blaze_id: i64) -> TdfStruct {
    TdfStruct::new().with_i64("BUID", blaze_id)
}

/// Build `UserSessions::UserSessionDisconnected` (`0x7802:4`, `SDR`).
pub fn build_notify_user_disconnected(reason: i32) -> TdfStruct {
    TdfStruct::new().with_i32("SDR", reason)
}

/// Build `UserSessions::UserUpdated` (`0x7802:5`, `FLGS`, `ID`).
pub fn build_notify_user_updated(blaze_id: i64, flags: u32) -> TdfStruct {
    TdfStruct::new()
        .with_u32("FLGS", flags)
        .with_i64("ID", blaze_id)
}

/// Build `UserSessions::UserAuthenticated` (`0x7802:8`, carries `UserSessionLoginInfo`).
pub fn build_notify_user_authenticated(params: &UserSessionLoginInfoParams<'_>) -> TdfStruct {
    build_user_session_login_info(params)
}

/// Parsed `UserSessions::updateNetworkInfo` (`0x7802:20`) payload (`ADDR`, `NLMP`, `NQOS`).
///
/// Accepts both Blaze 14's `INFO`-wrapped `UpdateNetworkInfoRequest` and flat `NetworkInfo`.
#[derive(Debug, Clone)]
pub struct ParsedNetworkInfo {
    pub address: TdfValue,
    pub ping_site_latencies: BTreeMap<String, i32>,
    pub downstream_bps: u32,
    pub nat_type: i32,
    pub upstream_bps: u32,
}

impl ParsedNetworkInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        let info = fields.get_struct("INFO").unwrap_or(fields);
        let mut ping_site_latencies = BTreeMap::new();
        if let Some(entries) = info.get_map("NLMP") {
            for (k, v) in entries {
                if let (Some(site), Some(ms)) = (k.as_str(), v.as_i64()) {
                    ping_site_latencies.insert(site.to_owned(), ms as i32);
                }
            }
        }
        let nqos = info.get_struct("NQOS");
        Self {
            address: info
                .get("ADDR")
                .cloned()
                .unwrap_or_else(TdfValue::unset_union),
            ping_site_latencies,
            downstream_bps: nqos.and_then(|q| q.get_u32("DBPS")).unwrap_or(0),
            nat_type: nqos.and_then(|q| q.get_i32("NATT")).unwrap_or(4),
            upstream_bps: nqos.and_then(|q| q.get_u32("UBPS")).unwrap_or(0),
        }
    }
}

/// Parse `UserSessions::updateHardwareFlags` (`0x7802:8`, `HWFG`).
pub fn parse_update_hardware_flags(fields: &TdfStruct) -> u32 {
    fields.get_u32("HWFG").unwrap_or(0)
}

/// Parse `UserSessions::resumeSession` (`0x7802:35`, `SKEY`).
pub fn parse_resume_session_key(fields: &TdfStruct) -> Option<&str> {
    fields.get_str("SKEY")
}
