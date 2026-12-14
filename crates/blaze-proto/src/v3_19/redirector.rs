//! Blaze 3.19 `Redirector` (`0x0005`) command IDs, error codes, request parsers, and TDF builders.

use std::borrow::Cow;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, UNION_UNSET, WireType};
use crate::redirector_http::{ParsedServerInstanceRequest, encode_server_instance_info_xml};
use crate::rest::XmlNode;

pub use crate::v3_common::redirector::{
    ALL_REDIRECTOR_ERRORS, AddressRemapEntry, CMD_GET_SERVER_INSTANCE, COMP_REDIRECTOR,
    DEFAULT_CLIENT_TYPE_UNSET, DEFAULT_REDIRECTOR_PORT, ERR_REDIRECTOR_CLIENT_NOT_COMPATIBLE,
    ERR_REDIRECTOR_INVALID_PARAMETER, ERR_REDIRECTOR_NO_MATCHING_INSTANCE,
    ERR_REDIRECTOR_NO_SERVER_CAPACITY, ERR_REDIRECTOR_PAST_EVENT, ERR_REDIRECTOR_SERVER_DOWN,
    ERR_REDIRECTOR_SERVER_NAME_ALREADY_IN_USE, ERR_REDIRECTOR_SERVER_NOT_FOUND,
    ERR_REDIRECTOR_SERVER_SUNSET, NameRemapEntry, build_server_instance_error,
    build_server_instance_info, encode_redirector_xbox_server_address, redirector_error_name,
};

use super::ClientPlatformType;

pub const CMD_GET_SUNSET_LIST: u16 = 8;
pub const CMD_GET_CA_CERTIFICATES: u16 = 9;
pub const CMD_FIND_CA_CERTIFICATES: u16 = 10;

/// All 4 standard Blaze 3.19 `Redirector` (`0x0005`) RPC command IDs.
pub const ALL_REDIRECTOR_COMMANDS: [u16; 4] = [
    CMD_GET_SERVER_INSTANCE,
    CMD_GET_SUNSET_LIST,
    CMD_GET_CA_CERTIFICATES,
    CMD_FIND_CA_CERTIFICATES,
];

pub fn redirector_command_name(id: u16) -> &'static str {
    match id {
        CMD_GET_SERVER_INSTANCE => "getServerInstance",
        CMD_GET_SUNSET_LIST => "getSunsetList",
        CMD_GET_CA_CERTIFICATES => "getCACertificates",
        CMD_FIND_CA_CERTIFICATES => "findCACertificates",
        _ => "unknownRedirectorCommand",
    }
}

/// Standard EA Blaze 3.19 Redirector environments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RedirectorEnv {
    Dev = 0,
    Test = 1,
    Cert = 2,
    Prod = 3,
}

impl RedirectorEnv {
    /// Default EA Blaze 3.19 Redirector hostname for this environment.
    pub const fn hostname(self) -> &'static str {
        match self {
            Self::Dev => "gosredirector.online.ea.com",
            Self::Test => "gosredirector.stest.ea.com",
            Self::Cert => "gosredirector.scert.ea.com",
            Self::Prod => "gosredirector.ea.com",
        }
    }

    /// Blaze 3.19 `ENV` string sent in `ServerInstanceRequest.ENV` and `ClientInfo.ENV`.
    pub const fn env_name(self) -> &'static str {
        match self {
            Self::Dev => "sdev",
            Self::Test => "stest",
            Self::Cert => "scert",
            Self::Prod => "prod",
        }
    }
}

static UNSET_FIRST_PARTY_ID: TdfValue = TdfValue::Union {
    active: UNION_UNSET,
    value: None,
};

/// 14-field Blaze 3.19 / 14.2 `Blaze::Redirector::ServerInstanceRequest`
/// (`BSDK`, `BTIM`, `CLNT`, `CLTP`, `CPLT`, `CSKU`, `CVER`, `DSDK`, `ENV`, `FPID`, `LOC`, `NAME`,
/// `PLAT`, `PROF`), borrowing strings and `FPID` from decoded [`TdfStruct`] / [`XmlNode`] inputs.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerInstanceRequest<'a> {
    pub blaze_sdk_version: Cow<'a, str>,
    pub blaze_sdk_build_date: Cow<'a, str>,
    pub client_name: Cow<'a, str>,
    pub client_type: i32,
    /// `CPLT` — `Blaze::ClientPlatformType` enum (`0=INVALID`, `2=PS3`, `4=PC`, etc.).
    pub client_platform: i32,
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
            client_platform: ClientPlatformType::Invalid.as_i32(),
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
            client_platform: fields
                .get_i32("CPLT")
                .unwrap_or(ClientPlatformType::Invalid.as_i32()),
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

    pub fn from_xml(node: &'a XmlNode) -> Self {
        Self {
            service_name: Cow::Borrowed(node.child_text("name").unwrap_or_default()),
            client_name: Cow::Borrowed(node.child_text("clientname").unwrap_or_default()),
            client_version: Cow::Borrowed(node.child_text("clientversion").unwrap_or_default()),
            client_sku_id: Cow::Borrowed(node.child_text("clientskuid").unwrap_or_default()),
            dirty_sdk_version: Cow::Borrowed(
                node.child_text("dirtysdkversion").unwrap_or_default(),
            ),
            blaze_sdk_version: Cow::Borrowed(
                node.child_text("blazesdkversion").unwrap_or_default(),
            ),
            blaze_sdk_build_date: Cow::Borrowed(
                node.child_text("blazesdkbuilddate").unwrap_or_default(),
            ),
            environment: Cow::Borrowed(node.child_text("environment").unwrap_or_default()),
            platform: Cow::Borrowed(node.child_text("platform").unwrap_or_default()),
            client_locale: node
                .child_text("clientlocale")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0x656e_5553),
            connection_profile: Cow::Borrowed(
                node.child_text("connectionprofile").unwrap_or_default(),
            ),
            ..Self::default()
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
            client_platform: self.client_platform,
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
        crate::tdf_struct! {
            "BSDK" => capped(&self.blaze_sdk_version, 64),
            "BTIM" => capped(&self.blaze_sdk_build_date, 64),
            "CLNT" => capped(&self.client_name, 64),
            "CLTP" => self.client_type,
            "CPLT" => self.client_platform,
            "CSKU" => capped(&self.client_sku_id, 64),
            "CVER" => capped(&self.client_version, 64),
            "DSDK" => capped(&self.dirty_sdk_version, 64),
            "ENV"  => capped(&self.environment, 16),
            "FPID" => self.first_party_id.as_ref().clone(),
            "LOC"  => self.client_locale,
            "NAME" => capped(&self.service_name, 64),
            "PLAT" => capped(&self.platform, 16),
            "PROF" => capped(&self.connection_profile, 32),
        }
    }
}

