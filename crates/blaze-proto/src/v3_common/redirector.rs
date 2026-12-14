//! Blaze 3.15 `Redirector` (`0x0005`) protocol constants, error codes, request parsers, and TDF builders.

use std::borrow::Cow;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, UNION_UNSET, WireType};
use crate::redirector_http::{ParsedServerInstanceRequest, build_server_instance_info_tdf};

pub const COMP_REDIRECTOR: u16 = 0x0005;
pub const CMD_GET_SERVER_INSTANCE: u16 = 0x0001;

/// Default Blaze 3.15 Redirector TCP/ProtoSSL port (`0xa48f` / `42127`).
pub const DEFAULT_REDIRECTOR_PORT: u16 = 42_127;

/// Standard EA Blaze 3.15 Redirector environments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RedirectorEnv {
    Prod = 0,
    Test = 1,
    Cert = 2,
    Dev = 3,
}

impl RedirectorEnv {
    /// Default EA Blaze 3.15 Redirector hostname for this environment.
    pub const fn hostname(self) -> &'static str {
        match self {
            Self::Prod => "gosredirector.ea.com",
            Self::Test => "gosredirector.stest.ea.com",
            Self::Cert => "gosredirector.scert.ea.com",
            Self::Dev => "gosredirector.sdev.ea.com",
        }
    }

    /// Blaze `ENV` string sent in `ServerInstanceRequest.ENV` and `ClientInfo.ENV`.
    pub const fn env_name(self) -> &'static str {
        match self {
            Self::Prod => "prod",
            Self::Test => "test",
            Self::Cert => "cert",
            Self::Dev => "dev",
        }
    }
}

/// Build `Blaze::Redirector::ServerAddress` union member `1` (`Blaze::Redirector::XboxServerAddress`:
/// `PORT: u16`, `SID: u32`, `SITE[64]`; note `SID` differs from `Blaze::XboxServerAddress.SVID`).
pub fn encode_redirector_xbox_server_address(port: u16, sid: u32, site: &str) -> TdfValue {
    TdfValue::union_struct(
        1,
        TdfStruct::new()
            .with_u16("PORT", port)
            .with_u32("SID", sid)
            .with_str_capped("SITE", site, 64),
    )
}

pub const ERR_REDIRECTOR_SERVER_NOT_FOUND: u16 = 0x0001;
pub const ERR_REDIRECTOR_NO_SERVER_CAPACITY: u16 = 0x0002;
pub const ERR_REDIRECTOR_NO_MATCHING_INSTANCE: u16 = 0x0003;
pub const ERR_REDIRECTOR_SERVER_NAME_ALREADY_IN_USE: u16 = 0x0004;
pub const ERR_REDIRECTOR_CLIENT_NOT_COMPATIBLE: u16 = 0x0005;
pub const ERR_REDIRECTOR_SERVER_SUNSET: u16 = 0x0008;
pub const ERR_REDIRECTOR_SERVER_DOWN: u16 = 0x0009;
pub const ERR_REDIRECTOR_INVALID_PARAMETER: u16 = 0x000A;
pub const ERR_REDIRECTOR_PAST_EVENT: u16 = 0x000C;

/// All 9 Blaze 3.15 `Redirector` (`0x0005`) component error codes.
pub const ALL_REDIRECTOR_ERRORS: [u16; 9] = [
    ERR_REDIRECTOR_SERVER_NOT_FOUND,
    ERR_REDIRECTOR_NO_SERVER_CAPACITY,
    ERR_REDIRECTOR_NO_MATCHING_INSTANCE,
    ERR_REDIRECTOR_SERVER_NAME_ALREADY_IN_USE,
    ERR_REDIRECTOR_CLIENT_NOT_COMPATIBLE,
    ERR_REDIRECTOR_SERVER_SUNSET,
    ERR_REDIRECTOR_SERVER_DOWN,
    ERR_REDIRECTOR_INVALID_PARAMETER,
    ERR_REDIRECTOR_PAST_EVENT,
];

