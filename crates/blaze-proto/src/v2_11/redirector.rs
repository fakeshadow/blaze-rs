//! Blaze 2.11 `Redirector` (`0x0005`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Re-exports shared Redirector component/command/error constants from Blaze 3.x while providing
//! Blaze 2.11 `ServerInstanceRequest` (12 fields, omitting `CLTP`) and `ServerInstanceInfo`.

use std::borrow::Cow;
use std::net::Ipv4Addr;

pub use crate::v3_common::redirector::{
    ALL_REDIRECTOR_ERRORS, CMD_GET_SERVER_INSTANCE, COMP_REDIRECTOR,
    ERR_REDIRECTOR_CLIENT_NOT_COMPATIBLE, ERR_REDIRECTOR_INVALID_PARAMETER,
    ERR_REDIRECTOR_NO_MATCHING_INSTANCE, ERR_REDIRECTOR_NO_SERVER_CAPACITY,
    ERR_REDIRECTOR_PAST_EVENT, ERR_REDIRECTOR_SERVER_DOWN,
    ERR_REDIRECTOR_SERVER_NAME_ALREADY_IN_USE, ERR_REDIRECTOR_SERVER_NOT_FOUND,
    ERR_REDIRECTOR_SERVER_SUNSET, RedirectorEnv, redirector_error_name,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, Heat2Value, TdfMessage, UNION_ACTIVE_NONE};
use crate::redirector_http::ParsedServerInstanceRequest;

use super::tags;

/// `Blaze::Redirector::ServerInstanceRequest` (Blaze 2.11 12-field schema), borrowing string and
/// ticket slices when decoded from a [`Heat2Struct`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerInstanceRequest<'a> {
    pub blaze_sdk_version: Cow<'a, str>,
    pub blaze_sdk_build_date: Cow<'a, str>,
    pub client_name: Cow<'a, str>,
    pub client_sku_id: Cow<'a, str>,
    pub client_version: Cow<'a, str>,
    pub dirty_sdk_version: Cow<'a, str>,
    pub environment: Cow<'a, str>,
    pub first_party_ticket: Option<Cow<'a, [u8]>>,
    pub locale: u32,
    pub name: Cow<'a, str>,
    pub platform: Cow<'a, str>,
    pub connection_profile: Cow<'a, str>,
}

impl<'a> ServerInstanceRequest<'a> {
    /// Convert non-sensitive metadata into the shared [`ParsedServerInstanceRequest`] view used
    /// by `blaze-runtime`'s Redirector provider traits without heap allocations.
    #[must_use]
    pub fn to_parsed(&self) -> ParsedServerInstanceRequest<'_> {
        fn non_empty(s: &str) -> Option<Cow<'_, str>> {
            (!s.is_empty()).then_some(Cow::Borrowed(s))
        }
        ParsedServerInstanceRequest {
            service_name: non_empty(self.name.as_ref()),
            platform: non_empty(self.platform.as_ref()),
            environment: non_empty(self.environment.as_ref()),
            client_name: non_empty(self.client_name.as_ref()),
            client_version: non_empty(self.client_version.as_ref()),
            blaze_sdk_version: non_empty(self.blaze_sdk_version.as_ref()),
            dirty_sdk_version: non_empty(self.dirty_sdk_version.as_ref()),
            client_sku_id: non_empty(self.client_sku_id.as_ref()),
            profile: non_empty(self.connection_profile.as_ref()),
            first_party_id_present: self.first_party_ticket.is_some(),
        }
    }

    /// Convert all borrowed slices into owned `'static` values.
    #[must_use]
    pub fn into_owned(self) -> ServerInstanceRequest<'static> {
        ServerInstanceRequest {
            blaze_sdk_version: Cow::Owned(self.blaze_sdk_version.into_owned()),
            blaze_sdk_build_date: Cow::Owned(self.blaze_sdk_build_date.into_owned()),
            client_name: Cow::Owned(self.client_name.into_owned()),
            client_sku_id: Cow::Owned(self.client_sku_id.into_owned()),
            client_version: Cow::Owned(self.client_version.into_owned()),
            dirty_sdk_version: Cow::Owned(self.dirty_sdk_version.into_owned()),
            environment: Cow::Owned(self.environment.into_owned()),
            first_party_ticket: self.first_party_ticket.map(|b| Cow::Owned(b.into_owned())),
            locale: self.locale,
            name: Cow::Owned(self.name.into_owned()),
            platform: Cow::Owned(self.platform.into_owned()),
            connection_profile: Cow::Owned(self.connection_profile.into_owned()),
        }
    }

    /// Borrow a [`ServerInstanceRequest`] directly from an already-decoded [`Heat2Struct`].
    pub fn from_heat2(s: &'a Heat2Struct) -> Result<Self, Heat2V2Error> {
        // Tolerate FPID encoded as a union, a FirstPartyId struct, or a raw blob.
        let first_party_ticket = match s.get(tags::FPID) {
            Some(Heat2Value::Union {
                active_member: 0,
                value: Some(inner),
            }) => match inner.as_ref() {
                Heat2Value::Blob(b) => Some(Cow::Borrowed(b.as_slice())),
                _ => None,
            },
            Some(Heat2Value::Blob(b)) => Some(Cow::Borrowed(b.as_slice())),
            Some(Heat2Value::Struct(inner)) => inner.fields.values().find_map(|v| match v {
                Heat2Value::Blob(b) if !b.is_empty() => Some(Cow::Borrowed(b.as_slice())),
                _ => None,
            }),
            _ => None,
        };
        Ok(Self {
            blaze_sdk_version: Cow::Borrowed(s.get_string(tags::BSDK)?.unwrap_or_default()),
            blaze_sdk_build_date: Cow::Borrowed(s.get_string(tags::BTIM)?.unwrap_or_default()),
            client_name: Cow::Borrowed(s.get_string(tags::CLNT)?.unwrap_or_default()),
            client_sku_id: Cow::Borrowed(s.get_string(tags::CSKU)?.unwrap_or_default()),
            client_version: Cow::Borrowed(s.get_string(tags::CVER)?.unwrap_or_default()),
            dirty_sdk_version: Cow::Borrowed(s.get_string(tags::DSDK)?.unwrap_or_default()),
            environment: Cow::Borrowed(s.get_string(tags::ENV)?.unwrap_or_default()),
            first_party_ticket,
            locale: s.get_u32(tags::LOC)?.unwrap_or(0),
            name: Cow::Borrowed(s.get_string(tags::NAME)?.unwrap_or_default()),
            platform: Cow::Borrowed(s.get_string(tags::PLAT)?.unwrap_or_default()),
            connection_profile: Cow::Borrowed(s.get_string(tags::PROF)?.unwrap_or_default()),
        })
    }

    /// Convert this request into a Blaze 2.x [`Heat2Struct`].
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::BSDK, self.blaze_sdk_version.as_ref());
        s.insert_string(tags::BTIM, self.blaze_sdk_build_date.as_ref());
        s.insert_string(tags::CLNT, self.client_name.as_ref());
        s.insert_string(tags::CSKU, self.client_sku_id.as_ref());
        s.insert_string(tags::CVER, self.client_version.as_ref());
        s.insert_string(tags::DSDK, self.dirty_sdk_version.as_ref());
        s.insert_string(tags::ENV, self.environment.as_ref());
        if let Some(ticket) = &self.first_party_ticket {
            s.insert_union(tags::FPID, 0, Some(Heat2Value::Blob(ticket.to_vec())));
        } else {
            s.insert_union(tags::FPID, UNION_ACTIVE_NONE, None);
        }
        s.insert_u32(tags::LOC, self.locale);
        s.insert_string(tags::NAME, self.name.as_ref());
        s.insert_string(tags::PLAT, self.platform.as_ref());
        s.insert_string(tags::PROF, self.connection_profile.as_ref());
        s
    }

    /// Serialize this request directly to Blaze 2.x fixed-width Heat2 wire bytes.
    pub fn encode_heat2(&self) -> Result<Vec<u8>, Heat2V2Error> {
        self.to_heat2().encode_root()
    }
}

