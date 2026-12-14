//! Blaze 3.19 `Authentication` (`0x0001`) command IDs, error codes, request parsers, and TDF builders.

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub use crate::v3_common::auth::{
    ALL_AUTH_ERRORS, AcceptLegalDocsRequest, CMD_ACCEPT_LEGAL_DOCS, CMD_ACCEPT_TOS,
    CMD_CHECK_AGE_REQ, CMD_CONSUME_CODE, CMD_CREATE_ACCOUNT, CMD_CREATE_PERSONA,
    CMD_CREATE_WAL_USER_SESSION, CMD_DECREMENT_USE_COUNT, CMD_DELETE_PERSONA, CMD_DISABLE_OPT_IN,
    CMD_DISABLE_PERSONA, CMD_ENABLE_OPT_IN, CMD_EXPRESS_LOGIN, CMD_GET_ACCOUNT, CMD_GET_AUTH_TOKEN,
    CMD_GET_OPT_IN, CMD_GET_PASSWORD_RULES, CMD_GET_PERSONA, CMD_GET_PRIVACY_POLICY_CONTENT,
    CMD_GET_TERMS_OF_SERVICE_CONTENT, CMD_GET_USE_COUNT, CMD_GRANT_ENTITLEMENT,
    CMD_GRANT_ENTITLEMENT2, CMD_HAS_ENTITLEMENT, CMD_LIST_ENTITLEMENTS,
    CMD_LIST_PERSONA_ENTITLEMENTS2, CMD_LIST_PERSONAS, CMD_LIST_USER_ENTITLEMENTS2, CMD_LOGIN,
    CMD_LOGIN_PERSONA, CMD_LOGOUT, CMD_LOGOUT_PERSONA, CMD_MODIFY_ENTITLEMENT2, CMD_ORIGIN_LOGIN,
    CMD_PASSWORD_FORGOT, CMD_PS3_ASSOCIATE_ACCOUNT, CMD_PS3_CREATE_ACCOUNT, CMD_PS3_LOGIN,
    CMD_SILENT_LOGIN, CMD_UPDATE_ACCOUNT, CMD_VALIDATE_SESSION_KEY, CMD_XBOX_ASSOCIATE_ACCOUNT,
    CMD_XBOX_CREATE_ACCOUNT, CMD_XBOX_LOGIN, CheckAgeReqRequest, DEFAULT_ENTITLEMENTS_PAGE_NO,
    DEFAULT_ENTITLEMENTS_PAGE_SIZE, ERR_AUTH_APPLICATION_REQUIRED, ERR_AUTH_AUTHID_REQUIRED,
    ERR_AUTH_BANNED, ERR_AUTH_CODE_ALREADY_DISABLED, ERR_AUTH_CODE_ALREADY_USED,
    ERR_AUTH_CURRENT_PASSWORD_REQUIRED, ERR_AUTH_DEACTIVATED, ERR_AUTH_DEVICE_ID_ALREADY_USED,
    ERR_AUTH_DISABLED, ERR_AUTH_ENTITLEMENT_OTHER, ERR_AUTH_ENTITLEMENT_TAG_EMPTY,
    ERR_AUTH_ENTITLEMENT_TAG_REQUIRED, ERR_AUTH_EXCEED_PSU_LIMIT_TRIAL, ERR_AUTH_EXISTS,
    ERR_AUTH_EXPIRED_PS3_TICKET, ERR_AUTH_EXPIRED_TOKEN, ERR_AUTH_EXTERNAL_AUTH_EXISTS,
    ERR_AUTH_FIELD_ALREADY_EXISTS, ERR_AUTH_FIELD_INVALID, ERR_AUTH_FIELD_INVALID_CHARS,
    ERR_AUTH_FIELD_MISSING, ERR_AUTH_FIELD_MUST_BEGIN_WITH_LETTER, ERR_AUTH_FIELD_NEEDS_CONSENT,
    ERR_AUTH_FIELD_NEEDS_SPECIAL_CHARS, ERR_AUTH_FIELD_NOT_ALLOWED, ERR_AUTH_FIELD_TOO_LONG,
    ERR_AUTH_FIELD_TOO_SHORT, ERR_AUTH_FIELD_TOO_YOUNG, ERR_AUTH_GROUP_NAME_DOES_NOT_MATCH,
    ERR_AUTH_GROUPNAME_INVALID, ERR_AUTH_GROUPNAME_REQUIRED, ERR_AUTH_INV_MASTER,
    ERR_AUTH_INVALID_CODE, ERR_AUTH_INVALID_COUNTRY, ERR_AUTH_INVALID_EMAIL,
    ERR_AUTH_INVALID_FIELD, ERR_AUTH_INVALID_MAPPING_ERROR, ERR_AUTH_INVALID_NAMESPACE,
    ERR_AUTH_INVALID_OPTIN, ERR_AUTH_INVALID_PASSWORD, ERR_AUTH_INVALID_PERSONA,
    ERR_AUTH_INVALID_PMAIL, ERR_AUTH_INVALID_PS3_TICKET, ERR_AUTH_INVALID_SESSION_KEY,
    ERR_AUTH_INVALID_SOURCE, ERR_AUTH_INVALID_STATUS, ERR_AUTH_INVALID_TOKEN,
    ERR_AUTH_INVALID_USER, ERR_AUTH_LINK_PERSONA, ERR_AUTH_MISSING_PERSONAID,
    ERR_AUTH_MODIFIED_STATUS_INVALID, ERR_AUTH_NAME_MISMATCH, ERR_AUTH_NEED_PCCDKEY,
    ERR_AUTH_NO_ACCOUNT, ERR_AUTH_NO_ASSOCIATED_PRODUCT, ERR_AUTH_NO_SUCH_AUTH_DATA,
    ERR_AUTH_NO_SUCH_ENTITLEMENT, ERR_AUTH_NO_SUCH_GROUP, ERR_AUTH_NO_SUCH_GROUP_NAME,
    ERR_AUTH_NO_SUCH_OPTIN, ERR_AUTH_NO_SUCH_PERSONA_REFERENCE, ERR_AUTH_OPTIN_MISMATCH,
    ERR_AUTH_OPTIN_NAME_REQUIRED, ERR_AUTH_PAGENO_ZERO, ERR_AUTH_PAGESIZE_TOO_BIG,
    ERR_AUTH_PAGESIZE_ZERO, ERR_AUTH_PARAMETER_TOO_LENGTH, ERR_AUTH_PENDING,
    ERR_AUTH_PERSONA_BANNED, ERR_AUTH_PERSONA_EXTREFID_REQUIRED, ERR_AUTH_PERSONA_INACTIVE,
    ERR_AUTH_PERSONA_NOT_FOUND, ERR_AUTH_SOURCE_REQUIRED, ERR_AUTH_TERMINATION_INVALID,
    ERR_AUTH_TOKEN_REQUIRED, ERR_AUTH_TOO_MANY_PERSONA_FOR_NAMESPACE, ERR_AUTH_TOO_YOUNG,
    ERR_AUTH_TOS_REQUIRED, ERR_AUTH_UNEXPECTED_ACTIVATION, ERR_AUTH_USECOUNT_INCREMENT,
    ERR_AUTH_USECOUNT_ZERO, ERR_AUTH_USER_DOES_NOT_MATCH_PERSONA, ERR_AUTH_USER_INACTIVE,
    ERR_AUTH_WHITELIST, Entitlement, ExpressLoginRequest, TRI_STATE_UNSET, auth_error_name,
    build_entitlements_response, build_get_legal_doc_content_response,
};