pub fn redirector_error_name(err: u16) -> &'static str {
    match err {
        ERR_REDIRECTOR_SERVER_NOT_FOUND => "REDIRECTOR_SERVER_NOT_FOUND",
        ERR_REDIRECTOR_NO_SERVER_CAPACITY => "REDIRECTOR_NO_SERVER_CAPACITY",
        ERR_REDIRECTOR_NO_MATCHING_INSTANCE => "REDIRECTOR_NO_MATCHING_INSTANCE",
        ERR_REDIRECTOR_SERVER_NAME_ALREADY_IN_USE => "REDIRECTOR_SERVER_NAME_ALREADY_IN_USE",
        ERR_REDIRECTOR_CLIENT_NOT_COMPATIBLE => "REDIRECTOR_CLIENT_NOT_COMPATIBLE",
        ERR_REDIRECTOR_SERVER_SUNSET => "REDIRECTOR_SERVER_SUNSET",
        ERR_REDIRECTOR_SERVER_DOWN => "REDIRECTOR_SERVER_DOWN",
        ERR_REDIRECTOR_INVALID_PARAMETER => "REDIRECTOR_INVALID_PARAMETER",
        ERR_REDIRECTOR_PAST_EVENT => "REDIRECTOR_PAST_EVENT",
        _ => "REDIRECTOR_ERR_UNKNOWN",
    }
}

/// Default `ServerInstanceRequest.CLTP` (`CLIENT_TYPE_INVALID = 4`).
pub const DEFAULT_CLIENT_TYPE_UNSET: i32 = 4;

static UNSET_FIRST_PARTY_ID: TdfValue = TdfValue::Union {
    active: UNION_UNSET,
    value: None,
};

/// `Blaze::Redirector::ServerInstanceRequest` (13 fields), borrowing strings and `FPID` from the
/// decoded [`TdfStruct`] when parsed.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerInstanceRequest<'a> {
    pub blaze_sdk_version: Cow<'a, str>,
    pub blaze_sdk_build_date: Cow<'a, str>,
    pub client_name: Cow<'a, str>,
    pub client_type: i32,
    pub client_sku_id: Cow<'a, str>,
    pub client_version: Cow<'a, str>,
    pub dirty_sdk_version: Cow<'a, str>,
    pub environment: Cow<'a, str>,
    pub first_party_id: Cow<'a, TdfValue>,
    pub client_locale: u32,
    pub service_name: Cow<'a, str>,
    pub platform: Cow<'a, str>,
    pub connection_profile: Cow<'a, str>,
}

impl Default for ServerInstanceRequest<'_> {
    fn default() -> Self {
        Self {
            blaze_sdk_version: Cow::Borrowed(""),
            blaze_sdk_build_date: Cow::Borrowed(""),
            client_name: Cow::Borrowed(""),
            client_type: DEFAULT_CLIENT_TYPE_UNSET,
            client_sku_id: Cow::Borrowed(""),
            client_version: Cow::Borrowed(""),
            dirty_sdk_version: Cow::Borrowed(""),
            environment: Cow::Borrowed(""),
            first_party_id: Cow::Borrowed(&UNSET_FIRST_PARTY_ID),
            client_locale: 0,
            service_name: Cow::Borrowed(""),
            platform: Cow::Borrowed(""),
            connection_profile: Cow::Borrowed(""),
        }
    }
}

