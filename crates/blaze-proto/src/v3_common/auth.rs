//! Blaze 3.15 `Authentication` (`0x0001`) command IDs, error codes, request parsers, and TDF builders.

use crate::heat2::{TdfStruct, TdfValue, WireType};

/// Tri-state `int8_t` unset sentinel (`-1`) used by `AccountInfo` (`GOPT`, `TPOT`) and
/// `UpdateAccountRequest` (`OPT1`, `OPT3`).
pub const TRI_STATE_UNSET: i8 = -1;

/// Default `ListUserEntitlements2Request.EPSN` page number (`1`).
pub const DEFAULT_ENTITLEMENTS_PAGE_NO: u16 = 1;
/// Default `ListUserEntitlements2Request.EPSZ` page size (`50`).
pub const DEFAULT_ENTITLEMENTS_PAGE_SIZE: u16 = 50;

pub const CMD_CREATE_ACCOUNT: u16 = 10;
pub const CMD_UPDATE_ACCOUNT: u16 = 20;
pub const CMD_UPDATE_PARENTAL_EMAIL: u16 = 28;
pub const CMD_LIST_USER_ENTITLEMENTS2: u16 = 29;
pub const CMD_GET_ACCOUNT: u16 = 30;
pub const CMD_GRANT_ENTITLEMENT: u16 = 31;
pub const CMD_LIST_ENTITLEMENTS: u16 = 32;
pub const CMD_HAS_ENTITLEMENT: u16 = 33;
pub const CMD_GET_USE_COUNT: u16 = 34;
pub const CMD_DECREMENT_USE_COUNT: u16 = 35;
pub const CMD_GET_AUTH_TOKEN: u16 = 36;
pub const CMD_GET_HANDOFF_TOKEN: u16 = 37;
pub const CMD_GET_PASSWORD_RULES: u16 = 38;
pub const CMD_GRANT_ENTITLEMENT2: u16 = 39;
pub const CMD_LOGIN: u16 = 40;
pub const CMD_ACCEPT_TOS: u16 = 41;
pub const CMD_GET_TOS_INFO: u16 = 42;
pub const CMD_MODIFY_ENTITLEMENT2: u16 = 43;
pub const CMD_CONSUME_CODE: u16 = 44;
pub const CMD_PASSWORD_FORGOT: u16 = 45;
pub const CMD_GET_TERMS_AND_CONDITIONS_CONTENT: u16 = 46;
pub const CMD_GET_PRIVACY_POLICY_CONTENT: u16 = 47;
pub const CMD_LIST_PERSONA_ENTITLEMENTS2: u16 = 48;
pub const CMD_SILENT_LOGIN: u16 = 50;
pub const CMD_CHECK_AGE_REQ: u16 = 51;
pub const CMD_GET_OPT_IN: u16 = 52;
pub const CMD_ENABLE_OPT_IN: u16 = 53;
pub const CMD_DISABLE_OPT_IN: u16 = 54;
pub const CMD_EXPRESS_LOGIN: u16 = 60;
pub const CMD_LOGOUT: u16 = 70;
pub const CMD_CREATE_PERSONA: u16 = 80;
pub const CMD_GET_PERSONA: u16 = 90;
pub const CMD_LIST_PERSONAS: u16 = 100;
pub const CMD_LOGIN_PERSONA: u16 = 110;
pub const CMD_LOGOUT_PERSONA: u16 = 120;
pub const CMD_DELETE_PERSONA: u16 = 140;
pub const CMD_DISABLE_PERSONA: u16 = 141;
pub const CMD_LIST_DEVICE_ACCOUNTS: u16 = 143;
pub const CMD_XBOX_CREATE_ACCOUNT: u16 = 150;
pub const CMD_ORIGIN_LOGIN: u16 = 152;
pub const CMD_XBOX_ASSOCIATE_ACCOUNT: u16 = 160;
pub const CMD_XBOX_LOGIN: u16 = 170;
pub const CMD_PS3_CREATE_ACCOUNT: u16 = 180;
pub const CMD_PS3_ASSOCIATE_ACCOUNT: u16 = 190;
pub const CMD_PS3_LOGIN: u16 = 200;
pub const CMD_VALIDATE_SESSION_KEY: u16 = 210;
pub const CMD_CREATE_WAL_USER_SESSION: u16 = 230;
pub const CMD_ACCEPT_LEGAL_DOCS: u16 = 241;
pub const CMD_GET_LEGAL_DOCS_INFO: u16 = 242;
pub const CMD_GET_TERMS_OF_SERVICE_CONTENT: u16 = 246;
pub const CMD_DEVICE_LOGIN_GUEST: u16 = 300;

/// All 51 standard Blaze 3.15 `Authentication` (`0x0001`) RPC command IDs.
pub const ALL_AUTH_COMMANDS: [u16; 51] = [
    CMD_CREATE_ACCOUNT,
    CMD_UPDATE_ACCOUNT,
    CMD_UPDATE_PARENTAL_EMAIL,
    CMD_LIST_USER_ENTITLEMENTS2,
    CMD_GET_ACCOUNT,
    CMD_GRANT_ENTITLEMENT,
    CMD_LIST_ENTITLEMENTS,
    CMD_HAS_ENTITLEMENT,
    CMD_GET_USE_COUNT,
    CMD_DECREMENT_USE_COUNT,
    CMD_GET_AUTH_TOKEN,
    CMD_GET_HANDOFF_TOKEN,
    CMD_GET_PASSWORD_RULES,
    CMD_GRANT_ENTITLEMENT2,
    CMD_LOGIN,
    CMD_ACCEPT_TOS,
    CMD_GET_TOS_INFO,
    CMD_MODIFY_ENTITLEMENT2,
    CMD_CONSUME_CODE,
    CMD_PASSWORD_FORGOT,
    CMD_GET_TERMS_AND_CONDITIONS_CONTENT,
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
    CMD_LIST_DEVICE_ACCOUNTS,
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
    CMD_GET_LEGAL_DOCS_INFO,
    CMD_GET_TERMS_OF_SERVICE_CONTENT,
    CMD_DEVICE_LOGIN_GUEST,
];

pub fn auth_command_name(id: u16) -> &'static str {
    match id {
        CMD_CREATE_ACCOUNT => "createAccount",
        CMD_UPDATE_ACCOUNT => "updateAccount",
        CMD_UPDATE_PARENTAL_EMAIL => "updateParentalEmail",
        CMD_LIST_USER_ENTITLEMENTS2 => "listUserEntitlements2",
        CMD_GET_ACCOUNT => "getAccount",
        CMD_GRANT_ENTITLEMENT => "grantEntitlement",
        CMD_LIST_ENTITLEMENTS => "listEntitlements",
        CMD_HAS_ENTITLEMENT => "hasEntitlement",
        CMD_GET_USE_COUNT => "getUseCount",
        CMD_DECREMENT_USE_COUNT => "decrementUseCount",
        CMD_GET_AUTH_TOKEN => "getAuthToken",
        CMD_GET_HANDOFF_TOKEN => "getHandoffToken",
        CMD_GET_PASSWORD_RULES => "getPasswordRules",
        CMD_GRANT_ENTITLEMENT2 => "grantEntitlement2",
        CMD_LOGIN => "login",
        CMD_ACCEPT_TOS => "acceptTos",
        CMD_GET_TOS_INFO => "getTosInfo",
        CMD_MODIFY_ENTITLEMENT2 => "modifyEntitlement2",
        CMD_CONSUME_CODE => "consumecode",
        CMD_PASSWORD_FORGOT => "passwordForgot",
        CMD_GET_TERMS_AND_CONDITIONS_CONTENT => "getTermsAndConditionsContent",
        CMD_GET_PRIVACY_POLICY_CONTENT => "getPrivacyPolicyContent",
        CMD_LIST_PERSONA_ENTITLEMENTS2 => "listPersonaEntitlements2",
        CMD_SILENT_LOGIN => "silentLogin",
        CMD_CHECK_AGE_REQ => "checkAgeReq",
        CMD_GET_OPT_IN => "getOptIn",
        CMD_ENABLE_OPT_IN => "enableOptIn",
        CMD_DISABLE_OPT_IN => "disableOptIn",
        CMD_EXPRESS_LOGIN => "expressLogin",
        CMD_LOGOUT => "logout",
        CMD_CREATE_PERSONA => "createPersona",
        CMD_GET_PERSONA => "getPersona",
        CMD_LIST_PERSONAS => "listPersonas",
        CMD_LOGIN_PERSONA => "loginPersona",
        CMD_LOGOUT_PERSONA => "logoutPersona",
        CMD_DELETE_PERSONA => "deletePersona",
        CMD_DISABLE_PERSONA => "disablePersona",
        CMD_LIST_DEVICE_ACCOUNTS => "listDeviceAccounts",
        CMD_XBOX_CREATE_ACCOUNT => "xboxCreateAccount",
        CMD_ORIGIN_LOGIN => "originLogin",
        CMD_XBOX_ASSOCIATE_ACCOUNT => "xboxAssociateAccount",
        CMD_XBOX_LOGIN => "xboxLogin",
        CMD_PS3_CREATE_ACCOUNT => "ps3CreateAccount",
        CMD_PS3_ASSOCIATE_ACCOUNT => "ps3AssociateAccount",
        CMD_PS3_LOGIN => "ps3Login",
        CMD_VALIDATE_SESSION_KEY => "validateSessionKey",
        CMD_CREATE_WAL_USER_SESSION => "createWalUserSession",
        CMD_ACCEPT_LEGAL_DOCS => "acceptLegalDocs",
        CMD_GET_LEGAL_DOCS_INFO => "getLegalDocsInfo",
        CMD_GET_TERMS_OF_SERVICE_CONTENT => "getTermsOfServiceContent",
        CMD_DEVICE_LOGIN_GUEST => "deviceLoginGuest",
        _ => "unknownAuthenticationCommand",
    }
}