impl TdfMessage for ServerInstanceRequest<'static> {
    fn to_heat2(&self) -> Heat2Struct {
        Self::to_heat2(self)
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        ServerInstanceRequest::from_heat2(s).map(ServerInstanceRequest::into_owned)
    }
}

/// `Blaze::Redirector::IpAddress` (active member `0` of `Blaze::Redirector::ServerAddress`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedirectorIpAddress {
    pub host: String,
    pub ip: u32,
    pub port: u16,
}

impl RedirectorIpAddress {
    #[must_use]
    pub fn from_ipv4(host: String, ipv4: Ipv4Addr, port: u16) -> Self {
        Self {
            host,
            ip: u32::from(ipv4),
            port,
        }
    }

    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::HOST, &self.host);
        s.insert_u32(tags::IP, self.ip);
        s.insert_u16(tags::PORT, self.port);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            host: s.get_string(tags::HOST)?.unwrap_or_default().to_owned(),
            ip: s.get_u32(tags::IP)?.unwrap_or(0),
            port: s.get_u16(tags::PORT)?.unwrap_or(0),
        })
    }
}

/// `Blaze::Redirector::ServerInstanceInfo` (Blaze 2.11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerInstanceInfo {
    pub address: RedirectorIpAddress,
    /// `false` selects plaintext `RawTcpChannel`; `true` selects ProtoSSL.
    pub secure: bool,
    pub default_dns_address: u32,
}

impl TdfMessage for ServerInstanceInfo {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_union(
            tags::ADDR,
            0,
            Some(Heat2Value::Struct(self.address.to_heat2())),
        );
        // Empty AMAP, MSGS, NMAP lists are omitted per Blaze 2.x Heat2 encoding rules.
        s.insert_bool(tags::SECU, self.secure);
        s.insert_u32(tags::XDNS, self.default_dns_address);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let address = match s.get_union(tags::ADDR)? {
            Some((0, Some(Heat2Value::Struct(inner)))) => RedirectorIpAddress::from_heat2(inner)?,
            _ => {
                return Err(Heat2V2Error::InvalidFieldValue {
                    field: "ServerInstanceInfo.ADDR",
                    reason: "expected ServerAddress union active member 0 (IpAddress)",
                });
            }
        };
        Ok(Self {
            address,
            secure: s.get_bool(tags::SECU)?.unwrap_or(false),
            default_dns_address: s.get_u32(tags::XDNS)?.unwrap_or(0),
        })
    }
}