use super::ClientPlatformType;

pub const CMD_UPGRADE_ACCOUNT: u16 = 21;
pub const CMD_GET_EMAIL_OPT_IN_SETTINGS: u16 = 242;
pub const CMD_GET_ORIGIN_PERSONA: u16 = 260;
pub const CMD_CHECK_EMAIL: u16 = 270;
pub const CMD_GET_PERSONA_NAME_SUGGESTIONS: u16 = 280;

/// All 49 standard Blaze 3.19 `Authentication` (`0x0001`) RPC command IDs.
pub const ALL_AUTH_COMMANDS: [u16; 49] = [
    CMD_CREATE_ACCOUNT,
    CMD_UPDATE_ACCOUNT,
    CMD_UPGRADE_ACCOUNT,
    CMD_LIST_USER_ENTITLEMENTS2,
    CMD_GET_ACCOUNT,
    CMD_GRANT_ENTITLEMENT,
    CMD_LIST_ENTITLEMENTS,
    CMD_HAS_ENTITLEMENT,
    CMD_GET_USE_COUNT,
    CMD_DECREMENT_USE_COUNT,
    CMD_GET_AUTH_TOKEN,
    CMD_GET_PASSWORD_RULES,
    CMD_GRANT_ENTITLEMENT2,
    CMD_LOGIN,
    CMD_ACCEPT_TOS,
    CMD_MODIFY_ENTITLEMENT2,
    CMD_CONSUME_CODE,
    CMD_PASSWORD_FORGOT,
    CMD_GET_PRIVACY_POLICY_CONTENT,
    CMD_LIST_PERSONA_ENTITLEMENTS2,
    CMD_SILENT_LOGIN,
    CMD_CHECK_AGE_REQ,
    CMD_GET_OPT_IN,
    CMD_ENABLE_OPT_IN,
    CMD_DISABLE_OPT_IN,
    CMD_EXPRESS_LOGIN,
    CMD_LOGOUT,
    CMD_CREATE_PERSONA,
    CMD_GET_PERSONA,
    CMD_LIST_PERSONAS,
    CMD_LOGIN_PERSONA,
    CMD_LOGOUT_PERSONA,
    CMD_DELETE_PERSONA,
    CMD_DISABLE_PERSONA,
    CMD_XBOX_CREATE_ACCOUNT,
    CMD_ORIGIN_LOGIN,
    CMD_XBOX_ASSOCIATE_ACCOUNT,
    CMD_XBOX_LOGIN,
    CMD_PS3_CREATE_ACCOUNT,
    CMD_PS3_ASSOCIATE_ACCOUNT,
    CMD_PS3_LOGIN,
    CMD_VALIDATE_SESSION_KEY,
    CMD_CREATE_WAL_USER_SESSION,
    CMD_ACCEPT_LEGAL_DOCS,
    CMD_GET_EMAIL_OPT_IN_SETTINGS,
    CMD_GET_TERMS_OF_SERVICE_CONTENT,
    CMD_GET_ORIGIN_PERSONA,
    CMD_CHECK_EMAIL,
    CMD_GET_PERSONA_NAME_SUGGESTIONS,
];