pub const ERR_AUTH_TOS_REQUIRED: u16 = 0x0002;
pub const ERR_AUTH_INVALID_COUNTRY: u16 = 0x000A;
pub const ERR_AUTH_INVALID_USER: u16 = 0x000B;
pub const ERR_AUTH_INVALID_PASSWORD: u16 = 0x000C;
pub const ERR_AUTH_INVALID_TOKEN: u16 = 0x000D;
pub const ERR_AUTH_EXPIRED_TOKEN: u16 = 0x000E;
pub const ERR_AUTH_EXISTS: u16 = 0x000F;
pub const ERR_AUTH_TOO_YOUNG: u16 = 0x0010;
pub const ERR_AUTH_NO_ACCOUNT: u16 = 0x0011;
pub const ERR_AUTH_PERSONA_NOT_FOUND: u16 = 0x0012;
pub const ERR_AUTH_PERSONA_INACTIVE: u16 = 0x0013;
pub const ERR_AUTH_INVALID_PMAIL: u16 = 0x0014;
pub const ERR_AUTH_INVALID_FIELD: u16 = 0x0015;
pub const ERR_AUTH_INVALID_EMAIL: u16 = 0x0016;
pub const ERR_AUTH_INVALID_STATUS: u16 = 0x0017;
pub const ERR_AUTH_INVALID_SESSION_KEY: u16 = 0x001F;
pub const ERR_AUTH_PERSONA_BANNED: u16 = 0x0020;
pub const ERR_AUTH_INVALID_PERSONA: u16 = 0x0021;
pub const ERR_AUTH_CURRENT_PASSWORD_REQUIRED: u16 = 0x0022;
pub const ERR_AUTH_INV_MASTER: u16 = 0x0028;
pub const ERR_AUTH_DEACTIVATED: u16 = 0x0029;
pub const ERR_AUTH_PENDING: u16 = 0x002A;
pub const ERR_AUTH_BANNED: u16 = 0x002B;
pub const ERR_AUTH_DISABLED: u16 = 0x002C;
pub const ERR_AUTH_NEED_PCCDKEY: u16 = 0x0032;
pub const ERR_AUTH_CODE_ALREADY_USED: u16 = 0x0033;
pub const ERR_AUTH_INVALID_CODE: u16 = 0x0034;
pub const ERR_AUTH_CODE_ALREADY_DISABLED: u16 = 0x0035;
pub const ERR_AUTH_NO_ASSOCIATED_PRODUCT: u16 = 0x0036;
pub const ERR_AUTH_INVALID_MAPPING_ERROR: u16 = 0x0037;
pub const ERR_AUTH_NO_SUCH_GROUP_NAME: u16 = 0x0038;
pub const ERR_AUTH_MISSING_PERSONAID: u16 = 0x0039;
pub const ERR_AUTH_USER_DOES_NOT_MATCH_PERSONA: u16 = 0x003A;
pub const ERR_AUTH_WHITELIST: u16 = 0x003B;
pub const ERR_AUTH_LINK_PERSONA: u16 = 0x003C;
pub const ERR_AUTH_NO_SUCH_GROUP: u16 = 0x003D;
pub const ERR_AUTH_NO_SUCH_ENTITLEMENT: u16 = 0x003F;
pub const ERR_AUTH_GROUP_NAME_DOES_NOT_MATCH: u16 = 0x0040;
pub const ERR_AUTH_DEVICE_ID_ALREADY_USED: u16 = 0x0041;
pub const ERR_AUTH_USECOUNT_ZERO: u16 = 0x0042;
pub const ERR_AUTH_ENTITLEMENT_TAG_EMPTY: u16 = 0x0043;
pub const ERR_AUTH_ENTITLEMENT_OTHER: u16 = 0x0044;
pub const ERR_AUTH_GROUPNAME_REQUIRED: u16 = 0x0046;
pub const ERR_AUTH_GROUPNAME_INVALID: u16 = 0x0047;
pub const ERR_AUTH_PAGESIZE_TOO_BIG: u16 = 0x0048;
pub const ERR_AUTH_PAGESIZE_ZERO: u16 = 0x0049;
pub const ERR_AUTH_ENTITLEMENT_TAG_REQUIRED: u16 = 0x004A;
pub const ERR_AUTH_PAGENO_ZERO: u16 = 0x004B;
pub const ERR_AUTH_MODIFIED_STATUS_INVALID: u16 = 0x004C;
pub const ERR_AUTH_USECOUNT_INCREMENT: u16 = 0x004D;
pub const ERR_AUTH_TERMINATION_INVALID: u16 = 0x004E;
pub const ERR_AUTH_EXCEED_PSU_LIMIT_TRIAL: u16 = 0x0050;
pub const ERR_AUTH_OPTIN_NAME_REQUIRED: u16 = 0x0051;
pub const ERR_AUTH_INVALID_OPTIN: u16 = 0x0052;
pub const ERR_AUTH_OPTIN_MISMATCH: u16 = 0x0053;
pub const ERR_AUTH_NO_SUCH_OPTIN: u16 = 0x0054;
pub const ERR_AUTH_AUTHID_REQUIRED: u16 = 0x0055;
pub const ERR_AUTH_PERSONA_EXTREFID_REQUIRED: u16 = 0x0056;
pub const ERR_AUTH_SOURCE_REQUIRED: u16 = 0x0057;
pub const ERR_AUTH_APPLICATION_REQUIRED: u16 = 0x0058;
pub const ERR_AUTH_TOKEN_REQUIRED: u16 = 0x0059;
pub const ERR_AUTH_PARAMETER_TOO_LENGTH: u16 = 0x005A;
pub const ERR_AUTH_NO_SUCH_PERSONA_REFERENCE: u16 = 0x005B;
pub const ERR_AUTH_EXTERNAL_AUTH_EXISTS: u16 = 0x005C;
pub const ERR_AUTH_INVALID_SOURCE: u16 = 0x005D;
pub const ERR_AUTH_NO_SUCH_AUTH_DATA: u16 = 0x005E;
pub const ERR_AUTH_USER_INACTIVE: u16 = 0x0065;
pub const ERR_AUTH_UNEXPECTED_ACTIVATION: u16 = 0x0066;
pub const ERR_AUTH_NAME_MISMATCH: u16 = 0x0067;
pub const ERR_AUTH_INVALID_PS3_TICKET: u16 = 0x0068;
pub const ERR_AUTH_INVALID_NAMESPACE: u16 = 0x0069;
pub const ERR_AUTH_EXPIRED_PS3_TICKET: u16 = 0x006A;
pub const ERR_AUTH_FIELD_INVALID_CHARS: u16 = 0x00C9;
pub const ERR_AUTH_FIELD_TOO_SHORT: u16 = 0x00CA;
pub const ERR_AUTH_FIELD_TOO_LONG: u16 = 0x00CB;
pub const ERR_AUTH_FIELD_MUST_BEGIN_WITH_LETTER: u16 = 0x00CC;
pub const ERR_AUTH_FIELD_MISSING: u16 = 0x00CD;
pub const ERR_AUTH_FIELD_INVALID: u16 = 0x00CE;
pub const ERR_AUTH_FIELD_NOT_ALLOWED: u16 = 0x00CF;
pub const ERR_AUTH_FIELD_NEEDS_SPECIAL_CHARS: u16 = 0x00D0;
pub const ERR_AUTH_FIELD_ALREADY_EXISTS: u16 = 0x00D1;
pub const ERR_AUTH_FIELD_NEEDS_CONSENT: u16 = 0x00D2;
pub const ERR_AUTH_FIELD_TOO_YOUNG: u16 = 0x00D3;
pub const ERR_AUTH_TOO_MANY_PERSONA_FOR_NAMESPACE: u16 = 0x012C;

