//! Blaze 3.19 `UserSessions` (`0x7802`) command IDs, notification IDs, error codes, and TDF codecs.

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub use crate::v3_common::user_sessions::{
    ALL_US_ERRORS, CMD_FETCH_EXTENDED_DATA, CMD_FETCH_LAST_LOCALE_USED_AND_AUTH_ERROR,
    CMD_FETCH_USER_FIRST_LAST_AUTH_TIME, CMD_LOOKUP_USER, CMD_LOOKUP_USER_GEOIP_DATA,
    CMD_LOOKUP_USER_SESSION_ID, CMD_LOOKUP_USERS, CMD_LOOKUP_USERS_BY_PREFIX,
    CMD_OVERRIDE_USER_GEOIP_DATA, CMD_RESET_USER_GEOIP_DATA, CMD_RESUME_SESSION,
    CMD_SET_USER_INFO_ATTRIBUTE, CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE, CMD_UPDATE_HARDWARE_FLAGS,
    CMD_UPDATE_NETWORK_INFO, CMD_UPDATE_USER_SESSION_CLIENT_DATA, ERR_ACCESS_GROUP_CURRENT_GROUP,
    ERR_ACCESS_GROUP_DEFAULT_GROUP, ERR_ACCESS_GROUP_INVALID_GROUP,
    ERR_ACCESS_GROUP_NO_GROUP_FOUND, ERR_ACCESS_GROUP_NOT_CURRENT_GROUP, ERR_ENTITY_NOT_FOUND,
    ERR_ENTITY_TYPE_NOT_FOUND, ERR_GEOIP_INCOMPLETE_PARAMETERS, ERR_GEOIP_UNABLE_TO_RESOLVE,
    ERR_NOT_SUPPORTED, ERR_USER_DUPLICATE_SESSION, ERR_USER_EXISTS, ERR_USER_INVALID_PARAM,
    ERR_USER_INVALID_SESSION_INSTANCE, ERR_USER_KEY_NOT_FOUND, ERR_USER_MAX_DATA_REACHED,
    ERR_USER_MINIMUM_CHARACTERS, ERR_USER_NO_EXTENDED_DATA, ERR_USER_NOT_FOUND,
    ERR_USER_RESUMABLE_SESSION_CONNECTION_INVALID, ERR_USER_RESUMABLE_SESSION_NOT_FOUND,
    ERR_USER_SESSION_NOT_FOUND, FetchExtendedDataRequest, IpAddress, IpPairAddress,
    NOTIF_DISCONNECTED, NOTIF_EXTENDED_DATA_UPDATE, NOTIF_USER_ADDED, NOTIF_USER_REMOVED,
    NOTIF_USER_UPDATED, NetworkInfo, ResumeSessionRequest, UpdateHardwareFlagsRequest,
    UserSessionExtendedData, build_notify_user_added, build_notify_user_disconnected,
    build_notify_user_removed, build_notify_user_updated, build_user_data,
    build_user_data_response, build_user_data_with_flags, decode_ip_network_address,
    decode_ip_pair_network_address, encode_ip_pair_network_address_distinct, us_error_name,
};

use super::ClientPlatformType;

pub const CMD_SET_USER_GEO_OPT_IN: u16 = 37;
pub const CMD_ENABLE_USER_AUDIT_LOGGING: u16 = 41;
pub const CMD_DISABLE_USER_AUDIT_LOGGING: u16 = 42;

/// All 19 standard Blaze 3.19 `UserSessions` (`0x7802`) RPC command IDs.
pub const ALL_US_COMMANDS: [u16; 19] = [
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
    CMD_SET_USER_GEO_OPT_IN,
    CMD_ENABLE_USER_AUDIT_LOGGING,
    CMD_DISABLE_USER_AUDIT_LOGGING,
];

pub fn us_command_name(id: u16) -> &'static str {
    match id {
        CMD_SET_USER_GEO_OPT_IN => "setUserGeoOptIn",
        CMD_ENABLE_USER_AUDIT_LOGGING => "enableUserAuditLogging",
        CMD_DISABLE_USER_AUDIT_LOGGING => "disableUserAuditLogging",
        other => crate::v3_common::user_sessions::us_command_name(other),
    }
}