impl<'a> ServerInstanceRequest<'a> {
    pub fn parse(fields: &'a TdfStruct) -> Self {
        Self {
            blaze_sdk_version: Cow::Borrowed(fields.get_str("BSDK").unwrap_or("")),
            blaze_sdk_build_date: Cow::Borrowed(fields.get_str("BTIM").unwrap_or("")),
            client_name: Cow::Borrowed(fields.get_str("CLNT").unwrap_or("")),
            client_type: fields.get_i32("CLTP").unwrap_or(DEFAULT_CLIENT_TYPE_UNSET),
            client_sku_id: Cow::Borrowed(fields.get_str("CSKU").unwrap_or("")),
            client_version: Cow::Borrowed(fields.get_str("CVER").unwrap_or("")),
            dirty_sdk_version: Cow::Borrowed(fields.get_str("DSDK").unwrap_or("")),
            environment: Cow::Borrowed(fields.get_str("ENV").unwrap_or("")),
            first_party_id: fields
                .get("FPID")
                .map_or(Cow::Borrowed(&UNSET_FIRST_PARTY_ID), Cow::Borrowed),
            client_locale: fields.get_u32("LOC").unwrap_or(0),
            service_name: Cow::Borrowed(fields.get_str("NAME").unwrap_or("")),
            platform: Cow::Borrowed(fields.get_str("PLAT").unwrap_or("")),
            connection_profile: Cow::Borrowed(fields.get_str("PROF").unwrap_or("")),
        }
    }

    #[must_use]
    pub fn to_parsed(&self) -> ParsedServerInstanceRequest<'_> {
        fn non_empty(s: &str) -> Option<Cow<'_, str>> {
            (!s.is_empty()).then_some(Cow::Borrowed(s))
        }
        let fpid_present = !matches!(
            self.first_party_id.as_ref(),
            TdfValue::Union {
                active: UNION_UNSET,
                value: None
            }
        );
        ParsedServerInstanceRequest {
            service_name: non_empty(self.service_name.as_ref()),
            platform: non_empty(self.platform.as_ref()),
            environment: non_empty(self.environment.as_ref()),
            client_name: non_empty(self.client_name.as_ref()),
            client_version: non_empty(self.client_version.as_ref()),
            blaze_sdk_version: non_empty(self.blaze_sdk_version.as_ref()),
            dirty_sdk_version: non_empty(self.dirty_sdk_version.as_ref()),
            client_sku_id: non_empty(self.client_sku_id.as_ref()),
            profile: non_empty(self.connection_profile.as_ref()),
            first_party_id_present: fpid_present,
        }
    }

    #[must_use]
    pub fn into_owned(self) -> ServerInstanceRequest<'static> {
        ServerInstanceRequest {
            blaze_sdk_version: Cow::Owned(self.blaze_sdk_version.into_owned()),
            blaze_sdk_build_date: Cow::Owned(self.blaze_sdk_build_date.into_owned()),
            client_name: Cow::Owned(self.client_name.into_owned()),
            client_type: self.client_type,
            client_sku_id: Cow::Owned(self.client_sku_id.into_owned()),
            client_version: Cow::Owned(self.client_version.into_owned()),
            dirty_sdk_version: Cow::Owned(self.dirty_sdk_version.into_owned()),
            environment: Cow::Owned(self.environment.into_owned()),
            first_party_id: Cow::Owned(self.first_party_id.into_owned()),
            client_locale: self.client_locale,
            service_name: Cow::Owned(self.service_name.into_owned()),
            platform: Cow::Owned(self.platform.into_owned()),
            connection_profile: Cow::Owned(self.connection_profile.into_owned()),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("BSDK", &self.blaze_sdk_version, 64)
            .with_str_capped("BTIM", &self.blaze_sdk_build_date, 64)
            .with_str_capped("CLNT", &self.client_name, 64)
            .with_i32("CLTP", self.client_type)
            .with_str_capped("CSKU", &self.client_sku_id, 64)
            .with_str_capped("CVER", &self.client_version, 64)
            .with_str_capped("DSDK", &self.dirty_sdk_version, 64)
            .with_str_capped("ENV", &self.environment, 16)
            .with("FPID", self.first_party_id.as_ref().clone())
            .with_u32("LOC", self.client_locale)
            .with_str_capped("NAME", &self.service_name, 64)
            .with_str_capped("PLAT", &self.platform, 16)
            .with_str_capped("PROF", &self.connection_profile, 32)
    }
}