pub fn auth_command_name(id: u16) -> &'static str {
    use crate::v3_common::auth as common;
    match id {
        CMD_UPGRADE_ACCOUNT => "upgradeAccount",
        CMD_GET_EMAIL_OPT_IN_SETTINGS => "getEmailOptInSettings",
        CMD_GET_ORIGIN_PERSONA => "getOriginPersona",
        CMD_CHECK_EMAIL => "checkEmail",
        CMD_GET_PERSONA_NAME_SUGGESTIONS => "getPersonaNameSuggestions",
        common::CMD_UPDATE_PARENTAL_EMAIL
        | common::CMD_GET_HANDOFF_TOKEN
        | common::CMD_GET_TOS_INFO
        | common::CMD_GET_TERMS_AND_CONDITIONS_CONTENT
        | common::CMD_LIST_DEVICE_ACCOUNTS
        | common::CMD_DEVICE_LOGIN_GUEST => "unknownAuthenticationCommand",
        other => common::auth_command_name(other),
    }
}

/// 6-field Blaze 3.19 `Blaze::Authentication::PersonaDetails`:
/// `DSNM[256]`, `LAST: u32`, `PID: i64`, `PLAT: i32` ([`ClientPlatformType`]), `STAS: i32`,
/// `XREF: u64`.
///
/// Note: Blaze 3.19 replaces Blaze 3.15's `XTYP` tag with `PLAT`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonaDetails {
    pub display_name: String,
    pub last_authenticated: u32,
    pub persona_id: i64,
    /// `PLAT` — [`ClientPlatformType`] enum (`2 = Ps3`, `4 = Pc`, etc.).
    pub platform: i32,
    pub status: i32,
    pub ext_id: u64,
}

impl PersonaDetails {
    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "DSNM" => capped(&self.display_name, 256),
            "LAST" => self.last_authenticated,
            "PID"  => self.persona_id,
            "PLAT" => self.platform,
            "STAS" => self.status,
            "XREF" => self.ext_id,
        }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            display_name: fields.get_str("DSNM").unwrap_or("").to_owned(),
            last_authenticated: fields.get_u32("LAST").unwrap_or(0),
            persona_id: fields.get_i64("PID").unwrap_or(0),
            platform: fields
                .get_i32("PLAT")
                .unwrap_or(ClientPlatformType::Invalid.as_i32()),
            status: fields.get_i32("STAS").unwrap_or(0),
            ext_id: fields.get_u64("XREF").unwrap_or(0),
        }
    }
}

