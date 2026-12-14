//! Blaze 14.2 `Authentication2` (`0x0023`) and legacy `Authentication` (`0x0001`) command IDs & builders.

use crate::heat2::TdfStruct;

pub const CMD_AUTH2_LOGIN: u16 = 10;
pub const CMD_AUTH2_TRUSTED_LOGIN: u16 = 11;
pub const CMD_AUTH2_GET_USER_ACCESS_TOKEN: u16 = 20;

/// All 3 Blaze 14.2 `Authentication2` (`0x0023`) RPC command IDs.
pub const ALL_AUTH2_COMMANDS: [u16; 3] = [
    CMD_AUTH2_LOGIN,
    CMD_AUTH2_TRUSTED_LOGIN,
    CMD_AUTH2_GET_USER_ACCESS_TOKEN,
];

pub fn auth2_command_name(id: u16) -> &'static str {
    match id {
        CMD_AUTH2_LOGIN => "login",
        CMD_AUTH2_TRUSTED_LOGIN => "trustedLogin",
        CMD_AUTH2_GET_USER_ACCESS_TOKEN => "getUserAccessToken",
        _ => "unknownAuthentication2Command",
    }
}

pub const CMD_AUTH_UPDATE_ACCOUNT: u16 = 20;
pub const CMD_AUTH_UPGRADE_ACCOUNT: u16 = 21;
pub const CMD_AUTH_LIST_USER_ENTITLEMENTS2: u16 = 29;
pub const CMD_AUTH_GET_ACCOUNT: u16 = 30;
pub const CMD_AUTH_GRANT_ENTITLEMENT: u16 = 31;
pub const CMD_AUTH_LIST_ENTITLEMENTS: u16 = 32;
pub const CMD_AUTH_GET_USE_COUNT: u16 = 34;
pub const CMD_AUTH_DECREMENT_USE_COUNT: u16 = 35;
pub const CMD_AUTH_GET_AUTH_TOKEN: u16 = 36;
pub const CMD_AUTH_GET_PASSWORD_RULES: u16 = 38;
pub const CMD_AUTH_GRANT_ENTITLEMENT2: u16 = 39;
pub const CMD_AUTH_MODIFY_ENTITLEMENT2: u16 = 43;
pub const CMD_AUTH_CONSUME_CODE: u16 = 44;
pub const CMD_AUTH_PASSWORD_FORGOT: u16 = 45;
pub const CMD_AUTH_GET_PRIVACY_POLICY_CONTENT: u16 = 47;
pub const CMD_AUTH_LIST_PERSONA_ENTITLEMENTS2: u16 = 48;
pub const CMD_AUTH_CHECK_AGE_REQ: u16 = 51;
pub const CMD_AUTH_GET_OPT_IN: u16 = 52;
pub const CMD_AUTH_ENABLE_OPT_IN: u16 = 53;
pub const CMD_AUTH_DISABLE_OPT_IN: u16 = 54;
pub const CMD_AUTH_EXPRESS_LOGIN: u16 = 60;
pub const CMD_AUTH_LOGOUT: u16 = 70;
pub const CMD_AUTH_GET_PERSONA: u16 = 90;
pub const CMD_AUTH_LIST_PERSONAS: u16 = 100;
pub const CMD_AUTH_EXPRESS_CREATE_ACCOUNT: u16 = 101;
pub const CMD_AUTH_XBOX_CREATE_ACCOUNT: u16 = 150;
pub const CMD_AUTH_ORIGIN_LOGIN: u16 = 152;
pub const CMD_AUTH_XBOX_ASSOCIATE_ACCOUNT: u16 = 160;
pub const CMD_AUTH_XBOX_PRE_LOGIN: u16 = 170;
pub const CMD_AUTH_XBOX_LOGIN: u16 = 171;
pub const CMD_AUTH_PS3_CREATE_ACCOUNT: u16 = 180;
pub const CMD_AUTH_PS3_ASSOCIATE_ACCOUNT: u16 = 190;
pub const CMD_AUTH_PS3_PRE_LOGIN: u16 = 199;
pub const CMD_AUTH_PS3_LOGIN: u16 = 200;
pub const CMD_AUTH_VALIDATE_SESSION_KEY: u16 = 210;
pub const CMD_AUTH_CREATE_WAL_USER_SESSION: u16 = 230;
pub const CMD_AUTH_ACCEPT_LEGAL_DOCS: u16 = 241;
pub const CMD_AUTH_GET_EMAIL_OPT_IN_SETTINGS: u16 = 242;
pub const CMD_AUTH_GET_TERMS_OF_SERVICE_CONTENT: u16 = 246;
pub const CMD_AUTH_GET_ORIGIN_PERSONA: u16 = 260;
pub const CMD_AUTH_CHECK_EMAIL: u16 = 270;
pub const CMD_AUTH_GET_PERSONA_NAME_SUGGESTIONS: u16 = 280;
pub const CMD_AUTH_GUEST_LOGIN: u16 = 290;

