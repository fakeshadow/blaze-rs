//! Blaze 2.11 `UserSessions` (`0x7802`) constants, error codes, PS3 `SceNpId` helpers, and
//! fixed-width Heat2 TDF codecs.
//!
//! Shares command/notification/error constants, Sony PS3 `SceNpId` (`EXBB`) codecs, and
//! [`IpAddress`], [`IpPairAddress`], [`UpdateHardwareFlagsRequest`], and [`NetworkQosData`]
//! directly with Blaze 3.x while providing Blaze 2.11 `UserIdentification` (8 fields including
//! `ONLN` and `PID: String`, `ID: u32`) and `UserSessionExtendedData`.

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

pub use crate::v3_common::user_sessions::{
    CMD_LOOKUP_USER, CMD_LOOKUP_USERS, CMD_UPDATE_HARDWARE_FLAGS, CMD_UPDATE_NETWORK_INFO,
    ERR_USER_INVALID_PARAM, ERR_USER_NOT_FOUND, IpAddress, IpPairAddress,
    NOTIF_EXTENDED_DATA_UPDATE, NOTIF_USER_ADDED, NOTIF_USER_REMOVED, NOTIF_USER_UPDATED,
    SCE_NP_ID_SIZE, SCE_NP_ONLINE_ID_MAX_LEN, UpdateHardwareFlagsRequest,
    decode_sce_np_id_online_id, encode_sce_np_id, us_command_name, us_error_name,
    us_notification_name,
};
pub use crate::v3_common::util::NetworkQosData;

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, Heat2Value, TdfMessage, UNION_ACTIVE_NONE};

use super::tags;

// Blaze 2.x fixed-width Heat2 codec implementations for structs shared with Blaze 3.x.

impl TdfMessage for IpAddress {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::IP, u32::from(self.ip));
        s.insert_u16(tags::PORT, self.port);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            ip: Ipv4Addr::from(s.get_u32(tags::IP)?.unwrap_or(0)),
            port: s.get_u16(tags::PORT)?.unwrap_or(0),
        })
    }
}

impl TdfMessage for IpPairAddress {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let ex = IpAddress::new(self.ex_ip, self.ex_port);
        let inn = IpAddress::new(self.in_ip, self.in_port);
        s.insert_struct(tags::EXIP, ex.to_heat2());
        s.insert_struct(tags::INIP, inn.to_heat2());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let ex = match s.get_struct(tags::EXIP)? {
            Some(inner) => IpAddress::from_heat2(inner)?,
            None => IpAddress::default(),
        };
        let inn = match s.get_struct(tags::INIP)? {
            Some(inner) => IpAddress::from_heat2(inner)?,
            None => IpAddress::default(),
        };
        Ok(Self {
            ex_ip: ex.ip,
            ex_port: ex.port,
            in_ip: inn.ip,
            in_port: inn.port,
        })
    }
}

impl TdfMessage for UpdateHardwareFlagsRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::HWFG, self.hardware_flags);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            hardware_flags: s.get_u32(tags::HWFG)?.unwrap_or(0),
        })
    }
}

// Blaze 2.11 schema-specific UserSessions types.

/// Blaze 2.11 `Blaze::UserSessionExtendedData`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSessionExtendedData {
    pub ip_pair: Option<IpPairAddress>,
    pub best_ping_site_alias: String,
    pub client_attributes: BTreeMap<u32, i32>,
    pub country: String,
    pub data_map: BTreeMap<u32, i32>,
    pub hardware_flags: u32,
    pub latency_list: Vec<i32>,
    pub qos_data: NetworkQosData,
    pub user_info_attribute: u64,
    pub blaze_object_id_list: Vec<u64>,
}