/// All 84 Blaze 3.15 `Authentication` (`0x0001`) component error codes.
pub const ALL_AUTH_ERRORS: [u16; 84] = [
    ERR_AUTH_TOS_REQUIRED,
    ERR_AUTH_INVALID_COUNTRY,
    ERR_AUTH_INVALID_USER,
    ERR_AUTH_INVALID_PASSWORD,
    ERR_AUTH_INVALID_TOKEN,
    ERR_AUTH_EXPIRED_TOKEN,
    ERR_AUTH_EXISTS,
    ERR_AUTH_TOO_YOUNG,
    ERR_AUTH_NO_ACCOUNT,
    ERR_AUTH_PERSONA_NOT_FOUND,
    ERR_AUTH_PERSONA_INACTIVE,
    ERR_AUTH_INVALID_PMAIL,
    ERR_AUTH_INVALID_FIELD,
    ERR_AUTH_INVALID_EMAIL,
    ERR_AUTH_INVALID_STATUS,
    ERR_AUTH_INVALID_SESSION_KEY,
    ERR_AUTH_PERSONA_BANNED,
    ERR_AUTH_INVALID_PERSONA,
    ERR_AUTH_CURRENT_PASSWORD_REQUIRED,
    ERR_AUTH_INV_MASTER,
    ERR_AUTH_DEACTIVATED,
    ERR_AUTH_PENDING,
    ERR_AUTH_BANNED,
    ERR_AUTH_DISABLED,
    ERR_AUTH_NEED_PCCDKEY,
    ERR_AUTH_CODE_ALREADY_USED,
    ERR_AUTH_INVALID_CODE,
    ERR_AUTH_CODE_ALREADY_DISABLED,
    ERR_AUTH_NO_ASSOCIATED_PRODUCT,
    ERR_AUTH_INVALID_MAPPING_ERROR,
    ERR_AUTH_NO_SUCH_GROUP_NAME,
    ERR_AUTH_MISSING_PERSONAID,
    ERR_AUTH_USER_DOES_NOT_MATCH_PERSONA,
    ERR_AUTH_WHITELIST,
    ERR_AUTH_LINK_PERSONA,
    ERR_AUTH_NO_SUCH_GROUP,
    ERR_AUTH_NO_SUCH_ENTITLEMENT,
    ERR_AUTH_GROUP_NAME_DOES_NOT_MATCH,
    ERR_AUTH_DEVICE_ID_ALREADY_USED,
    ERR_AUTH_USECOUNT_ZERO,
    ERR_AUTH_ENTITLEMENT_TAG_EMPTY,
    ERR_AUTH_ENTITLEMENT_OTHER,
    ERR_AUTH_GROUPNAME_REQUIRED,
    ERR_AUTH_GROUPNAME_INVALID,
    ERR_AUTH_PAGESIZE_TOO_BIG,
    ERR_AUTH_PAGESIZE_ZERO,
    ERR_AUTH_ENTITLEMENT_TAG_REQUIRED,
    ERR_AUTH_PAGENO_ZERO,
    ERR_AUTH_MODIFIED_STATUS_INVALID,
    ERR_AUTH_USECOUNT_INCREMENT,
    ERR_AUTH_TERMINATION_INVALID,
    ERR_AUTH_EXCEED_PSU_LIMIT_TRIAL,
    ERR_AUTH_OPTIN_NAME_REQUIRED,
    ERR_AUTH_INVALID_OPTIN,
    ERR_AUTH_OPTIN_MISMATCH,
    ERR_AUTH_NO_SUCH_OPTIN,
    ERR_AUTH_AUTHID_REQUIRED,
    ERR_AUTH_PERSONA_EXTREFID_REQUIRED,
    ERR_AUTH_SOURCE_REQUIRED,
    ERR_AUTH_APPLICATION_REQUIRED,
    ERR_AUTH_TOKEN_REQUIRED,
    ERR_AUTH_PARAMETER_TOO_LENGTH,
    ERR_AUTH_NO_SUCH_PERSONA_REFERENCE,
    ERR_AUTH_EXTERNAL_AUTH_EXISTS,
    ERR_AUTH_INVALID_SOURCE,
    ERR_AUTH_NO_SUCH_AUTH_DATA,
    ERR_AUTH_USER_INACTIVE,
    ERR_AUTH_UNEXPECTED_ACTIVATION,
    ERR_AUTH_NAME_MISMATCH,
    ERR_AUTH_INVALID_PS3_TICKET,
    ERR_AUTH_INVALID_NAMESPACE,
    ERR_AUTH_EXPIRED_PS3_TICKET,
    ERR_AUTH_FIELD_INVALID_CHARS,
    ERR_AUTH_FIELD_TOO_SHORT,
    ERR_AUTH_FIELD_TOO_LONG,
    ERR_AUTH_FIELD_MUST_BEGIN_WITH_LETTER,
    ERR_AUTH_FIELD_MISSING,
    ERR_AUTH_FIELD_INVALID,
    ERR_AUTH_FIELD_NOT_ALLOWED,
    ERR_AUTH_FIELD_NEEDS_SPECIAL_CHARS,
    ERR_AUTH_FIELD_ALREADY_EXISTS,
    ERR_AUTH_FIELD_NEEDS_CONSENT,
    ERR_AUTH_FIELD_TOO_YOUNG,
    ERR_AUTH_TOO_MANY_PERSONA_FOR_NAMESPACE,
];