/// 7-field Blaze 3.19 `Blaze::Authentication::SessionInfo`:
/// `BUID: i64`, `FRST: bool`, `KEY[64]`, `LLOG: i64`, `MAIL[256]`, `PDTL: PersonaDetails`,
/// `UID: i64`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionInfo {
    pub blaze_id: i64,
    pub first_login: bool,
    pub session_key: String,
    pub last_login: i64,
    pub email: String,
    pub persona_details: PersonaDetails,
    pub account_id: i64,
}

impl SessionInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "BUID" => self.blaze_id,
            "FRST" => self.first_login,
            "KEY"  => capped(&self.session_key, 64),
            "LLOG" => self.last_login,
            "MAIL" => capped(&self.email, 256),
            "PDTL" => self.persona_details.encode_tdf(),
            "UID"  => self.account_id,
        }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
            first_login: fields.get_bool("FRST").unwrap_or(false),
            session_key: fields.get_str("KEY").unwrap_or("").to_owned(),
            last_login: fields.get_i64("LLOG").unwrap_or(0),
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            persona_details: fields
                .get_struct("PDTL")
                .map(PersonaDetails::parse)
                .unwrap_or_default(),
            account_id: fields.get_i64("UID").unwrap_or(0),
        }
    }
}

/// Convenience parameters for building Blaze 3.19 [`SessionInfo`] and [`ConsoleLoginResponse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfoParams {
    pub blaze_id: i64,
    pub account_id: i64,
    pub persona_name: String,
    pub session_key: String,
    pub email: String,
    pub now_secs: i64,
    pub first_login: bool,
    pub platform: i32,
}

impl SessionInfoParams {
    pub fn into_session_info(&self) -> SessionInfo {
        SessionInfo {
            blaze_id: self.blaze_id,
            first_login: self.first_login,
            session_key: self.session_key.clone(),
            last_login: self.now_secs,
            email: self.email.clone(),
            persona_details: PersonaDetails {
                display_name: self.persona_name.clone(),
                last_authenticated: self.now_secs.max(0) as u32,
                persona_id: self.blaze_id,
                platform: self.platform,
                status: 0,
                ext_id: self.account_id as u64,
            },
            account_id: self.account_id,
        }
    }
}

/// Build `Blaze::Authentication::SessionInfo` (`BUID`, `FRST`, `KEY`, `LLOG`, `MAIL`, `PDTL`, `UID`).
pub fn build_session_info(params: &SessionInfoParams) -> TdfStruct {
    params.into_session_info().encode_tdf()
}

/// 6-field Blaze 3.19 `Blaze::Authentication::ConsoleLoginResponse`:
/// `AGUP: bool`, `ANON: bool`, `NTOS: bool`, `SESS: SessionInfo`, `SPAM: bool`, `UNDR: bool`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleLoginResponse {
    pub can_age_up: bool,
    pub is_anonymous: bool,
    pub needs_tos: bool,
    pub session_info: SessionInfo,
    pub is_of_legal_contact_age: bool,
    pub is_underage: bool,
}

impl ConsoleLoginResponse {
    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "AGUP" => self.can_age_up,
            "ANON" => self.is_anonymous,
            "NTOS" => self.needs_tos,
            "SESS" => self.session_info.encode_tdf(),
            "SPAM" => self.is_of_legal_contact_age,
            "UNDR" => self.is_underage,
        }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            can_age_up: fields.get_bool("AGUP").unwrap_or(false),
            is_anonymous: fields.get_bool("ANON").unwrap_or(false),
            needs_tos: fields.get_bool("NTOS").unwrap_or(false),
            session_info: fields
                .get_struct("SESS")
                .map(SessionInfo::parse)
                .unwrap_or_default(),
            is_of_legal_contact_age: fields.get_bool("SPAM").unwrap_or(false),
            is_underage: fields.get_bool("UNDR").unwrap_or(false),
        }
    }
}

/// Build `Blaze::Authentication::ConsoleLoginResponse` (`AGUP`, `ANON`, `NTOS`, `SESS`, `SPAM`, `UNDR`).
pub fn build_console_login_response(params: &SessionInfoParams) -> TdfStruct {
    ConsoleLoginResponse {
        session_info: params.into_session_info(),
        ..ConsoleLoginResponse::default()
    }
    .encode_tdf()
}