impl TdfMessage for UserSessionExtendedData {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        if let Some(pair) = self.ip_pair {
            s.insert_union(tags::ADDR, 2, Some(Heat2Value::Struct(pair.to_heat2())));
        } else {
            s.insert_union(tags::ADDR, UNION_ACTIVE_NONE, None);
        }
        s.insert_string(tags::BPS, &self.best_ping_site_alias);
        let cmap: Vec<(Heat2Value, Heat2Value)> = self
            .client_attributes
            .iter()
            .map(|(&k, &v)| (Heat2Value::UInt32(k), Heat2Value::Int32(v)))
            .collect();
        s.insert_map(tags::CMAP, cmap);
        s.insert_string(tags::CTY, &self.country);
        let dmap: Vec<(Heat2Value, Heat2Value)> = self
            .data_map
            .iter()
            .map(|(&k, &v)| (Heat2Value::UInt32(k), Heat2Value::Int32(v)))
            .collect();
        s.insert_map(tags::DMAP, dmap);
        s.insert_u32(tags::HWFG, self.hardware_flags);
        let pslm: Vec<Heat2Value> = self
            .latency_list
            .iter()
            .copied()
            .map(Heat2Value::Int32)
            .collect();
        s.insert_list(tags::PSLM, pslm);
        s.insert_struct(tags::QDAT, self.qos_data.to_heat2());
        s.insert_u64(tags::UATT, self.user_info_attribute);
        let ulst: Vec<Heat2Value> = self
            .blaze_object_id_list
            .iter()
            .copied()
            .map(Heat2Value::UInt64)
            .collect();
        s.insert_list(tags::ULST, ulst);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let ip_pair = match s.get_union(tags::ADDR)? {
            Some((2, Some(Heat2Value::Struct(inner)))) => Some(IpPairAddress::from_heat2(inner)?),
            _ => None,
        };
        let mut client_attributes = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::CMAP)? {
            for (k, v) in entries {
                if let (Some(ku), Some(vi)) = (k.as_u32_lossy(), v.as_u32_lossy()) {
                    client_attributes.insert(ku, vi as i32);
                }
            }
        }
        let mut data_map = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::DMAP)? {
            for (k, v) in entries {
                if let (Some(ku), Some(vi)) = (k.as_u32_lossy(), v.as_u32_lossy()) {
                    data_map.insert(ku, vi as i32);
                }
            }
        }
        let mut latency_list = Vec::new();
        if let Some(items) = s.get_list(tags::PSLM)? {
            for item in items {
                if let Heat2Value::Int32(v) = item {
                    latency_list.push(*v);
                }
            }
        }
        let qos_data = match s.get_struct(tags::QDAT)? {
            Some(inner) => NetworkQosData::from_heat2(inner)?,
            None => NetworkQosData::default(),
        };
        let mut blaze_object_id_list = Vec::new();
        if let Some(items) = s.get_list(tags::ULST)? {
            for item in items {
                if let Heat2Value::UInt64(v) = item {
                    blaze_object_id_list.push(*v);
                }
            }
        }
        Ok(Self {
            ip_pair,
            best_ping_site_alias: s.get_string(tags::BPS)?.unwrap_or_default().to_owned(),
            client_attributes,
            country: s.get_string(tags::CTY)?.unwrap_or_default().to_owned(),
            data_map,
            hardware_flags: s.get_u32(tags::HWFG)?.unwrap_or(0),
            latency_list,
            qos_data,
            user_info_attribute: s.get_u64(tags::UATT)?.unwrap_or(0),
            blaze_object_id_list,
        })
    }
}

/// Blaze 2.11 `Blaze::UserIdentification` (8 fields: `AID`, `ALOC`, `EXBB`, `EXID`, `ID: u32`, `NAME`, `ONLN`, `PID`).
///
/// Sent directly at top level on `UserSessions` notifications `0x7802:2` (`UserAdded`) and
/// `0x7802:3` (`UserRemoved`) in Blaze 2.11, and nested as `USER` inside [`UserData`] on
/// `lookupUser` / `lookupUsers` responses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserIdentification {
    pub account_id: i64,
    pub account_locale: u32,
    pub external_blob: Vec<u8>,
    pub external_id: u64,
    /// Non-zero 32-bit Blaze user ID (`ID`, `uint32`).
    pub blaze_id: u32,
    pub name: String,
    pub online: bool,
    pub persona_namespace: String,
}

impl TdfMessage for UserIdentification {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i64(tags::AID, self.account_id);
        s.insert_u32(tags::ALOC, self.account_locale);
        s.insert_blob(tags::EXBB, self.external_blob.clone());
        s.insert_u64(tags::EXID, self.external_id);
        s.insert_u32(tags::ID, self.blaze_id);
        s.insert_string(tags::NAME, &self.name);
        s.insert_bool(tags::ONLN, self.online);
        s.insert_string(tags::PID, &self.persona_namespace);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let persona_namespace = s
            .get(tags::PID)
            .and_then(Heat2Value::to_lossy_string)
            .unwrap_or_default();
        Ok(Self {
            account_id: s.get_i64(tags::AID)?.unwrap_or(0),
            account_locale: s.get_u32(tags::ALOC)?.unwrap_or(0),
            external_blob: s.get_blob(tags::EXBB)?.unwrap_or_default().to_vec(),
            external_id: s.get_u64(tags::EXID)?.unwrap_or(0),
            blaze_id: s.get_u32(tags::ID)?.unwrap_or(0),
            name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            online: s.get_bool(tags::ONLN)?.unwrap_or(false),
            persona_namespace,
        })
    }
}

/// Blaze 2.11 `Blaze::UserData` (`lookupUser` / `lookupUsers` payload: `EDAT`, `FLGS`, `USER`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserData {
    pub extended_data: UserSessionExtendedData,
    pub status_flags: u32,
    pub user: UserIdentification,
}