pub fn auth_error_name(err: u16) -> &'static str {
    match err {
        ERR_AUTH_TOS_REQUIRED => "AUTH_ERR_TOS_REQUIRED",
        ERR_AUTH_INVALID_COUNTRY => "AUTH_ERR_INVALID_COUNTRY",
        ERR_AUTH_INVALID_USER => "AUTH_ERR_INVALID_USER",
        ERR_AUTH_INVALID_PASSWORD => "AUTH_ERR_INVALID_PASSWORD",
        ERR_AUTH_INVALID_TOKEN => "AUTH_ERR_INVALID_TOKEN",
        ERR_AUTH_EXPIRED_TOKEN => "AUTH_ERR_EXPIRED_TOKEN",
        ERR_AUTH_EXISTS => "AUTH_ERR_EXISTS",
        ERR_AUTH_TOO_YOUNG => "AUTH_ERR_TOO_YOUNG",
        ERR_AUTH_NO_ACCOUNT => "AUTH_ERR_NO_ACCOUNT",
        ERR_AUTH_PERSONA_NOT_FOUND => "AUTH_ERR_PERSONA_NOT_FOUND",
        ERR_AUTH_PERSONA_INACTIVE => "AUTH_ERR_PERSONA_INACTIVE",
        ERR_AUTH_INVALID_PMAIL => "AUTH_ERR_INVALID_PMAIL",
        ERR_AUTH_INVALID_FIELD => "AUTH_ERR_INVALID_FIELD",
        ERR_AUTH_INVALID_EMAIL => "AUTH_ERR_INVALID_EMAIL",
        ERR_AUTH_INVALID_STATUS => "AUTH_ERR_INVALID_STATUS",
        ERR_AUTH_INVALID_SESSION_KEY => "AUTH_ERR_INVALID_SESSION_KEY",
        ERR_AUTH_PERSONA_BANNED => "AUTH_ERR_PERSONA_BANNED",
        ERR_AUTH_INVALID_PERSONA => "AUTH_ERR_INVALID_PERSONA",
        ERR_AUTH_CURRENT_PASSWORD_REQUIRED => "AUTH_ERR_CURRENT_PASSWORD_REQUIRED",
        ERR_AUTH_INV_MASTER => "AUTH_ERR_INV_MASTER",
        ERR_AUTH_DEACTIVATED => "AUTH_ERR_DEACTIVATED",
        ERR_AUTH_PENDING => "AUTH_ERR_PENDING",
        ERR_AUTH_BANNED => "AUTH_ERR_BANNED",
        ERR_AUTH_DISABLED => "AUTH_ERR_DISABLED",
        ERR_AUTH_NEED_PCCDKEY => "AUTH_ERR_NEED_PCCDKEY",
        ERR_AUTH_CODE_ALREADY_USED => "AUTH_ERR_CODE_ALREADY_USED",
        ERR_AUTH_INVALID_CODE => "AUTH_ERR_INVALID_CODE",
        ERR_AUTH_CODE_ALREADY_DISABLED => "AUTH_ERR_CODE_ALREADY_DISABLED",
        ERR_AUTH_NO_ASSOCIATED_PRODUCT => "AUTH_ERR_NO_ASSOCIATED_PRODUCT",
        ERR_AUTH_INVALID_MAPPING_ERROR => "AUTH_ERR_INVALID_MAPPING_ERROR",
        ERR_AUTH_NO_SUCH_GROUP_NAME => "AUTH_ERR_NO_SUCH_GROUP_NAME",
        ERR_AUTH_MISSING_PERSONAID => "AUTH_ERR_MISSING_PERSONAID",
        ERR_AUTH_USER_DOES_NOT_MATCH_PERSONA => "AUTH_ERR_USER_DOES_NOT_MATCH_PERSONA",
        ERR_AUTH_WHITELIST => "AUTH_ERR_WHITELIST",
        ERR_AUTH_LINK_PERSONA => "AUTH_ERR_LINK_PERSONA",
        ERR_AUTH_NO_SUCH_GROUP => "AUTH_ERR_NO_SUCH_GROUP",
        ERR_AUTH_NO_SUCH_ENTITLEMENT => "AUTH_ERR_NO_SUCH_ENTITLEMENT",
        ERR_AUTH_GROUP_NAME_DOES_NOT_MATCH => "AUTH_ERR_GROUP_NAME_DOES_NOT_MATCH",
        ERR_AUTH_DEVICE_ID_ALREADY_USED => "AUTH_ERR_DEVICE_ID_ALREADY_USED",
        ERR_AUTH_USECOUNT_ZERO => "AUTH_ERR_USECOUNT_ZERO",
        ERR_AUTH_ENTITLEMENT_TAG_EMPTY => "AUTH_ERR_ENTITLEMETNTAG_EMPTY",
        ERR_AUTH_ENTITLEMENT_OTHER => "AUTH_ERR_ENTITLEMENT_OTHER",
        ERR_AUTH_GROUPNAME_REQUIRED => "AUTH_ERR_GROUPNAME_REQUIRED",
        ERR_AUTH_GROUPNAME_INVALID => "AUTH_ERR_GROUPNAME_INVALID",
        ERR_AUTH_PAGESIZE_TOO_BIG => "AUTH_ERR_PAGESIZE_TOO_BIG",
        ERR_AUTH_PAGESIZE_ZERO => "AUTH_ERR_PAGESIZE_ZERO",
        ERR_AUTH_ENTITLEMENT_TAG_REQUIRED => "AUTH_ERR_ENTITLEMENT_TAG_REQUIRED",
        ERR_AUTH_PAGENO_ZERO => "AUTH_ERR_PAGENO_ZERO",
        ERR_AUTH_MODIFIED_STATUS_INVALID => "AUTH_ERR_MODIFIED_STATUS_INVALID",
        ERR_AUTH_USECOUNT_INCREMENT => "AUTH_ERR_USECOUNT_INCREMENT",
        ERR_AUTH_TERMINATION_INVALID => "AUTH_ERR_TERMINATION_INVALID",
        ERR_AUTH_EXCEED_PSU_LIMIT_TRIAL => "AUTH_ERR_EXCEED_PSU_LIMIT_TRIAL",
        ERR_AUTH_OPTIN_NAME_REQUIRED => "AUTH_ERR_OPTIN_NAME_REQUIRED",
        ERR_AUTH_INVALID_OPTIN => "AUTH_ERR_INVALID_OPTIN",
        ERR_AUTH_OPTIN_MISMATCH => "AUTH_ERR_OPTIN_MISMATCH",
        ERR_AUTH_NO_SUCH_OPTIN => "AUTH_ERR_NO_SUCH_OPTIN",
        ERR_AUTH_AUTHID_REQUIRED => "AUTH_ERR_AUTHID_REQUIRED",
        ERR_AUTH_PERSONA_EXTREFID_REQUIRED => "AUTH_ERR_PERSONA_EXTREFID_REQUIRED",
        ERR_AUTH_SOURCE_REQUIRED => "AUTH_ERR_SOURCE_REQUIRED",
        ERR_AUTH_APPLICATION_REQUIRED => "AUTH_ERR_APPLICATION_REQUIRED",
        ERR_AUTH_TOKEN_REQUIRED => "AUTH_ERR_TOKEN_REQUIRED",
        ERR_AUTH_PARAMETER_TOO_LENGTH => "AUTH_ERR_PARAMETER_TOO_LENGTH",
        ERR_AUTH_NO_SUCH_PERSONA_REFERENCE => "AUTH_ERR_NO_SUCH_PERSONA_REFERENCE",
        ERR_AUTH_EXTERNAL_AUTH_EXISTS => "AUTH_ERR_EXTERNAL_AUTH_EXISTS",
        ERR_AUTH_INVALID_SOURCE => "AUTH_ERR_INVALID_SOURCE",
        ERR_AUTH_NO_SUCH_AUTH_DATA => "AUTH_ERR_NO_SUCH_AUTH_DATA",
        ERR_AUTH_USER_INACTIVE => "AUTH_ERR_USER_INACTIVE",
        ERR_AUTH_UNEXPECTED_ACTIVATION => "AUTH_ERR_UNEXPECTED_ACTIVATION",
        ERR_AUTH_NAME_MISMATCH => "AUTH_ERR_NAME_MISMATCH",
        ERR_AUTH_INVALID_PS3_TICKET => "AUTH_ERR_INVALID_PS3_TICKET",
        ERR_AUTH_INVALID_NAMESPACE => "AUTH_ERR_INVALID_NAMESPACE",
        ERR_AUTH_EXPIRED_PS3_TICKET => "AUTH_ERR_EXPIRED_PS3_TICKET",
        ERR_AUTH_FIELD_INVALID_CHARS => "AUTH_ERR_FIELD_INVALID_CHARS",
        ERR_AUTH_FIELD_TOO_SHORT => "AUTH_ERR_FIELD_TOO_SHORT",
        ERR_AUTH_FIELD_TOO_LONG => "AUTH_ERR_FIELD_TOO_LONG",
        ERR_AUTH_FIELD_MUST_BEGIN_WITH_LETTER => "AUTH_ERR_FIELD_MUST_BEGIN_WITH_LETTER",
        ERR_AUTH_FIELD_MISSING => "AUTH_ERR_FIELD_MISSING",
        ERR_AUTH_FIELD_INVALID => "AUTH_ERR_FIELD_INVALID",
        ERR_AUTH_FIELD_NOT_ALLOWED => "AUTH_ERR_FIELD_NOT_ALLOWED",
        ERR_AUTH_FIELD_NEEDS_SPECIAL_CHARS => "AUTH_ERR_FIELD_NEEDS_SPECIAL_CHARS",
        ERR_AUTH_FIELD_ALREADY_EXISTS => "AUTH_ERR_FIELD_ALREADY_EXISTS",
        ERR_AUTH_FIELD_NEEDS_CONSENT => "AUTH_ERR_FIELD_NEEDS_CONSENT",
        ERR_AUTH_FIELD_TOO_YOUNG => "AUTH_ERR_FIELD_TOO_YOUNG",
        ERR_AUTH_TOO_MANY_PERSONA_FOR_NAMESPACE => "AUTH_ERR_TOO_MANY_PERSONA_FOR_NAMESPACE",
        _ => "AUTH_ERR_UNKNOWN",
    }
}

/// `Blaze::ExternalSystemId` (`PDTL.XTYP`) values used in Blaze 3.9–3.15.
pub const EXT_TYPE_NONE: i32 = 0;
pub const EXT_TYPE_XBOX: i32 = 1;
pub const EXT_TYPE_PS3: i32 = 2;

#[derive(Debug, Clone)]
pub struct SessionInfoParams {
    pub blaze_id: i64,
    pub account_id: i64,
    pub persona_name: String,
    pub session_key: String,
    pub email: String,
    pub now_secs: i64,
    pub first_login: bool,
}

impl SessionInfoParams {
    /// Convert into a full typed [`SessionInfo`] (which can then be customized with explicit
    /// `persona_details.status`, `persona_details.ext_type`, distinct `persona_details.persona_id`,
    /// or a distinct 64-bit `persona_details.ext_id`).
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
                status: 0,
                ext_id: self.account_id as u64,
                ext_type: EXT_TYPE_NONE,
            },
            account_id: self.account_id,
        }
    }
}

/// `Blaze::Authentication::PersonaDetails` (`DSNM[256]`, `LAST: u32`, `PID: i64`, `STAS: i32`, `XREF: u64`, `XTYP: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonaDetails {
    pub display_name: String,
    pub last_authenticated: u32,
    pub persona_id: i64,
    pub status: i32,
    pub ext_id: u64,
    pub ext_type: i32,
}

impl PersonaDetails {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("DSNM", &self.display_name, 256)
            .with_u32("LAST", self.last_authenticated)
            .with_i64("PID", self.persona_id)
            .with_i32("STAS", self.status)
            .with_u64("XREF", self.ext_id)
            .with_i32("XTYP", self.ext_type)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            display_name: fields.get_str("DSNM").unwrap_or("").to_owned(),
            last_authenticated: fields.get_u32("LAST").unwrap_or(0),
            persona_id: fields.get_i64("PID").unwrap_or(0),
            status: fields.get_i32("STAS").unwrap_or(0),
            ext_id: fields.get_u64("XREF").unwrap_or(0),
            ext_type: fields.get_i32("XTYP").unwrap_or(0),
        }
    }
}

/// 7-field Blaze 3.9–3.15 `Blaze::Authentication::SessionInfo`:
/// `BUID: i64`, `FRST: bool`, `KEY[64]`, `LLOG: i64`, `MAIL[256]`, `PDTL: PersonaDetails`,
/// `UID: i64`.
///
/// Supports distinct `blaze_id` (`BUID`), `account_id` (`UID`), `persona_details.persona_id`
/// (`PID`), and 64-bit `persona_details.ext_id` (`XREF`), plus explicit `persona_details.status`
/// (`STAS`) and `persona_details.ext_type` (`XTYP`, e.g. [`EXT_TYPE_PS3`] `= 2`).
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
        TdfStruct::new()
            .with_i64("BUID", self.blaze_id)
            .with_bool("FRST", self.first_login)
            .with_str_capped("KEY", &self.session_key, 64)
            .with_i64("LLOG", self.last_login)
            .with_str_capped("MAIL", &self.email, 256)
            .with_struct("PDTL", self.persona_details.encode_tdf())
            .with_i64("UID", self.account_id)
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

