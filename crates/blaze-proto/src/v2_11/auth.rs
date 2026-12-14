//! Blaze 2.11 `Authentication` (`0x0001`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Shares command/error constants and [`Ps3LoginRequest`] directly with Blaze 3.x while providing
//! Blaze 2.11 `PersonaDetails` (5 fields, no `STAS`), `SessionInfo` (`BUID: u32`), and
//! `LoginResponse` (6-field console form omitting `PCTK` when empty, no `NTOS`/`LDHT`/`TSUI`).

pub use crate::v3_common::auth::{
    CMD_LOGOUT, CMD_LOGOUT_PERSONA, CMD_PS3_LOGIN, ERR_AUTH_EXPIRED_PS3_TICKET,
    ERR_AUTH_INVALID_PS3_TICKET, ERR_AUTH_INVALID_TOKEN, EXT_TYPE_NONE, EXT_TYPE_PS3,
    EXT_TYPE_XBOX, Ps3LoginRequest, auth_command_name, auth_error_name,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, TdfMessage};

use super::tags;

impl TdfMessage for Ps3LoginRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::MAIL, &self.email);
        s.insert_blob(tags::TCKT, self.ticket.clone());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            email: s.get_string(tags::MAIL)?.unwrap_or_default().to_owned(),
            ticket: s.get_blob(tags::TCKT)?.unwrap_or_default().to_vec(),
        })
    }
}

/// Blaze 2.11 `Blaze::Authentication::PersonaDetails` (`DSNM`, `LAST`, `PID`, `XREF`, `XTYP`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonaDetails {
    pub display_name: String,
    pub last_authenticated: u32,
    pub persona_id: i64,
    pub ext_id: u64,
    pub ext_type: i32,
}

impl PersonaDetails {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::DSNM, &self.display_name);
        s.insert_u32(tags::LAST, self.last_authenticated);
        s.insert_i64(tags::PID, self.persona_id);
        s.insert_u64(tags::XREF, self.ext_id);
        s.insert_i32(tags::XTYP, self.ext_type);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            display_name: s.get_string(tags::DSNM)?.unwrap_or_default().to_owned(),
            last_authenticated: s.get_u32(tags::LAST)?.unwrap_or(0),
            persona_id: s.get_i64(tags::PID)?.unwrap_or(0),
            ext_id: s.get_u64(tags::XREF)?.unwrap_or(0),
            ext_type: s.get_i32(tags::XTYP)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Authentication::SessionInfo` (`BUID: u32`, `FRST`, `KEY`, `LLOG`, `MAIL`, `PDTL`, `UID`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionInfo {
    /// Non-zero 32-bit Blaze user ID (`BUID`, `uint32`).
    pub blaze_user_id: u32,
    pub is_first_login: bool,
    pub session_key: String,
    pub last_login_date_time: i64,
    pub email: String,
    pub persona_details: PersonaDetails,
    pub user_id: i64,
}

impl SessionInfo {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::BUID, self.blaze_user_id);
        s.insert_bool(tags::FRST, self.is_first_login);
        s.insert_string(tags::KEY, &self.session_key);
        s.insert_i64(tags::LLOG, self.last_login_date_time);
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
            is_first_login: s.get_bool(tags::FRST)?.unwrap_or(false),
            session_key: s.get_string(tags::KEY)?.unwrap_or_default().to_owned(),
            last_login_date_time: s.get_i64(tags::LLOG)?.unwrap_or(0),
            email: s.get_string(tags::MAIL)?.unwrap_or_default().to_owned(),
            persona_details,
            user_id: s.get_i64(tags::UID)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Authentication::ConsoleLoginResponse` / `LoginResponse`.
///
/// Omits `PCTK` on the wire whenever `persona_connect_token` is empty, matching the 6-field
/// `ConsoleLoginResponse` layout (`AGUP`, `PRIV`, `SESS`, `SPAM`, `THST`, `TURI`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoginResponse {
    pub is_of_legal_contact_age: bool,
    pub persona_connect_token: String,
    pub privacy_policy_uri: String,
    pub session_info: SessionInfo,
    pub is_spammer: bool,
    pub tos_host: String,
    pub tos_uri: String,
}

impl TdfMessage for LoginResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_bool(tags::AGUP, self.is_of_legal_contact_age);
        if !self.persona_connect_token.is_empty() {
            s.insert_string(tags::PCTK, &self.persona_connect_token);
        }
        s.insert_string(tags::PRIV, &self.privacy_policy_uri);
        s.insert_struct(tags::SESS, self.session_info.to_heat2());
        s.insert_bool(tags::SPAM, self.is_spammer);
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
            is_of_legal_contact_age: s.get_bool(tags::AGUP)?.unwrap_or(false),
            persona_connect_token: s.get_string(tags::PCTK)?.unwrap_or_default().to_owned(),
            privacy_policy_uri: s.get_string(tags::PRIV)?.unwrap_or_default().to_owned(),
            session_info,
            is_spammer: s.get_bool(tags::SPAM)?.unwrap_or(false),
            tos_host: s.get_string(tags::THST)?.unwrap_or_default().to_owned(),
            tos_uri: s.get_string(tags::TURI)?.unwrap_or_default().to_owned(),
        })
    }
}
