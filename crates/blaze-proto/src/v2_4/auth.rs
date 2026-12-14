//! Blaze 2.4 `Authentication` (`0x0001`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Layers Blaze 2.4 wire schemas over shared command/error constants and [`PersonaDetails`] from
//! [`crate::v2_11::auth`]:
//! - `Ps3LoginRequest`: `TCKT: blob` (1 field; omits Blaze 2.11+ `MAIL`, tolerated if present).
//! - `SessionInfo`: `BUID: u32`, `KEY`, `MAIL`, `PDTL`, `UID: i64` (5 fields; omits `FRST`/`LLOG`).
//! - `ConsoleLoginResponse`: `SESS`, `THST`, `TURI` (3 fields; omits `AGUP`/`PCTK`/`PRIV`/`SPAM`).
//! - `LoginResponse`: `AUTH`, `SESS`, `THST`, `TURI` (4 fields).

pub use crate::v2_11::auth::{
    CMD_LOGOUT, CMD_LOGOUT_PERSONA, CMD_PS3_LOGIN, ERR_AUTH_EXPIRED_PS3_TICKET,
    ERR_AUTH_INVALID_PS3_TICKET, ERR_AUTH_INVALID_TOKEN, EXT_TYPE_NONE, EXT_TYPE_PS3,
    EXT_TYPE_XBOX, PersonaDetails, auth_command_name, auth_error_name,
};
pub use crate::v3_common::auth::{
    CMD_ACCEPT_TOS, CMD_CHECK_AGE_REQ, CMD_CREATE_ACCOUNT, CMD_CREATE_PERSONA, CMD_GET_ACCOUNT,
    CMD_GET_PERSONA, CMD_GET_TOS_INFO, CMD_LIST_PERSONAS, CMD_LOGIN, CMD_LOGIN_PERSONA,
    CMD_PS3_ASSOCIATE_ACCOUNT, CMD_PS3_CREATE_ACCOUNT, CMD_SILENT_LOGIN, CMD_UPDATE_ACCOUNT,
    CMD_VALIDATE_SESSION_KEY, ERR_AUTH_NO_ACCOUNT, ERR_AUTH_TOS_REQUIRED,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, TdfMessage};

use super::tags;

/// Blaze 2.4 `Blaze::Authentication::PS3LoginRequest` (`TCKT: blob`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ps3LoginRequest {
    pub ticket: Vec<u8>,
}

impl TdfMessage for Ps3LoginRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_blob(tags::TCKT, self.ticket.clone());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            ticket: s.get_blob(tags::TCKT)?.unwrap_or_default().to_vec(),
        })
    }
}

/// Blaze 2.4 `Blaze::Authentication::SessionInfo` (`BUID: u32`, `KEY`, `MAIL`, `PDTL`, `UID: i64`).
///
/// Omits `FRST` and `LLOG` introduced in later Blaze 2.x revisions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionInfo {
    /// Non-zero 32-bit Blaze user ID (`BUID`, `uint32`).
    pub blaze_user_id: u32,
    pub session_key: String,
    pub email: String,
    pub persona_details: PersonaDetails,
    pub user_id: i64,
}

impl SessionInfo {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::BUID, self.blaze_user_id);
        s.insert_string(tags::KEY, &self.session_key);
        s.insert_string(tags::MAIL, &self.email);
        s.insert_struct(tags::PDTL, self.persona_details.to_heat2());
        s.insert_i64(tags::UID, self.user_id);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let persona_details = match s.get_struct(tags::PDTL)? {
            Some(inner) => PersonaDetails::from_heat2(inner)?,
            None => PersonaDetails::default(),
        };
        Ok(Self {
            blaze_user_id: s.get_u32(tags::BUID)?.unwrap_or(0),
            session_key: s.get_string(tags::KEY)?.unwrap_or_default().to_owned(),
            email: s.get_string(tags::MAIL)?.unwrap_or_default().to_owned(),
            persona_details,
            user_id: s.get_i64(tags::UID)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.4 `Blaze::Authentication::ConsoleLoginResponse` (`SESS`, `THST`, `TURI`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleLoginResponse {
    pub session_info: SessionInfo,
    pub tos_host: String,
    pub tos_uri: String,
}

impl TdfMessage for ConsoleLoginResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_struct(tags::SESS, self.session_info.to_heat2());
        s.insert_string(tags::THST, &self.tos_host);
        s.insert_string(tags::TURI, &self.tos_uri);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let session_info = match s.get_struct(tags::SESS)? {
            Some(inner) => SessionInfo::from_heat2(inner)?,
            None => SessionInfo::default(),
        };
        Ok(Self {
            session_info,
            tos_host: s.get_string(tags::THST)?.unwrap_or_default().to_owned(),
            tos_uri: s.get_string(tags::TURI)?.unwrap_or_default().to_owned(),
        })
    }
}

/// Blaze 2.4 `Blaze::Authentication::LoginResponse` (`AUTH`, `SESS`, `THST`, `TURI`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoginResponse {
    pub auth_token: String,
    pub session_info: SessionInfo,
    pub tos_host: String,
    pub tos_uri: String,
}

impl TdfMessage for LoginResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::AUTH, &self.auth_token);
        s.insert_struct(tags::SESS, self.session_info.to_heat2());
        s.insert_string(tags::THST, &self.tos_host);
        s.insert_string(tags::TURI, &self.tos_uri);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let session_info = match s.get_struct(tags::SESS)? {
            Some(inner) => SessionInfo::from_heat2(inner)?,
            None => SessionInfo::default(),
        };
        Ok(Self {
            auth_token: s.get_string(tags::AUTH)?.unwrap_or_default().to_owned(),
            session_info,
            tos_host: s.get_string(tags::THST)?.unwrap_or_default().to_owned(),
            tos_uri: s.get_string(tags::TURI)?.unwrap_or_default().to_owned(),
        })
    }
}