/// Build `Blaze::Authentication::SessionInfo` (`BUID`, `FRST`, `KEY`, `LLOG`, `MAIL`, `PDTL`, `UID`).
pub fn build_session_info(params: &SessionInfoParams) -> TdfStruct {
    params.into_session_info().encode_tdf()
}

/// Typed Blaze 3.9–3.15 `Blaze::Authentication::ConsoleLoginResponse`:
/// encodes the minimal 4-field form (`AGUP`, `NTOS`, `SESS`, `SPAM`) when optional legal-doc
/// fields are `None`, or includes any populated legal-doc tags (`LDHT`, `PRIV`, `THST`, `TSUI`,
/// `TURI`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleLoginResponse {
    pub can_age_up: bool,
    pub needs_tos: bool,
    pub session_info: SessionInfo,
    pub is_of_legal_contact_age: bool,
    pub legal_docs_host: Option<String>,
    pub privacy_policy_uri: Option<String>,
    pub tos_host: Option<String>,
    pub tos_uri_new: Option<String>,
    pub tos_uri: Option<String>,
}

impl ConsoleLoginResponse {
    /// Construct a minimal 4-field (`AGUP`, `NTOS`, `SESS`, `SPAM`) response from a full
    /// [`SessionInfo`] (preserving custom `PDTL.STAS`, `PDTL.XTYP`, `PDTL.PID`, and 64-bit
    /// `PDTL.XREF`).
    pub fn from_session(session_info: SessionInfo) -> Self {
        Self {
            session_info,
            ..Self::default()
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_bool("AGUP", self.can_age_up)
            .with_bool("NTOS", self.needs_tos)
            .with_struct("SESS", self.session_info.encode_tdf())
            .with_bool("SPAM", self.is_of_legal_contact_age);
        if let Some(ref v) = self.legal_docs_host {
            s = s.with_str_capped("LDHT", v, 128);
        }
        if let Some(ref v) = self.privacy_policy_uri {
            s = s.with_str_capped("PRIV", v, 128);
        }
        if let Some(ref v) = self.tos_host {
            s = s.with_str_capped("THST", v, 128);
        }
        if let Some(ref v) = self.tos_uri_new {
            s = s.with_str_capped("TSUI", v, 128);
        }
        if let Some(ref v) = self.tos_uri {
            s = s.with_str_capped("TURI", v, 128);
        }
        s
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            can_age_up: fields.get_bool("AGUP").unwrap_or(false),
            needs_tos: fields.get_bool("NTOS").unwrap_or(false),
            session_info: fields
                .get_struct("SESS")
                .map(SessionInfo::parse)
                .unwrap_or_default(),
            is_of_legal_contact_age: fields.get_bool("SPAM").unwrap_or(false),
            legal_docs_host: fields.get_str("LDHT").map(str::to_owned),
            privacy_policy_uri: fields.get_str("PRIV").map(str::to_owned),
            tos_host: fields.get_str("THST").map(str::to_owned),
            tos_uri_new: fields.get_str("TSUI").map(str::to_owned),
            tos_uri: fields.get_str("TURI").map(str::to_owned),
        }
    }
}

/// Build `Blaze::Authentication::ConsoleLoginResponse` (`AGUP`, `NTOS`, `SESS`, `SPAM`) from a
/// full [`SessionInfo`].
pub fn build_console_login_response_from_session(session: &SessionInfo) -> TdfStruct {
    ConsoleLoginResponse::from_session(session.clone()).encode_tdf()
}

/// Build `Blaze::Authentication::ConsoleLoginResponse` (`AGUP`, `NTOS`, `SESS`, `SPAM`).
pub fn build_console_login_response(params: &SessionInfoParams) -> TdfStruct {
    ConsoleLoginResponse::from_session(params.into_session_info()).encode_tdf()
}

/// Full 9-field `Blaze::Authentication::ConsoleLoginResponse` (and 10-field `FullLoginResponse` with `PCTK`).
#[derive(Debug, Clone)]
pub struct LoginResponseParams {
    pub can_age_up: bool,
    pub legal_docs_host: String,
    pub needs_tos: bool,
    pub privacy_policy_uri: String,
    pub session: SessionInfoParams,
    pub is_of_legal_contact_age: bool,
    pub tos_host: String,
    pub tos_uri_new: String,
    pub tos_uri: String,
    /// `PCTK[1024]` — populated only by `build_full_login_response`.
    pub pc_login_token: String,
}

impl LoginResponseParams {
    pub fn encode_console_login_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_bool("AGUP", self.can_age_up)
            .with_str_capped("LDHT", &self.legal_docs_host, 128)
            .with_bool("NTOS", self.needs_tos)
            .with_str_capped("PRIV", &self.privacy_policy_uri, 128)
            .with_struct("SESS", build_session_info(&self.session))
            .with_bool("SPAM", self.is_of_legal_contact_age)
            .with_str_capped("THST", &self.tos_host, 128)
            .with_str_capped("TSUI", &self.tos_uri_new, 128)
            .with_str_capped("TURI", &self.tos_uri, 128)
    }

    pub fn encode_full_login_tdf(&self) -> TdfStruct {
        self.encode_console_login_tdf()
            .with_str_capped("PCTK", &self.pc_login_token, 1024)
    }
}

/// Complete 17-member `Blaze::Authentication::AccountInfo` (`0x0001:30`).
///
/// Note `GOPT` and `TPOT` are `int8_t` tri-state fields whose Blaze default is `-1` ([`TRI_STATE_UNSET`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInfo {
    pub authentication_method_used: i8,
    pub authentication_source: String,
    pub country: String,
    pub dob: String,
    pub date_created: String,
    pub global_opt_in: i8,
    pub last_auth: String,
    pub language: String,
    pub email: String,
    pub parental_email: String,
    pub reason_code: i32,
    pub status: i32,
    pub email_status: i32,
    pub tos_version: String,
    pub third_party_opt_in: i8,
    pub underage_user: i8,
    pub user_id: i64,
}

impl Default for AccountInfo {
    fn default() -> Self {
        Self {
            authentication_method_used: 0,
            authentication_source: String::new(),
            country: String::new(),
            dob: String::new(),
            date_created: String::new(),
            global_opt_in: TRI_STATE_UNSET,
            last_auth: String::new(),
            language: String::new(),
            email: String::new(),
            parental_email: String::new(),
            reason_code: 0,
            status: 0,
            email_status: 0,
            tos_version: String::new(),
            third_party_opt_in: TRI_STATE_UNSET,
            underage_user: 0,
            user_id: 0,
        }
    }
}

impl AccountInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i8("AMU", self.authentication_method_used)
            .with_str_capped("ASRC", &self.authentication_source, 64)
            .with_str_capped("CO", &self.country, 3)
            .with_str_capped("DOB", &self.dob, 32)
            .with_str_capped("DTCR", &self.date_created, 32)
            .with_i8("GOPT", self.global_opt_in)
            .with_str_capped("LATH", &self.last_auth, 32)
            .with_str_capped("LN", &self.language, 3)
            .with_str_capped("MAIL", &self.email, 256)
            .with_str_capped("PML", &self.parental_email, 256)
            .with_i32("RC", self.reason_code)
            .with_i32("STAS", self.status)
            .with_i32("STAT", self.email_status)
            .with_str_capped("TOSV", &self.tos_version, 8)
            .with_i8("TPOT", self.third_party_opt_in)
            .with_i8("UDU", self.underage_user)
            .with_i64("UID", self.user_id)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            authentication_method_used: fields.get_i8("AMU").unwrap_or(0),
            authentication_source: fields.get_str("ASRC").unwrap_or("").to_owned(),
            country: fields.get_str("CO").unwrap_or("").to_owned(),
            dob: fields.get_str("DOB").unwrap_or("").to_owned(),
            date_created: fields.get_str("DTCR").unwrap_or("").to_owned(),
            global_opt_in: fields.get_i8("GOPT").unwrap_or(TRI_STATE_UNSET),
            last_auth: fields.get_str("LATH").unwrap_or("").to_owned(),
            language: fields.get_str("LN").unwrap_or("").to_owned(),
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            parental_email: fields.get_str("PML").unwrap_or("").to_owned(),
            reason_code: fields.get_i32("RC").unwrap_or(0),
            status: fields.get_i32("STAS").unwrap_or(0),
            email_status: fields.get_i32("STAT").unwrap_or(0),
            tos_version: fields.get_str("TOSV").unwrap_or("").to_owned(),
            third_party_opt_in: fields.get_i8("TPOT").unwrap_or(TRI_STATE_UNSET),
            underage_user: fields.get_i8("UDU").unwrap_or(0),
            user_id: fields.get_i64("UID").unwrap_or(0),
        }
    }
}