/// 7-field Blaze 3.19 `Blaze::Authentication::FullLoginResponse`:
/// `AGUP`, `ANON`, `NTOS`, `PCTK`, `SESS`, `SPAM`, `UNDR`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FullLoginResponse {
    pub console: ConsoleLoginResponse,
    pub pc_login_token: String,
}

impl FullLoginResponse {
    pub fn encode_tdf(&self) -> TdfStruct {
        self.console
            .encode_tdf()
            .with_str_capped("PCTK", &self.pc_login_token, 1024)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            console: ConsoleLoginResponse::parse(fields),
            pc_login_token: fields.get_str("PCTK").unwrap_or("").to_owned(),
        }
    }
}

/// Blaze 3.19 `Authentication::createWalUserSession` (`0x0001:230`) response.
///
/// Uses wire tag **`SKEY`** (NOT `KEY`!).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateWalUserSessionResponse {
    pub session_key: String,
}

impl CreateWalUserSessionResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            session_key: fields.get_str("SKEY").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_capped("SKEY", &self.session_key, 64)
    }
}

/// Build `createWalUserSession` (`0x0001:230`) response (`SKEY[64]`).
pub fn build_create_wal_user_session_response(session_key: &str) -> TdfStruct {
    CreateWalUserSessionResponse {
        session_key: session_key.to_owned(),
    }
    .encode_tdf()
}

/// Blaze 3.19 `Blaze::Authentication::PS3LoginRequest` (`0x0001:200`: `PASS[64]`, `TCKT: blob`).
///
/// Note: Blaze 3.19 carries `PASS` (not `MAIL` as in Blaze 3.15).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ps3LoginRequest {
    pub password: String,
    pub ticket: Vec<u8>,
}

impl Ps3LoginRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            password: fields.get_str("PASS").unwrap_or("").to_owned(),
            ticket: fields.get_blob("TCKT").unwrap_or(&[]).to_vec(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("PASS", &self.password, 64)
            .with_blob("TCKT", self.ticket.clone())
    }
}

/// 6-field Blaze 3.19 `Blaze::Authentication::ListEntitlementsRequest` (`0x0001:32`):
/// `BUID: i64`, `EPSN: u16` (def `1`), `EPSZ: u16` (def `50`), `FLAG: u32`, `GNLS: list<String>`,
/// `ONLY: bool`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListEntitlementsRequest {
    pub blaze_id: i64,
    pub page_no: u16,
    pub page_size: u16,
    pub flags: u32,
    pub group_name_list: Vec<String>,
    pub only_grantable: bool,
}

impl Default for ListEntitlementsRequest {
    fn default() -> Self {
        Self {
            blaze_id: 0,
            page_no: DEFAULT_ENTITLEMENTS_PAGE_NO,
            page_size: DEFAULT_ENTITLEMENTS_PAGE_SIZE,
            flags: 0,
            group_name_list: Vec::new(),
            only_grantable: false,
        }
    }
}

impl ListEntitlementsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
            page_no: fields
                .get_u16("EPSN")
                .unwrap_or(DEFAULT_ENTITLEMENTS_PAGE_NO),
            page_size: fields
                .get_u16("EPSZ")
                .unwrap_or(DEFAULT_ENTITLEMENTS_PAGE_SIZE),
            flags: fields.get_u32("FLAG").unwrap_or(0),
            group_name_list: fields.get_str_list("GNLS"),
            only_grantable: fields.get_bool("ONLY").unwrap_or(false),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("BUID", self.blaze_id)
            .with_u16("EPSN", self.page_no)
            .with_u16("EPSZ", self.page_size)
            .with_u32("FLAG", self.flags)
            .with_str_list("GNLS", self.group_name_list.iter().cloned())
            .with_bool("ONLY", self.only_grantable)
    }
}

/// `Blaze::Authentication::Entitlements` (`0x0001:32` response: `NLST: list<Entitlement>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListEntitlementsResponse {
    pub entitlements: Vec<Entitlement>,
}

impl ListEntitlementsResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        let entitlements = fields
            .get_list("NLST")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(Entitlement::parse)
            .collect();
        Self { entitlements }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        build_entitlements_response(&self.entitlements)
    }
}