/// 7-field Blaze 3.19 / 14.2 `Blaze::Redirector::ServerInstanceInfo`
/// (`ADDR`, `AMAP`, `CERT`, `MSGS`, `NMAP`, `SECU`, `XDNS`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerInstanceInfo {
    pub hostname: String,
    pub ip: Ipv4Addr,
    pub port: u16,
    pub secure: bool,
    pub default_dns_addr: u32,
    pub address_remaps: Vec<AddressRemapEntry>,
    /// `CERT` — optional list of DER/PEM CA certificate blobs for runtime ProtoSSL injection.
    pub certificates: Vec<Vec<u8>>,
    pub messages: Vec<String>,
    pub name_remaps: Vec<NameRemapEntry>,
}

impl Default for ServerInstanceInfo {
    fn default() -> Self {
        Self {
            hostname: String::new(),
            ip: Ipv4Addr::UNSPECIFIED,
            port: 0,
            secure: false,
            default_dns_addr: 0,
            address_remaps: Vec::new(),
            certificates: Vec::new(),
            messages: Vec::new(),
            name_remaps: Vec::new(),
        }
    }
}

impl ServerInstanceInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut hostname = String::new();
        let mut ip = Ipv4Addr::UNSPECIFIED;
        let mut port = 0u16;
        if let Some((0, Some(TdfValue::Struct(addr)))) = fields.get_union("ADDR") {
            hostname = addr.get_str("HOST").unwrap_or("").to_owned();
            ip = Ipv4Addr::from(addr.get_u32("IP").unwrap_or(0));
            port = addr.get_u16("PORT").unwrap_or(0);
        }
        let address_remaps = fields
            .get_list("AMAP")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(AddressRemapEntry::parse)
            .collect();
        let certificates = fields
            .get_list("CERT")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_blob)
            .map(<[u8]>::to_vec)
            .collect();
        let name_remaps = fields
            .get_list("NMAP")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(NameRemapEntry::parse)
            .collect();
        Self {
            hostname,
            ip,
            port,
            secure: fields.get_bool("SECU").unwrap_or(false),
            default_dns_addr: fields.get_u32("XDNS").unwrap_or(0),
            address_remaps,
            certificates,
            messages: fields.get_str_list("MSGS"),
            name_remaps,
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let ip_addr = crate::tdf_struct! {
            "HOST" => capped(&self.hostname, 256),
            "IP"   => u32::from(self.ip),
            "PORT" => self.port,
        };

        TdfStruct::new()
            .with_union("ADDR", 0, Some(TdfValue::Struct(ip_addr)))
            .with_list(
                "AMAP",
                WireType::Struct,
                self.address_remaps
                    .iter()
                    .map(|e| TdfValue::Struct(e.encode_tdf()))
                    .collect(),
            )
            .with_list(
                "CERT",
                WireType::Blob,
                self.certificates
                    .iter()
                    .cloned()
                    .map(TdfValue::Blob)
                    .collect(),
            )
            .with_str_list("MSGS", self.messages.iter().cloned())
            .with_list(
                "NMAP",
                WireType::Struct,
                self.name_remaps
                    .iter()
                    .map(|e| TdfValue::Struct(e.encode_tdf()))
                    .collect(),
            )
            .with_bool("SECU", self.secure)
            .with_u32("XDNS", self.default_dns_addr)
    }

    pub fn to_xml(&self) -> String {
        encode_server_instance_info_xml(&self.hostname, self.ip, self.port, self.secure)
    }
}

/// Alias matching [`crate::v3_15::redirector::ServerInstanceInfoParams`] ergonomics.
pub type ServerInstanceInfoParams = ServerInstanceInfo;

/// Build full 7-member `Blaze::Redirector::ServerInstanceInfo`
/// (`ADDR`, `AMAP`, `CERT`, `MSGS`, `NMAP`, `SECU`, `XDNS`).
pub fn build_server_instance_info_full(params: &ServerInstanceInfo) -> TdfStruct {
    params.encode_tdf()
}