/// Build `Blaze::Authentication::AccountInfo` (`0x0001:30`).
pub fn build_account_info(
    account_id: i64,
    asrc: &str,
    country: &str,
    language: &str,
    email: &str,
) -> TdfStruct {
    AccountInfo {
        authentication_source: asrc.to_owned(),
        country: country.to_owned(),
        global_opt_in: 0,
        language: language.to_owned(),
        email: email.to_owned(),
        status: 1,
        email_status: 1,
        third_party_opt_in: 0,
        user_id: account_id,
        ..AccountInfo::default()
    }
    .encode_tdf()
}

/// `Blaze::Authentication::PS3LoginRequest` (`MAIL[256]`, `TCKT: blob`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ps3LoginRequest {
    pub email: String,
    pub ticket: Vec<u8>,
}

impl Ps3LoginRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            ticket: fields.get_blob("TCKT").unwrap_or(&[]).to_vec(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("MAIL", &self.email, 256)
            .with_blob("TCKT", self.ticket.clone())
    }
}

/// `Blaze::Authentication::ExpressLoginRequest` (`MAIL[256]`, `PASS[64]`, `PNAM[256]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExpressLoginRequest {
    pub email: String,
    pub password: String,
    pub persona_name: String,
}

impl ExpressLoginRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            password: fields.get_str("PASS").unwrap_or("").to_owned(),
            persona_name: fields.get_str("PNAM").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("MAIL", &self.email, 256)
            .with_str_capped("PASS", &self.password, 64)
            .with_str_capped("PNAM", &self.persona_name, 256)
    }
}

/// `Blaze::Authentication::DeviceLoginGuestRequest` (`DVID: u64`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceLoginGuestRequest {
    pub device_id: u64,
}

impl DeviceLoginGuestRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            device_id: fields.get_u64("DVID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new().with_u64("DVID", self.device_id)
    }
}

/// `Blaze::Authentication::UserProfileInfo` (`CITY[32]`, `CTRY[32]`, `GNDR: i32`, `STAT[32]`, `STRT[64]`, `ZIP[16]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserProfileInfo {
    pub city: String,
    pub country: String,
    pub gender: i32,
    pub state: String,
    pub street: String,
    pub zip: String,
}

impl UserProfileInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            city: fields.get_str("CITY").unwrap_or("").to_owned(),
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            gender: fields.get_i32("GNDR").unwrap_or(0),
            state: fields.get_str("STAT").unwrap_or("").to_owned(),
            street: fields.get_str("STRT").unwrap_or("").to_owned(),
            zip: fields.get_str("ZIP").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CITY", &self.city, 32)
            .with_str_capped("CTRY", &self.country, 32)
            .with_i32("GNDR", self.gender)
            .with_str_capped("STAT", &self.state, 32)
            .with_str_capped("STRT", &self.street, 64)
            .with_str_capped("ZIP", &self.zip, 16)
    }
}

/// `Blaze::Authentication::CreateAccountParameters` (17 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateAccountParameters {
    pub birth_day: i32,
    pub birth_month: i32,
    pub birth_year: i32,
    pub country: String,
    pub device_id: u64,
    pub is_guest: bool,
    pub language: String,
    pub email: String,
    pub ea_email_opt_in: u8,
    pub third_party_opt_in: u8,
    pub password: String,
    pub persona_name: String,
    pub privacy_policy_uri: String,
    pub parental_email: String,
    pub user_profile: UserProfileInfo,
    pub tos_version: String,
    pub tos_uri: String,
}

impl CreateAccountParameters {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            birth_day: fields.get_i32("BDAY").unwrap_or(0),
            birth_month: fields.get_i32("BMON").unwrap_or(0),
            birth_year: fields.get_i32("BYR").unwrap_or(0),
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            device_id: fields.get_u64("DVID").unwrap_or(0),
            is_guest: fields.get_bool("GEST").unwrap_or(false),
            language: fields.get_str("LANG").unwrap_or("").to_owned(),
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            ea_email_opt_in: fields.get_u8("OPT1").unwrap_or(0),
            third_party_opt_in: fields.get_u8("OPT3").unwrap_or(0),
            password: fields.get_str("PASS").unwrap_or("").to_owned(),
            persona_name: fields.get_str("PNAM").unwrap_or("").to_owned(),
            privacy_policy_uri: fields.get_str("PRIV").unwrap_or("").to_owned(),
            parental_email: fields.get_str("PRNT").unwrap_or("").to_owned(),
            user_profile: fields
                .get_struct("PROF")
                .map(UserProfileInfo::parse)
                .unwrap_or_default(),
            tos_version: fields.get_str("TOSV").unwrap_or("").to_owned(),
            tos_uri: fields.get_str("TSUI").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i32("BDAY", self.birth_day)
            .with_i32("BMON", self.birth_month)
            .with_i32("BYR", self.birth_year)
            .with_str_capped("CTRY", &self.country, 3)
            .with_u64("DVID", self.device_id)
            .with_bool("GEST", self.is_guest)
            .with_str_capped("LANG", &self.language, 3)
            .with_str_capped("MAIL", &self.email, 256)
            .with_u8("OPT1", self.ea_email_opt_in)
            .with_u8("OPT3", self.third_party_opt_in)
            .with_str_capped("PASS", &self.password, 64)
            .with_str_capped("PNAM", &self.persona_name, 256)
            .with_str_capped("PRIV", &self.privacy_policy_uri, 128)
            .with_str_capped("PRNT", &self.parental_email, 256)
            .with_struct("PROF", self.user_profile.encode_tdf())
            .with_str_capped("TOSV", &self.tos_version, 128)
            .with_str_capped("TSUI", &self.tos_uri, 128)
    }
}

/// `Blaze::Authentication::ConsoleCreateAccountRequest` (`CREQ`, `PERS[256]`, `TICK`, `UID`, `XREF`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleCreateAccountRequest {
    pub create_req: CreateAccountParameters,
    pub persona: String,
    pub ticket: Vec<u8>,
    pub user_id: i64,
    pub ext_id: u64,
}

impl ConsoleCreateAccountRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            create_req: fields
                .get_struct("CREQ")
                .map(CreateAccountParameters::parse)
                .unwrap_or_default(),
            persona: fields.get_str("PERS").unwrap_or("").to_owned(),
            ticket: fields.get_blob("TICK").unwrap_or(&[]).to_vec(),
            user_id: fields.get_i64("UID").unwrap_or(0),
            ext_id: fields.get_u64("XREF").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("CREQ", self.create_req.encode_tdf())
            .with_str_capped("PERS", &self.persona, 256)
            .with_blob("TICK", self.ticket.clone())
            .with_i64("UID", self.user_id)
            .with_u64("XREF", self.ext_id)
    }
}

/// `Blaze::Authentication::ConsoleCreateAccountResponse` (`RSLT: i32`, `SESS: SessionInfo`).
pub fn build_console_create_account_response(
    result: i32,
    session: &SessionInfoParams,
) -> TdfStruct {
    build_console_create_account_response_from_session(result, &session.into_session_info())
}

/// `Blaze::Authentication::ConsoleCreateAccountResponse` (`RSLT: i32`, `SESS: SessionInfo`) from
/// a full [`SessionInfo`].
pub fn build_console_create_account_response_from_session(
    result: i32,
    session: &SessionInfo,
) -> TdfStruct {
    TdfStruct::new()
        .with_i32("RSLT", result)
        .with_struct("SESS", session.encode_tdf())
}

/// `Blaze::Authentication::ConsoleAssociateAccountRequest` (`MAIL[256]`, `PASS[64]`, `PERS[256]`, `TICK`, `XREF`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleAssociateAccountRequest {
    pub email: String,
    pub password: String,
    pub persona: String,
    pub ticket: Vec<u8>,
    pub ext_id: u64,
}

impl ConsoleAssociateAccountRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            password: fields.get_str("PASS").unwrap_or("").to_owned(),
            persona: fields.get_str("PERS").unwrap_or("").to_owned(),
            ticket: fields.get_blob("TICK").unwrap_or(&[]).to_vec(),
            ext_id: fields.get_u64("XREF").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("MAIL", &self.email, 256)
            .with_str_capped("PASS", &self.password, 64)
            .with_str_capped("PERS", &self.persona, 256)
            .with_blob("TICK", self.ticket.clone())
            .with_u64("XREF", self.ext_id)
    }
}

/// `Blaze::Authentication::UpdateAccountRequest` (10 fields; `OPT1`/`OPT3` are `int8_t` tri-state defaulting to `-1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAccountRequest {
    pub current_password: String,
    pub country: String,
    pub dob: String,
    pub language: String,
    pub email: String,
    pub ea_email_opt_in: i8,
    pub third_party_opt_in: i8,
    pub password: String,
    pub parental_email: String,
    pub user_id: i64,
}

impl Default for UpdateAccountRequest {
    fn default() -> Self {
        Self {
            current_password: String::new(),
            country: String::new(),
            dob: String::new(),
            language: String::new(),
            email: String::new(),
            ea_email_opt_in: TRI_STATE_UNSET,
            third_party_opt_in: TRI_STATE_UNSET,
            password: String::new(),
            parental_email: String::new(),
            user_id: 0,
        }
    }
}