/// Resolve a Blaze 14.2 legacy `Authentication` (`0x0001`) RPC command name.
pub fn auth_command_name(id: u16) -> Option<&'static str> {
    Some(match id {
        CMD_AUTH_UPDATE_ACCOUNT => "updateAccount",
        CMD_AUTH_UPGRADE_ACCOUNT => "upgradeAccount",
        CMD_AUTH_LIST_USER_ENTITLEMENTS2 => "listUserEntitlements2",
        CMD_AUTH_GET_ACCOUNT => "getAccount",
        CMD_AUTH_GRANT_ENTITLEMENT => "grantEntitlement",
        CMD_AUTH_LIST_ENTITLEMENTS => "listEntitlements",
        CMD_AUTH_GET_USE_COUNT => "getUseCount",
        CMD_AUTH_DECREMENT_USE_COUNT => "decrementUseCount",
        CMD_AUTH_GET_AUTH_TOKEN => "getAuthToken",
        CMD_AUTH_GET_PASSWORD_RULES => "getPasswordRules",
        CMD_AUTH_GRANT_ENTITLEMENT2 => "grantEntitlement2",
        CMD_AUTH_MODIFY_ENTITLEMENT2 => "modifyEntitlement2",
        CMD_AUTH_CONSUME_CODE => "consumecode",
        CMD_AUTH_PASSWORD_FORGOT => "passwordForgot",
        CMD_AUTH_GET_PRIVACY_POLICY_CONTENT => "getPrivacyPolicyContent",
        CMD_AUTH_LIST_PERSONA_ENTITLEMENTS2 => "listPersonaEntitlements2",
        CMD_AUTH_CHECK_AGE_REQ => "checkAgeReq",
        CMD_AUTH_GET_OPT_IN => "getOptIn",
        CMD_AUTH_ENABLE_OPT_IN => "enableOptIn",
        CMD_AUTH_DISABLE_OPT_IN => "disableOptIn",
        CMD_AUTH_EXPRESS_LOGIN => "expressLogin",
        CMD_AUTH_LOGOUT => "logout",
        CMD_AUTH_GET_PERSONA => "getPersona",
        CMD_AUTH_LIST_PERSONAS => "listPersonas",
        CMD_AUTH_EXPRESS_CREATE_ACCOUNT => "expressCreateAccount",
        CMD_AUTH_XBOX_CREATE_ACCOUNT => "xboxCreateAccount",
        CMD_AUTH_ORIGIN_LOGIN => "originLogin",
        CMD_AUTH_XBOX_ASSOCIATE_ACCOUNT => "xboxAssociateAccount",
        CMD_AUTH_XBOX_PRE_LOGIN => "xboxPreLogin",
        CMD_AUTH_XBOX_LOGIN => "xboxLogin",
        CMD_AUTH_PS3_CREATE_ACCOUNT => "ps3CreateAccount",
        CMD_AUTH_PS3_ASSOCIATE_ACCOUNT => "ps3AssociateAccount",
        CMD_AUTH_PS3_PRE_LOGIN => "ps3PreLogin",
        CMD_AUTH_PS3_LOGIN => "ps3Login",
        CMD_AUTH_VALIDATE_SESSION_KEY => "validateSessionKey",
        CMD_AUTH_CREATE_WAL_USER_SESSION => "createWalUserSession",
        CMD_AUTH_ACCEPT_LEGAL_DOCS => "acceptLegalDocs",
        CMD_AUTH_GET_EMAIL_OPT_IN_SETTINGS => "getEmailOptInSettings",
        CMD_AUTH_GET_TERMS_OF_SERVICE_CONTENT => "getTermsOfServiceContent",
        CMD_AUTH_GET_ORIGIN_PERSONA => "getOriginPersona",
        CMD_AUTH_CHECK_EMAIL => "checkEmail",
        CMD_AUTH_GET_PERSONA_NAME_SUGGESTIONS => "getPersonaNameSuggestions",
        CMD_AUTH_GUEST_LOGIN => "guestLogin",
        _ => return None,
    })
}

/// `Blaze::Authentication2::LoginRequest` (`0x0023:10`, carrying Nucleus OAuth `AUTH` code
/// and optional device fields `DVID`/`DVLC`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoginRequest {
    pub auth_code: String,
    pub device_id: Option<String>,
    pub device_locality: Option<i32>,
}

impl LoginRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            auth_code: fields.get_str("AUTH").unwrap_or("").to_owned(),
            device_id: fields.get_str("DVID").map(str::to_owned),
            device_locality: fields.get_i32("DVLC"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new().with_str("AUTH", &self.auth_code);
        if let Some(dvid) = &self.device_id {
            s = s.with_str("DVID", dvid);
        }
        if let Some(dvlc) = self.device_locality {
            s = s.with_i32("DVLC", dvlc);
        }
        s
    }
}

/// Full 6-field Blaze 14.2 `Blaze::Authentication2::LoginRequest` (`AUTH`, `EXTB`, `EXTI`, `ID`,
/// `ITYP`, `TOKN`) covering console external-blob/ID and access-token login flows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleLoginRequest {
    pub auth_code: String,
    pub external_blob: Vec<u8>,
    pub external_id: u64,
    pub id: String,
    pub id_type: String,
    pub access_token: String,
}