pub const NOTIF_USER_AUTHENTICATED: u16 = 8;
pub const NOTIF_USER_UNAUTHENTICATED: u16 = 9;

/// All 7 Blaze 3.19 `UserSessions` (`0x7802`) async notification IDs.
pub const ALL_US_NOTIFICATIONS: [u16; 7] = [
    NOTIF_EXTENDED_DATA_UPDATE,
    NOTIF_USER_ADDED,
    NOTIF_USER_REMOVED,
    NOTIF_DISCONNECTED,
    NOTIF_USER_UPDATED,
    NOTIF_USER_AUTHENTICATED,
    NOTIF_USER_UNAUTHENTICATED,
];

pub fn us_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_USER_AUTHENTICATED => "UserAuthenticated",
        NOTIF_USER_UNAUTHENTICATED => "UserUnauthenticated",
        other => crate::v3_common::user_sessions::us_notification_name(other),
    }
}

/// Exact decoded TDF class name for each Blaze 3.19 `UserSessions` (`0x7802`) notification ID.
pub fn us_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_USER_AUTHENTICATED => "Blaze::UserSessionLoginInfo",
        NOTIF_USER_UNAUTHENTICATED => "Blaze::UserSessionLogoutInfo",
        other => crate::v3_common::user_sessions::us_notification_tdf_name(other),
    }
}

/// Alias for [`NetworkInfo`] used by `UserSessions::updateNetworkInfo` (`0x7802:20`).
pub type UpdateNetworkInfoRequest = NetworkInfo;

/// 7-field Blaze 3.19 `Blaze::UserIdentification`
/// (`AID`, `ALOC`, `EXBB`, `EXID`, `ID`, `NAME[256]`, `ORIG: u64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserIdentification {
    pub account_id: i64,
    pub account_locale: u32,
    pub external_blob: Vec<u8>,
    pub external_id: u64,
    pub blaze_id: i64,
    pub name: String,
    /// `ORIG` — Origin persona ID (`u64`, added in Blaze 3.19).
    pub origin_persona_id: u64,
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
            origin_persona_id: fields.get_u64("ORIG").unwrap_or(0),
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
            .with_u64("ORIG", self.origin_persona_id)
    }
}

/// Build `Blaze::UserIdentification` (`AID`, `ALOC`, `EXBB`, `EXID`, `ID`, `NAME`, `ORIG`).
pub fn build_user_identification(
    blaze_id: i64,
    account_id: i64,
    persona_name: &str,
    locale: u32,
    external_blob: &[u8],
) -> TdfStruct {
    UserIdentification {
        account_id,
        account_locale: locale,
        external_blob: external_blob.to_vec(),
        external_id: account_id as u64,
        blaze_id,
        name: persona_name.to_owned(),
        origin_persona_id: 0,
    }
    .encode_tdf()
}

/// Build `Blaze::UserSessionExtendedData` with all 11 Blaze 3.19 members populated.
pub fn build_extended_data(
    network_addr: &TdfValue,
    best_ping_site: &str,
    country: &str,
    hardware_flags: u32,
    ulst: &[(u16, u16, i64)],
) -> TdfStruct {
    UserSessionExtendedData {
        address: network_addr.clone(),
        best_ping_site: best_ping_site.to_owned(),
        country: country.to_owned(),
        hardware_flags,
        blaze_object_ids: ulst.to_vec(),
        ..UserSessionExtendedData::default()
    }
    .encode_tdf()
}

/// `Blaze::UpdateExtendedDataAttributeRequest` (`0x7802:5`: `FLGS: u32`, `KEY: u32`, `VALU: i64`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateExtendedDataAttributeRequest {
    pub flags: u32,
    pub key: u32,
    pub value: i64,
}

impl UpdateExtendedDataAttributeRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            flags: fields.get_u32("FLGS").unwrap_or(0),
            key: fields.get_u32("KEY").unwrap_or(0),
            value: fields.get_i64("VALU").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        crate::tdf_struct! {
            "FLGS" => self.flags,
            "KEY"  => self.key,
            "VALU" => self.value,
        }
    }
}

/// `Blaze::SetUserInfoAttributeRequest` (`0x7802:26`: `ATTV: u64`, `MASK: u64`, `ULST: list<i64>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetUserInfoAttributeRequest {
    pub attribute_bits: u64,
    pub mask_bits: u64,
    pub blaze_ids: Vec<i64>,
}