impl TdfMessage for UserData {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_struct(tags::EDAT, self.extended_data.to_heat2());
        s.insert_u32(tags::FLGS, self.status_flags);
        s.insert_struct(tags::USER, self.user.to_heat2());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let extended_data = match s.get_struct(tags::EDAT)? {
            Some(inner) => UserSessionExtendedData::from_heat2(inner)?,
            None => UserSessionExtendedData::default(),
        };
        let user = match s.get_struct(tags::USER)? {
            Some(inner) => UserIdentification::from_heat2(inner)?,
            None => UserIdentification::default(),
        };
        Ok(Self {
            extended_data,
            status_flags: s.get_u32(tags::FLGS)?.unwrap_or(0),
            user,
        })
    }
}

/// Blaze 2.11 `Blaze::UserSessionExtendedDataUpdate` notification (`DATA`, `USID: u32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserSessionExtendedDataUpdate {
    pub extended_data: UserSessionExtendedData,
    /// Non-zero 32-bit Blaze user session ID (`USID`, `uint32`).
    pub user_id: u32,
}

impl TdfMessage for UserSessionExtendedDataUpdate {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_struct(tags::DATA, self.extended_data.to_heat2());
        s.insert_u32(tags::USID, self.user_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let extended_data = match s.get_struct(tags::DATA)? {
            Some(inner) => UserSessionExtendedData::from_heat2(inner)?,
            None => UserSessionExtendedData::default(),
        };
        Ok(Self {
            extended_data,
            user_id: s.get_u32(tags::USID)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::UpdateNetworkInfoRequest` (`ADDR`, `NLMP`, `NQOS`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateNetworkInfoRequest {
    pub ip_pair: Option<IpPairAddress>,
    pub ping_site_latency_map: BTreeMap<String, i32>,
    pub qos_data: NetworkQosData,
}

impl TdfMessage for UpdateNetworkInfoRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        if let Some(pair) = self.ip_pair {
            s.insert_union(tags::ADDR, 2, Some(Heat2Value::Struct(pair.to_heat2())));
        } else {
            s.insert_union(tags::ADDR, UNION_ACTIVE_NONE, None);
        }
        let nlmp: Vec<(Heat2Value, Heat2Value)> = self
            .ping_site_latency_map
            .iter()
            .map(|(k, &v)| (Heat2Value::String(k.clone()), Heat2Value::Int32(v)))
            .collect();
        s.insert_map(tags::NLMP, nlmp);
        s.insert_struct(tags::NQOS, self.qos_data.to_heat2());
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let ip_pair = match s.get_union(tags::ADDR)? {
            Some((2, Some(Heat2Value::Struct(inner)))) => Some(IpPairAddress::from_heat2(inner)?),
            Some((3, Some(Heat2Value::Struct(inner)))) => {
                let addr = IpAddress::from_heat2(inner)?;
                Some(IpPairAddress::new(
                    Ipv4Addr::UNSPECIFIED,
                    0,
                    addr.ip,
                    addr.port,
                ))
            }
            _ => None,
        };
        let mut ping_site_latency_map = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::NLMP)? {
            for (k, v) in entries {
                if let (Some(ks), Some(vi)) = (k.to_lossy_string(), v.as_u32_lossy()) {
                    ping_site_latency_map.insert(ks, vi as i32);
                }
            }
        }
        let qos_data = match s.get_struct(tags::NQOS)? {
            Some(inner) => NetworkQosData::from_heat2(inner)?,
            None => NetworkQosData::default(),
        };
        Ok(Self {
            ip_pair,
            ping_site_latency_map,
            qos_data,
        })
    }
}

/// Blaze 2.11 `Blaze::LookupUsersRequest` (`LTYP: i32`, `ULST: list<UserIdentification>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookupUsersRequest {
    pub lookup_type: i32,
    pub users: Vec<UserIdentification>,
}

impl TdfMessage for LookupUsersRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i32(tags::LTYP, self.lookup_type);
        let ulst: Vec<Heat2Value> = self
            .users
            .iter()
            .map(|u| Heat2Value::Struct(u.to_heat2()))
            .collect();
        s.insert_list(tags::ULST, ulst);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut users = Vec::new();
        if let Some(items) = s.get_list(tags::ULST)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    users.push(UserIdentification::from_heat2(inner)?);
                }
            }
        }
        Ok(Self {
            lookup_type: s.get_i32(tags::LTYP)?.unwrap_or(0),
            users,
        })
    }
}

/// Blaze 2.11 `Blaze::LookupUsersResponse` (`ULST: list<UserData>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LookupUsersResponse {
    pub users: Vec<UserData>,
}

impl TdfMessage for LookupUsersResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let ulst: Vec<Heat2Value> = self
            .users
            .iter()
            .map(|u| Heat2Value::Struct(u.to_heat2()))
            .collect();
        s.insert_list(tags::ULST, ulst);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut users = Vec::new();
        if let Some(items) = s.get_list(tags::ULST)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    users.push(UserData::from_heat2(inner)?);
                }
            }
        }
        Ok(Self { users })
    }
}
