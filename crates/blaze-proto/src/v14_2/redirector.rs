//! Blaze 14.2 `Redirector` (`0x0005`) protocol constants and `ServerInstanceInfo` builders.

use std::net::Ipv4Addr;

use crate::heat2::TdfStruct;
use crate::redirector_http::build_server_instance_info_tdf;

pub use crate::v3_19::redirector::{
    CMD_FIND_CA_CERTIFICATES, CMD_GET_CA_CERTIFICATES, ServerInstanceInfo,
    ServerInstanceInfoParams, ServerInstanceRequest, build_server_instance_info_full,
};
pub use crate::v3_common::redirector::{
    AddressRemapEntry, CMD_GET_SERVER_INSTANCE, COMP_REDIRECTOR, DEFAULT_CLIENT_TYPE_UNSET,
    NameRemapEntry,
};

pub const CMD_GET_SERVER_INSTANCE_HTTP: u16 = 17;

/// All 4 standard Blaze 14.2 `Redirector` (`0x0005`) RPC command IDs.
pub const ALL_REDIRECTOR_COMMANDS: [u16; 4] = [
    CMD_GET_SERVER_INSTANCE,
    CMD_GET_CA_CERTIFICATES,
    CMD_FIND_CA_CERTIFICATES,
    CMD_GET_SERVER_INSTANCE_HTTP,
];

pub fn redirector_command_name(id: u16) -> &'static str {
    match id {
        CMD_GET_SERVER_INSTANCE => "getServerInstance",
        CMD_GET_CA_CERTIFICATES => "getCACertificates",
        CMD_FIND_CA_CERTIFICATES => "findCACertificates",
        CMD_GET_SERVER_INSTANCE_HTTP => "getServerInstanceHttp",
        _ => "unknownRedirectorCommand",
    }
}

/// Default Blaze 14.2 / Spring14 Redirector TLS port (`42230`).
pub const DEFAULT_REDIRECTOR_PORT: u16 = 42_230;
/// Default Blaze 14.2 HTTP Redirector request path.
pub const DEFAULT_REDIRECTOR_HTTP_PATH: &str = "/redirector/getServerInstance";

/// `Blaze::Redirector::IpAddress` (`HOST`, `IP`, `PORT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RedirectorIpAddress {
    pub hostname: String,
    pub ip: u32,
    pub port: u16,
}

impl RedirectorIpAddress {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            hostname: fields.get_str("HOST").unwrap_or("").to_owned(),
            ip: fields.get_u32("IP").unwrap_or(0),
            port: fields.get_u16("PORT").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        crate::tdf_struct! {
            "HOST" => capped(&self.hostname, 256),
            "IP"   => self.ip,
            "PORT" => self.port,
        }
    }
}

/// Build `Blaze::Redirector::ServerInstanceInfo` for Blaze 14.2 (including empty `AMAP`/`CERT`/`MSGS`/`NMAP`).
pub fn build_server_instance_info(
    hostname: &str,
    ip: Ipv4Addr,
    port: u16,
    secure: bool,
) -> TdfStruct {
    build_server_instance_info_tdf(hostname, ip, port, secure, true)
}