impl UpdateAccountRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            current_password: fields.get_str("CPWD").unwrap_or("").to_owned(),
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            dob: fields.get_str("DOB").unwrap_or("").to_owned(),
            language: fields.get_str("LANG").unwrap_or("").to_owned(),
            email: fields.get_str("MAIL").unwrap_or("").to_owned(),
            ea_email_opt_in: fields.get_i8("OPT1").unwrap_or(TRI_STATE_UNSET),
            third_party_opt_in: fields.get_i8("OPT3").unwrap_or(TRI_STATE_UNSET),
            password: fields.get_str("PASS").unwrap_or("").to_owned(),
            parental_email: fields.get_str("PRNT").unwrap_or("").to_owned(),
            user_id: fields.get_i64("UID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CPWD", &self.current_password, 64)
            .with_str_capped("CTRY", &self.country, 3)
            .with_str_capped("DOB", &self.dob, 32)
            .with_str_capped("LANG", &self.language, 3)
            .with_str_capped("MAIL", &self.email, 256)
            .with_i8("OPT1", self.ea_email_opt_in)
            .with_i8("OPT3", self.third_party_opt_in)
            .with_str_capped("PASS", &self.password, 64)
            .with_str_capped("PRNT", &self.parental_email, 256)
            .with_i64("UID", self.user_id)
    }
}

/// Build `Blaze::Authentication::UpdateAccountResponse` (`PCTK[1024]`).
pub fn build_update_account_response(pc_login_token: &str) -> TdfStruct {
    TdfStruct::new().with_str_capped("PCTK", pc_login_token, 1024)
}

/// `Blaze::Authentication::ListUserEntitlements2Request` (13 fields; `EPSN` def `1`, `EPSZ` def `50`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListUserEntitlements2Request {
    pub blaze_id: i64,
    pub page_no: u16,
    pub page_size: u16,
    pub entitlement_tag: String,
    pub grant_date: String,
    pub group_name_list: Vec<String>,
    pub has_authorized_persona: bool,
    pub project_id: String,
    pub product_id: String,
    pub recursive_search: bool,
    pub status: i32,
    pub termination_date: String,
    pub entitlement_type: i32,
}

impl Default for ListUserEntitlements2Request {
    fn default() -> Self {
        Self {
            blaze_id: 0,
            page_no: DEFAULT_ENTITLEMENTS_PAGE_NO,
            page_size: DEFAULT_ENTITLEMENTS_PAGE_SIZE,
            entitlement_tag: String::new(),
            grant_date: String::new(),
            group_name_list: Vec::new(),
            has_authorized_persona: false,
            project_id: String::new(),
            product_id: String::new(),
            recursive_search: false,
            status: 0,
            termination_date: String::new(),
            entitlement_type: 0,
        }
    }
}

impl ListUserEntitlements2Request {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
            page_no: fields
                .get_u16("EPSN")
                .unwrap_or(DEFAULT_ENTITLEMENTS_PAGE_NO),
            page_size: fields
                .get_u16("EPSZ")
                .unwrap_or(DEFAULT_ENTITLEMENTS_PAGE_SIZE),
            entitlement_tag: fields.get_str("ETAG").unwrap_or("").to_owned(),
            grant_date: fields.get_str("GDAY").unwrap_or("").to_owned(),
            group_name_list: fields.get_str_list("GNLS"),
            has_authorized_persona: fields.get_bool("HAUP").unwrap_or(false),
            project_id: fields.get_str("PJID").unwrap_or("").to_owned(),
            product_id: fields.get_str("PRID").unwrap_or("").to_owned(),
            recursive_search: fields.get_bool("RECU").unwrap_or(false),
            status: fields.get_i32("STAT").unwrap_or(0),
            termination_date: fields.get_str("TERD").unwrap_or("").to_owned(),
            entitlement_type: fields.get_i32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("BUID", self.blaze_id)
            .with_u16("EPSN", self.page_no)
            .with_u16("EPSZ", self.page_size)
            .with_str_capped("ETAG", &self.entitlement_tag, 64)
            .with_str_capped("GDAY", &self.grant_date, 32)
            .with_str_list("GNLS", self.group_name_list.iter().cloned())
            .with_bool("HAUP", self.has_authorized_persona)
            .with_str_capped("PJID", &self.project_id, 64)
            .with_str_capped("PRID", &self.product_id, 64)
            .with_bool("RECU", self.recursive_search)
            .with_i32("STAT", self.status)
            .with_str_capped("TERD", &self.termination_date, 32)
            .with_i32("TYPE", self.entitlement_type)
    }
}

/// `Blaze::Authentication::Entitlement` (16 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entitlement {
    pub device_uri: String,
    pub grant_date: String,
    pub group_name: String,
    pub id: u64,
    pub is_consumable: bool,
    pub persona_id: i64,
    pub project_id: String,
    pub product_catalog: i32,
    pub product_id: String,
    pub status: i32,
    pub status_reason_code: i32,
    pub entitlement_tag: String,
    pub termination_date: String,
    pub entitlement_type: i32,
    pub use_count: u32,
    pub version: u32,
}

impl Entitlement {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("DEVI", &self.device_uri, 64)
            .with_str_capped("GDAY", &self.grant_date, 32)
            .with_str_capped("GNAM", &self.group_name, 64)
            .with_u64("ID", self.id)
            .with_bool("ISCO", self.is_consumable)
            .with_i64("PID", self.persona_id)
            .with_str_capped("PJID", &self.project_id, 64)
            .with_i32("PRCA", self.product_catalog)
            .with_str_capped("PRID", &self.product_id, 64)
            .with_i32("STAT", self.status)
            .with_i32("STRC", self.status_reason_code)
            .with_str_capped("TAG", &self.entitlement_tag, 128)
            .with_str_capped("TDAY", &self.termination_date, 32)
            .with_i32("TYPE", self.entitlement_type)
            .with_u32("UCNT", self.use_count)
            .with_u32("VER", self.version)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            device_uri: fields.get_str("DEVI").unwrap_or("").to_owned(),
            grant_date: fields.get_str("GDAY").unwrap_or("").to_owned(),
            group_name: fields.get_str("GNAM").unwrap_or("").to_owned(),
            id: fields.get_u64("ID").unwrap_or(0),
            is_consumable: fields.get_bool("ISCO").unwrap_or(false),
            persona_id: fields.get_i64("PID").unwrap_or(0),
            project_id: fields.get_str("PJID").unwrap_or("").to_owned(),
            product_catalog: fields.get_i32("PRCA").unwrap_or(0),
            product_id: fields.get_str("PRID").unwrap_or("").to_owned(),
            status: fields.get_i32("STAT").unwrap_or(0),
            status_reason_code: fields.get_i32("STRC").unwrap_or(0),
            entitlement_tag: fields.get_str("TAG").unwrap_or("").to_owned(),
            termination_date: fields.get_str("TDAY").unwrap_or("").to_owned(),
            entitlement_type: fields.get_i32("TYPE").unwrap_or(0),
            use_count: fields.get_u32("UCNT").unwrap_or(0),
            version: fields.get_u32("VER").unwrap_or(0),
        }
    }
}

/// Build `Blaze::Authentication::Entitlements` (`NLST: list<Entitlement>`).
pub fn build_entitlements_response(entitlements: &[Entitlement]) -> TdfStruct {
    TdfStruct::new().with_list(
        "NLST",
        WireType::Struct,
        entitlements
            .iter()
            .map(|e| TdfValue::Struct(e.encode_tdf()))
            .collect(),
    )
}

/// `Blaze::Authentication::GrantEntitlement2Request` (17 fields; defaults `PERS=1`, `STAT=1`, `TYPE=5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantEntitlement2Request {
    pub blaze_id: i64,
    pub use_count: String,
    pub device_uri: String,
    pub expiration: String,
    pub grant_date: String,
    pub group_name: String,
    pub is_searchable: bool,
    pub managed_lifecycle: bool,
    pub persona_id: i64,
    pub with_persona: bool,
    pub project_id: String,
    pub product_catalog: i32,
    pub product_id: String,
    pub status: i32,
    pub status_reason: i32,
    pub entitlement_tag: String,
    pub entitlement_type: i32,
}

impl Default for GrantEntitlement2Request {
    fn default() -> Self {
        Self {
            blaze_id: 0,
            use_count: String::new(),
            device_uri: String::new(),
            expiration: String::new(),
            grant_date: String::new(),
            group_name: String::new(),
            is_searchable: false,
            managed_lifecycle: false,
            persona_id: 0,
            with_persona: true,
            project_id: String::new(),
            product_catalog: 0,
            product_id: String::new(),
            status: 1,
            status_reason: 0,
            entitlement_tag: String::new(),
            entitlement_type: 5,
        }
    }
}