/// `Blaze::Authentication::HasEntitlementRequest` (`0x0001:33`, 9 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HasEntitlementRequest {
    pub blaze_id: i64,
    pub device_id: u64,
    pub entitlement_tag: String,
    pub flags: u32,
    pub group_name_list: Vec<String>,
    pub persona_id: i64,
    pub project_id: String,
    pub product_id: String,
    pub entitlement_type: i32,
}

impl HasEntitlementRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
            device_id: fields.get_u64("DEID").unwrap_or(0),
            entitlement_tag: fields.get_str("ETAG").unwrap_or("").to_owned(),
            flags: fields.get_u32("FLAG").unwrap_or(0),
            group_name_list: fields.get_str_list("GNLS"),
            persona_id: fields.get_i64("PID").unwrap_or(0),
            project_id: fields.get_str("PJID").unwrap_or("").to_owned(),
            product_id: fields.get_str("PRID").unwrap_or("").to_owned(),
            entitlement_type: fields.get_i32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("BUID", self.blaze_id)
            .with_u64("DEID", self.device_id)
            .with_str_capped("ETAG", &self.entitlement_tag, 128)
            .with_u32("FLAG", self.flags)
            .with_str_list("GNLS", self.group_name_list.iter().cloned())
            .with_i64("PID", self.persona_id)
            .with_str_capped("PJID", &self.project_id, 64)
            .with_str_capped("PRID", &self.product_id, 64)
            .with_i32("TYPE", self.entitlement_type)
    }
}

/// `Blaze::Authentication::PostEntitlementRequest` (`0x0001:31`, 7 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostEntitlementRequest {
    pub device_id: u64,
    pub group_name: String,
    pub with_persona: bool,
    pub project_id: String,
    pub product_id: String,
    pub status: i32,
    pub entitlement_tag: String,
}

impl PostEntitlementRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            device_id: fields.get_u64("DEID").unwrap_or(0),
            group_name: fields.get_str("GNAM").unwrap_or("").to_owned(),
            with_persona: fields.get_bool("PERS").unwrap_or(false),
            project_id: fields.get_str("PJID").unwrap_or("").to_owned(),
            product_id: fields.get_str("PRID").unwrap_or("").to_owned(),
            status: fields.get_i32("STAT").unwrap_or(0),
            entitlement_tag: fields.get_str("TAG").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "DEID" => self.device_id,
            "GNAM" => capped(&self.group_name, 64),
            "PERS" => self.with_persona,
            "PJID" => capped(&self.project_id, 64),
            "PRID" => capped(&self.product_id, 64),
            "STAT" => self.status,
            "TAG"  => capped(&self.entitlement_tag, 128),
        }
    }
}

/// `Blaze::Authentication::GetAuthTokenResponse` (`0x0001:36`: `AUTH: string`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetAuthTokenResponse {
    pub auth_token: String,
}

impl GetAuthTokenResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            auth_token: fields.get_str("AUTH").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_capped("AUTH", &self.auth_token, 1024)
    }
}

/// Build `Blaze::Authentication::GetAuthTokenResponse` (`AUTH`).
pub fn build_get_auth_token_response(auth_token: &str) -> TdfStruct {
    GetAuthTokenResponse {
        auth_token: auth_token.to_owned(),
    }
    .encode_tdf()
}

/// `Blaze::Authentication::GetEmailOptInSettingsRequest` (`0x0001:242`: `CTRY[3]`, `PTFM: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetEmailOptInSettingsRequest {
    pub country: String,
    pub platform: i32,
}

impl GetEmailOptInSettingsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            platform: fields.get_i32("PTFM").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "CTRY" => capped(&self.country, 3),
            "PTFM" => self.platform,
        }
    }
}

/// Build `Blaze::Authentication::GetEmailOptInSettingsResponse` (`EAMC: u32`, `PMC: u32`).
pub fn build_get_email_opt_in_settings_response(eamc: u32, pmc: u32) -> TdfStruct {
    crate::tdf_struct! { "EAMC" => eamc, "PMC" => pmc }
}

/// 5-field Blaze 3.19 `Blaze::Authentication::GetLegalDocContentRequest` (`0x0001:47` / `0x0001:246`):
/// `CPFT: i32`, `CTRY[3]`, `FTCH: bool`, `LANG[3]`, `TEXT: i32`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetLegalDocContentRequest {
    pub client_platform: i32,
    pub country: String,
    pub fetch_content: bool,
    pub language: String,
    pub content_type: i32,
}