impl ConsoleLoginRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            auth_code: fields.get_str("AUTH").unwrap_or("").to_owned(),
            external_blob: fields
                .get_blob("EXTB")
                .map(<[u8]>::to_vec)
                .unwrap_or_default(),
            external_id: fields.get_u64("EXTI").unwrap_or(0),
            id: fields.get_str("ID").unwrap_or("").to_owned(),
            id_type: fields.get_str("ITYP").unwrap_or("").to_owned(),
            access_token: fields.get_str("TOKN").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_str("AUTH", &self.auth_code)
            .with_blob("EXTB", self.external_blob.clone())
            .with_u64("EXTI", self.external_id);
        if !self.id.is_empty() {
            s = s.with_str("ID", &self.id);
        }
        if !self.id_type.is_empty() {
            s = s.with_str("ITYP", &self.id_type);
        }
        if !self.access_token.is_empty() {
            s = s.with_str("TOKN", &self.access_token);
        }
        s
    }
}

/// `Blaze::Authentication2::PersonaDetails` (`DSNM`, `PID`, `PLAT`, optional `EXTI`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonaDetails {
    pub display_name: String,
    pub persona_id: i64,
    pub client_platform: i32,
    pub external_id: Option<u64>,
}

impl PersonaDetails {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            display_name: fields.get_str("DSNM").unwrap_or("").to_owned(),
            persona_id: fields.get_i64("PID").unwrap_or(0),
            client_platform: fields.get_i32("PLAT").unwrap_or(0),
            external_id: fields.get_u64("EXTI"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_str("DSNM", &self.display_name)
            .with_i64("PID", self.persona_id)
            .with_i32("PLAT", self.client_platform);
        if let Some(exti) = self.external_id {
            s = s.with_u64("EXTI", exti);
        }
        s
    }
}

/// `Blaze::Authentication2::SessionInfo` (`1CON`, `BUID`, `FRST`, `KEY`, `LLOG`, `MAIL`, `PDTL`, `UID`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionInfo {
    pub blaze_user_id: i64,
    pub session_key: String,
    pub email: String,
    pub user_id: i64,
    pub is_first_console_login: bool,
    pub is_first_login: bool,
    pub last_login_datetime: i64,
    pub persona_details: PersonaDetails,
}

impl SessionInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_user_id: fields.get_i64("BUID").unwrap_or(0),
            session_key: fields.get_str("KEY").unwrap_or("").to_owned(),
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            user_id: fields.get_i64("UID").unwrap_or(0),
            is_first_console_login: fields.get_bool("1CON").unwrap_or(false),
            is_first_login: fields.get_bool("FRST").unwrap_or(false),
            last_login_datetime: fields.get_i64("LLOG").unwrap_or(0),
            persona_details: fields
                .get_struct("PDTL")
                .map(PersonaDetails::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_bool("1CON", self.is_first_console_login)
            .with_i64("BUID", self.blaze_user_id)
            .with_bool("FRST", self.is_first_login)
            .with_str("KEY", &self.session_key)
            .with_i64("LLOG", self.last_login_datetime)
            .with_str("MAIL", &self.email)
            .with_struct("PDTL", self.persona_details.encode_tdf())
            .with_i64("UID", self.user_id)
    }
}

/// Build `Blaze::Authentication2::LoginResponse` (`ANON`, `NTOS`, `SESS`, `SPAM`, `UNDR`).
pub fn build_login_response(login_info: TdfStruct) -> TdfStruct {
    TdfStruct::new()
        .with_bool("ANON", false)
        .with_bool("NTOS", false)
        .with_struct("SESS", login_info)
        .with_bool("SPAM", true)
        .with_bool("UNDR", false)
}

#[derive(Debug, Clone)]
pub struct EntitlementParams<'a> {
    pub id: u64,
    pub persona_id: i64,
    pub group_name: &'a str,
    pub tag: &'a str,
    pub product_id: &'a str,
    pub project_id: &'a str,
    pub grant_day: &'a str,
}

/// Build `Blaze::Authentication::Entitlement`.
pub fn build_entitlement(params: &EntitlementParams<'_>) -> TdfStruct {
    TdfStruct::new()
        .with_str("DEVI", "")
        .with_str("GDAY", params.grant_day)
        .with_str("GNAM", params.group_name)
        .with_u64("ID", params.id)
        .with_bool("ISCO", false)
        .with_i64("PID", params.persona_id)
        .with_str("PJID", params.project_id)
        .with_i64("PRCA", 0)
        .with_str("PRID", params.product_id)
        .with_i64("STAT", 1) // ACTIVE
        .with_i64("STRC", 0)
        .with_str("TAG", params.tag)
        .with_str("TDAY", "")
        .with_i64("TYPE", 1)
        .with_u64("UCNT", 0)
        .with_u64("VER", 0)
}