impl GrantEntitlement2Request {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BUID").unwrap_or(0),
            use_count: fields.get_str("COUN").unwrap_or("").to_owned(),
            device_uri: fields.get_str("DEID").unwrap_or("").to_owned(),
            expiration: fields.get_str("EXPI").unwrap_or("").to_owned(),
            grant_date: fields.get_str("GDAY").unwrap_or("").to_owned(),
            group_name: fields.get_str("GNAM").unwrap_or("").to_owned(),
            is_searchable: fields.get_bool("ISSE").unwrap_or(false),
            managed_lifecycle: fields.get_bool("MALI").unwrap_or(false),
            persona_id: fields.get_i64("PEID").unwrap_or(0),
            with_persona: fields.get_bool("PERS").unwrap_or(true),
            project_id: fields.get_str("PJID").unwrap_or("").to_owned(),
            product_catalog: fields.get_i32("PRCA").unwrap_or(0),
            product_id: fields.get_str("PRID").unwrap_or("").to_owned(),
            status: fields.get_i32("STAT").unwrap_or(1),
            status_reason: fields.get_i32("STRE").unwrap_or(0),
            entitlement_tag: fields.get_str("TAG").unwrap_or("").to_owned(),
            entitlement_type: fields.get_i32("TYPE").unwrap_or(5),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("BUID", self.blaze_id)
            .with_str_capped("COUN", &self.use_count, 32)
            .with_str_capped("DEID", &self.device_uri, 32)
            .with_str_capped("EXPI", &self.expiration, 32)
            .with_str_capped("GDAY", &self.grant_date, 32)
            .with_str_capped("GNAM", &self.group_name, 64)
            .with_bool("ISSE", self.is_searchable)
            .with_bool("MALI", self.managed_lifecycle)
            .with_i64("PEID", self.persona_id)
            .with_bool("PERS", self.with_persona)
            .with_str_capped("PJID", &self.project_id, 64)
            .with_i32("PRCA", self.product_catalog)
            .with_str_capped("PRID", &self.product_id, 64)
            .with_i32("STAT", self.status)
            .with_i32("STRE", self.status_reason)
            .with_str_capped("TAG", &self.entitlement_tag, 64)
            .with_i32("TYPE", self.entitlement_type)
    }
}

/// Build `Blaze::Authentication::GrantEntitlement2Response` (`ENTI`, `ISGR: bool` default `true`).
pub fn build_grant_entitlement2_response(entitlement: &Entitlement, is_granted: bool) -> TdfStruct {
    TdfStruct::new()
        .with_struct("ENTI", entitlement.encode_tdf())
        .with_bool("ISGR", is_granted)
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

/// `Blaze::Authentication::GetTosInfoRequest` / `GetLegalDocsInfoRequest` (`CTRY[3]`, `PTFM[20]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LegalDocQueryRequest {
    pub country: String,
    pub platform: String,
}

impl LegalDocQueryRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            platform: fields.get_str("PTFM").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CTRY", &self.country, 3)
            .with_str_capped("PTFM", &self.platform, 20)
    }
}

/// Build `Blaze::Authentication::GetTosInfoResponse` (`EAMC`, `PMC`, `PRIV[128]`, `THST[128]`, `TURI[128]`).
pub fn build_get_tos_info_response(
    eamc: u32,
    pmc: u32,
    priv_uri: &str,
    tos_host: &str,
    tos_uri: &str,
) -> TdfStruct {
    TdfStruct::new()
        .with_u32("EAMC", eamc)
        .with_u32("PMC", pmc)
        .with_str_capped("PRIV", priv_uri, 128)
        .with_str_capped("THST", tos_host, 128)
        .with_str_capped("TURI", tos_uri, 128)
}

/// Build `Blaze::Authentication::GetLegalDocsInfoResponse` (`EAMC`, `LHST[128]`, `PMC`, `PPUI[128]`, `TSUI[128]`).
pub fn build_get_legal_docs_info_response(
    eamc: u32,
    legal_host: &str,
    pmc: u32,
    privacy_uri: &str,
    tos_uri: &str,
) -> TdfStruct {
    TdfStruct::new()
        .with_u32("EAMC", eamc)
        .with_str_capped("LHST", legal_host, 128)
        .with_u32("PMC", pmc)
        .with_str_capped("PPUI", privacy_uri, 128)
        .with_str_capped("TSUI", tos_uri, 128)
}

/// `Blaze::Authentication::GetLegalDocContentRequest` (`CTRY[3]`, `LANG[3]`, `PTFM[20]`, `TEXT: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetLegalDocContentRequest {
    pub country: String,
    pub language: String,
    pub platform: String,
    pub content_type: i32,
}

impl GetLegalDocContentRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
            language: fields.get_str("LANG").unwrap_or("").to_owned(),
            platform: fields.get_str("PTFM").unwrap_or("").to_owned(),
            content_type: fields.get_i32("TEXT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CTRY", &self.country, 3)
            .with_str_capped("LANG", &self.language, 3)
            .with_str_capped("PTFM", &self.platform, 20)
            .with_i32("TEXT", self.content_type)
    }
}

/// Build `Blaze::Authentication::GetLegalDocContentResponse` (`LDVC[256]`, `TCOL: u32`, `TCOT: unbounded`).
pub fn build_get_legal_doc_content_response(version_uri: &str, content: &str) -> TdfStruct {
    TdfStruct::new()
        .with_str_capped("LDVC", version_uri, 256)
        .with_u32("TCOL", content.len() as u32)
        .with_str("TCOT", content)
}

/// `Blaze::Authentication::AcceptTosRequest` (`TURI[128]`).
pub fn parse_accept_tos_request(fields: &TdfStruct) -> String {
    fields.get_str("TURI").unwrap_or("").to_owned()
}

/// `Blaze::Authentication::AcceptLegalDocsRequest` (`PRIV[128]`, `TSUI[128]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AcceptLegalDocsRequest {
    pub privacy_policy_uri: String,
    pub tos_uri: String,
}

impl AcceptLegalDocsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            privacy_policy_uri: fields.get_str("PRIV").unwrap_or("").to_owned(),
            tos_uri: fields.get_str("TSUI").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("PRIV", &self.privacy_policy_uri, 128)
            .with_str_capped("TSUI", &self.tos_uri, 128)
    }
}

/// `Blaze::Authentication::CheckAgeReqRequest` (`BDAY`, `BMON`, `BYR`, `CTRY[3]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckAgeReqRequest {
    pub birth_day: i32,
    pub birth_month: i32,
    pub birth_year: i32,
    pub country: String,
}

impl CheckAgeReqRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            birth_day: fields.get_i32("BDAY").unwrap_or(0),
            birth_month: fields.get_i32("BMON").unwrap_or(0),
            birth_year: fields.get_i32("BYR").unwrap_or(0),
            country: fields.get_str("CTRY").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i32("BDAY", self.birth_day)
            .with_i32("BMON", self.birth_month)
            .with_i32("BYR", self.birth_year)
            .with_str_capped("CTRY", &self.country, 3)
    }
}

/// Build `Blaze::Authentication::CheckAgeReqResponse` (`ANON: i8`, `PEND: u8`, `SPAM: u8`).
pub fn build_check_age_req_response(anonymous: bool, pending: u8, spam_ok: u8) -> TdfStruct {
    TdfStruct::new()
        .with_bool("ANON", anonymous)
        .with_u8("PEND", pending)
        .with_u8("SPAM", spam_ok)
}

/// Build `Blaze::Authentication::FieldValidateErrorList` (`LIST: list<FieldValidationError { ERR, FLD }>`).
pub fn build_field_validate_error_list(errors: &[(i32, i32)]) -> TdfStruct {
    let items = errors
        .iter()
        .map(|&(err, fld)| {
            TdfValue::Struct(TdfStruct::new().with_i32("ERR", err).with_i32("FLD", fld))
        })
        .collect();
    TdfStruct::new().with_list("LIST", WireType::Struct, items)
}

/// Build `Blaze::Authentication::PasswordRulesInfo` (`MAXS: u16`, `MINS: u16`, `VDCH[256]`).
pub fn build_password_rules_info(min_size: u16, max_size: u16, valid_chars: &str) -> TdfStruct {
    TdfStruct::new()
        .with_u16("MAXS", max_size)
        .with_u16("MINS", min_size)
        .with_str_capped("VDCH", valid_chars, 256)
}

/// `Blaze::Authentication::GetHandoffTokenRequest` (`CSTR[128]`).
pub fn parse_get_handoff_token_request(fields: &TdfStruct) -> String {
    fields.get_str("CSTR").unwrap_or("").to_owned()
}

/// Build `Blaze::Authentication::GetHandoffTokenResponse` (`HOFF[1024]`).
pub fn build_get_handoff_token_response(handoff_token: &str) -> TdfStruct {
    TdfStruct::new().with_str_capped("HOFF", handoff_token, 1024)
}

/// `Blaze::Authentication::PasswordForgotRequest` (`MAIL[256]`).
pub fn parse_password_forgot_request(fields: &TdfStruct) -> String {
    fields.get_str("MAIL").unwrap_or("").to_owned()
}