impl GetLegalDocContentRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            client_platform: fields.get_i32("CPFT").unwrap_or(0),
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            fetch_content: fields.get_bool("FTCH").unwrap_or(false),
            language: fields.get_str("LANG").unwrap_or("").to_owned(),
            content_type: fields.get_i32("TEXT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "CPFT" => self.client_platform,
            "CTRY" => capped(&self.country, 3),
            "FTCH" => self.fetch_content,
            "LANG" => capped(&self.language, 3),
            "TEXT" => self.content_type,
        }
    }
}

/// Build Blaze 3.19 `Blaze::Authentication::CheckAgeReqResponse`
/// (`SPAM: u8`, `UAGE: bool`, `UNDR: bool`).
pub fn build_check_age_req_response(
    spam_ok: u8,
    must_upgrade_age: bool,
    underage: bool,
) -> TdfStruct {
    crate::tdf_struct! {
        "SPAM" => spam_ok,
        "UAGE" => must_upgrade_age,
        "UNDR" => underage,
    }
}

/// 6-field Blaze 3.19 `Blaze::Authentication::PasswordRulesInfo`
/// (`MAXS: u16`, `MIND: u16`, `MINL: u16`, `MINS: u16`, `MINU: u16`, `VDCH[256]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PasswordRulesInfo {
    pub max_size: u16,
    pub min_digits: u16,
    pub min_lower: u16,
    pub min_size: u16,
    pub min_upper: u16,
    pub valid_chars: String,
}

impl PasswordRulesInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "MAXS" => self.max_size,
            "MIND" => self.min_digits,
            "MINL" => self.min_lower,
            "MINS" => self.min_size,
            "MINU" => self.min_upper,
            "VDCH" => capped(&self.valid_chars, 256),
        }
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            max_size: fields.get_u16("MAXS").unwrap_or(0),
            min_digits: fields.get_u16("MIND").unwrap_or(0),
            min_lower: fields.get_u16("MINL").unwrap_or(0),
            min_size: fields.get_u16("MINS").unwrap_or(0),
            min_upper: fields.get_u16("MINU").unwrap_or(0),
            valid_chars: fields.get_str("VDCH").unwrap_or("").to_owned(),
        }
    }
}

/// Build `Blaze::Authentication::ListPersonasResponse` (`PINF: list<PersonaDetails>`).
pub fn build_list_personas_response(personas: &[PersonaDetails]) -> TdfStruct {
    TdfStruct::new().with_list(
        "PINF",
        WireType::Struct,
        personas
            .iter()
            .map(|p| TdfValue::Struct(p.encode_tdf()))
            .collect(),
    )
}

/// Build `Blaze::Authentication::GetPersonaResponse` (`PINF: PersonaDetails`, `UID: i64`).
pub fn build_get_persona_response(persona: &PersonaDetails, account_id: i64) -> TdfStruct {
    crate::tdf_struct! {
        "PINF" => persona.encode_tdf(),
        "UID"  => account_id,
    }
}

/// `Blaze::Authentication::CreatePersonaRequest` (`ORIG: bool`, `PASS[64]`, `PNAM[256]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreatePersonaRequest {
    pub is_origin: bool,
    pub password: String,
    pub persona_name: String,
}

impl CreatePersonaRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            is_origin: fields.get_bool("ORIG").unwrap_or(false),
            password: fields.get_str("PASS").unwrap_or("").to_owned(),
            persona_name: fields.get_str("PNAM").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "ORIG" => self.is_origin,
            "PASS" => capped(&self.password, 64),
            "PNAM" => capped(&self.persona_name, 256),
        }
    }
}

/// `Blaze::Authentication::ConsoleCreateAccountResponse` (`RSLT: i32`, `SESS: SessionInfo`).
pub fn build_console_create_account_response(
    result: i32,
    session: &SessionInfoParams,
) -> TdfStruct {
    crate::tdf_struct! {
        "RSLT" => result,
        "SESS" => build_session_info(session),
    }
}

/// `Blaze::Authentication::PasswordForgotRequest` (`MAIL[256]`, `PLAT: i32`, `XREF: u64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PasswordForgotRequest {
    pub email: String,
    pub platform: i32,
    pub ext_id: u64,
}

impl PasswordForgotRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            platform: fields.get_i32("PLAT").unwrap_or(0),
            ext_id: fields.get_u64("XREF").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "MAIL" => capped(&self.email, 256),
            "PLAT" => self.platform,
            "XREF" => self.ext_id,
        }
    }
}