impl SetUserInfoAttributeRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            attribute_bits: fields.get_u64("ATTV").unwrap_or(0),
            mask_bits: fields.get_u64("MASK").unwrap_or(0),
            blaze_ids: fields.get_i64_list("ULST"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u64("ATTV", self.attribute_bits)
            .with_u64("MASK", self.mask_bits)
            .with_i64_list("ULST", self.blaze_ids.iter().copied())
    }
}

/// `Blaze::LookupUsersRequest` (`0x7802:13`: `LTYP: i32`, `ULST: list<UserIdentification>`).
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

/// 12-field Blaze 3.19 `Blaze::UserSessionLoginInfo` (`0x7802:8` `UserAuthenticated`):
/// `ALOC`, `BUID`, `DSNM`, `FRST`, `KEY`, `LAST`, `LLOG`, `MAIL`, `PID`, `PLAT`, `UID`, `XREF`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSessionLoginInfo {
    pub account_locale: u32,
    pub blaze_id: i64,
    pub display_name: String,
    pub first_login: bool,
    pub session_key: String,
    pub last_authenticated: u32,
    pub last_login: i64,
    pub email: String,
    pub persona_id: i64,
    /// `PLAT` — [`ClientPlatformType`] enum.
    pub platform: i32,
    pub account_id: i64,
    pub ext_id: u64,
}

impl UserSessionLoginInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            account_locale: fields.get_u32("ALOC").unwrap_or(0),
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
            display_name: fields.get_str("DSNM").unwrap_or("").to_owned(),
            first_login: fields.get_bool("FRST").unwrap_or(false),
            session_key: fields.get_str("KEY").unwrap_or("").to_owned(),
            last_authenticated: fields.get_u32("LAST").unwrap_or(0),
            last_login: fields.get_i64("LLOG").unwrap_or(0),
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            persona_id: fields.get_i64("PID").unwrap_or(0),
            platform: fields
                .get_i32("PLAT")
                .unwrap_or(ClientPlatformType::Invalid.as_i32()),
            account_id: fields.get_i64("UID").unwrap_or(0),
            ext_id: fields.get_u64("XREF").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "ALOC" => self.account_locale,
            "BUID" => self.blaze_id,
            "DSNM" => capped(&self.display_name, 256),
            "FRST" => self.first_login,
            "KEY"  => capped(&self.session_key, 64),
            "LAST" => self.last_authenticated,
            "LLOG" => self.last_login,
            "MAIL" => capped(&self.email, 256),
            "PID"  => self.persona_id,
            "PLAT" => self.platform,
            "UID"  => self.account_id,
            "XREF" => self.ext_id,
        }
    }
}

/// 2-field Blaze 3.19 `Blaze::UserSessionLogoutInfo` (`0x7802:9` `UserUnauthenticated`):
/// `BID: i64`, `LOTP: i32` (logout type enum).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UserSessionLogoutInfo {
    pub blaze_id: i64,
    pub logout_type: i32,
}

impl UserSessionLogoutInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BID").unwrap_or(0),
            logout_type: fields.get_i32("LOTP").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        crate::tdf_struct! {
            "BID"  => self.blaze_id,
            "LOTP" => self.logout_type,
        }
    }
}

/// Build `Blaze::UserSessionExtendedDataUpdate` (`0x7802:1`: `DATA`, `SUBS`, `USID`).
pub fn build_notify_extended_data_update(
    blaze_id: i64,
    extended_data: TdfStruct,
    subscribed: bool,
) -> TdfStruct {
    crate::tdf_struct! {
        "DATA" => extended_data,
        "SUBS" => subscribed,
        "USID" => blaze_id,
    }
}

/// Build `Blaze::UserSessionLoginInfo` (`0x7802:8` `UserAuthenticated`).
pub fn build_notify_user_authenticated(info: &UserSessionLoginInfo) -> TdfStruct {
    info.encode_tdf()
}

/// Build `Blaze::UserSessionLogoutInfo` (`0x7802:9` `UserUnauthenticated`).
pub fn build_notify_user_unauthenticated(blaze_id: i64, logout_type: i32) -> TdfStruct {
    UserSessionLogoutInfo {
        blaze_id,
        logout_type,
    }
    .encode_tdf()
}