/// `Blaze::Redirector::AddressRemapEntry` (`DPRT: u16`, `MASK: u32`, `SID: u32`, `SIP: u32`, `SPRT: u16`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AddressRemapEntry {
    pub dst_port: u16,
    pub src_netmask: u32,
    pub service_id: u32,
    pub src_ip: u32,
    pub src_port: u16,
}

impl AddressRemapEntry {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            dst_port: fields.get_u16("DPRT").unwrap_or(0),
            src_netmask: fields.get_u32("MASK").unwrap_or(0),
            service_id: fields.get_u32("SID").unwrap_or(0),
            src_ip: fields.get_u32("SIP").unwrap_or(0),
            src_port: fields.get_u16("SPRT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_u16("DPRT", self.dst_port)
            .with_u32("MASK", self.src_netmask)
            .with_u32("SID", self.service_id)
            .with_u32("SIP", self.src_ip)
            .with_u16("SPRT", self.src_port)
    }
}

/// `Blaze::Redirector::NameRemapEntry` (`DPRT: u16`, `SID: u32`, `SIP[256]`, `SITE[64]`, `SPRT: u16`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameRemapEntry {
    pub dst_port: u16,
    pub service_id: u32,
    pub src_hostname: String,
    pub site_alias: String,
    pub src_port: u16,
}

impl NameRemapEntry {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            dst_port: fields.get_u16("DPRT").unwrap_or(0),
            service_id: fields.get_u32("SID").unwrap_or(0),
            src_hostname: fields.get_str("SIP").unwrap_or("").to_owned(),
            site_alias: fields.get_str("SITE").unwrap_or("").to_owned(),
            src_port: fields.get_u16("SPRT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u16("DPRT", self.dst_port)
            .with_u32("SID", self.service_id)
            .with_str_capped("SIP", &self.src_hostname, 256)
            .with_str_capped("SITE", &self.site_alias, 64)
            .with_u16("SPRT", self.src_port)
    }
}

/// Build `Blaze::Redirector::ServerInstanceError` (`MSGS: list<String>`).
pub fn build_server_instance_error<S: Into<String>>(
    messages: impl IntoIterator<Item = S>,
) -> TdfStruct {
    TdfStruct::new().with_str_list("MSGS", messages)
}

/// Build `Blaze::Redirector::ServerInstanceInfo` (`ADDR`, `SECU`, `XDNS`) for Blaze 3.15.
pub fn build_server_instance_info(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
) -> TdfStruct {
    build_server_instance_info_tdf(hostname, ip, port, secure, false)
}

/// Parameters for the full 6-member `Blaze::Redirector::ServerInstanceInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerInstanceInfoParams {
    pub hostname: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    pub secure: bool,
    pub default_dns_addr: u32,
    pub address_remaps: Vec<AddressRemapEntry>,
    pub name_remaps: Vec<NameRemapEntry>,
    pub messages: Vec<String>,
}

/// Build full 6-member `Blaze::Redirector::ServerInstanceInfo` (`ADDR`, `AMAP`, `MSGS`, `NMAP`, `SECU`, `XDNS`).
pub fn build_server_instance_info_full(params: &ServerInstanceInfoParams) -> TdfStruct {
    let ip_addr = TdfStruct::new()
        .with_str_capped("HOST", &params.hostname, 256)
        .with_u32("IP", u32::from(params.ip))
        .with_u16("PORT", params.port);

    TdfStruct::new()
        .with_union("ADDR", 0, Some(TdfValue::Struct(ip_addr)))
        .with_list(
            "AMAP",
            WireType::Struct,
            params
                .address_remaps
                .iter()
                .map(|e| TdfValue::Struct(e.encode_tdf()))
                .collect(),
        )
        .with_str_list("MSGS", params.messages.iter().cloned())
        .with_list(
            "NMAP",
            WireType::Struct,
            params
                .name_remaps
                .iter()
                .map(|e| TdfValue::Struct(e.encode_tdf()))
                .collect(),
        )
        .with_bool("SECU", params.secure)
        .with_u32("XDNS", params.default_dns_addr)
}
