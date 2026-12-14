//! Typed request parsers for Blaze 3.15 `GameManager` (`0x0004`) RPCs.

use std::collections::BTreeMap;

use crate::heat2::{Tag, TdfStruct, TdfValue, UNION_UNSET, format_tdf_summary};

use super::catalog::*;

pub(crate) fn val_i64(val: &TdfValue, default: i64) -> i64 {
    val.as_i64().unwrap_or(default)
}
pub(crate) fn val_u64(val: &TdfValue) -> u64 {
    val.as_u64().unwrap_or(0)
}
pub(crate) fn val_u32(val: &TdfValue) -> u32 {
    val.as_i64().unwrap_or(0).max(0) as u32
}
pub(crate) fn val_i32(val: &TdfValue, default: i32) -> i32 {
    val.as_i64().map_or(default, |v| v as i32)
}
pub(crate) fn opt_pos_u32(val: &TdfValue) -> Option<u32> {
    val.as_i64().filter(|&x| x > 0).map(|x| x as u32)
}
pub(crate) fn opt_pos_u64(val: &TdfValue) -> Option<u64> {
    val.as_u64().filter(|&x| x > 0)
}
pub(crate) fn val_u16_or(val: &TdfValue, default: i64) -> u16 {
    val.as_i64().unwrap_or(default).max(0) as u16
}
pub(crate) fn val_bool(val: &TdfValue, default: i64) -> bool {
    val_i64(val, default) != 0
}
pub(crate) fn val_str(val: &TdfValue) -> String {
    val.as_str().unwrap_or("").to_owned()
}
pub(crate) fn val_blob(val: &TdfValue) -> Vec<u8> {
    val.as_blob().unwrap_or(&[]).to_vec()
}

pub(crate) fn is_unset_union(val: &TdfValue) -> bool {
    matches!(
        val,
        TdfValue::Union {
            active: UNION_UNSET,
            value: None
        }
    )
}

pub(crate) fn record_unknown(out: &mut Vec<String>, parent: &str, tag: Tag, val: &TdfValue) {
    let mut single = TdfStruct::new();
    single.insert(tag, val.clone());
    let summary = format_tdf_summary(&single);
    out.push(if parent.is_empty() {
        summary
    } else {
        format!("{parent}.{summary}")
    });
}

macro_rules! parse_fields {
    ($fields:expr, $unknown:expr, $parent:expr, $val:ident => {
        $($($tag:literal)|+ => $body:expr),* $(,)?
    }) => {
        for (&_tag, $val) in $fields.iter() {
            match _tag {
                $(t if $(t == const { $crate::heat2::Tag::from_str_const($tag) })||+ => { $body } )*
                _ => $crate::v3_common::gamemanager::requests::record_unknown($unknown, $parent, _tag, $val),
            }
        }
    };
}
pub(crate) use parse_fields;

pub(crate) fn parse_threshold_only(
    val: &TdfValue,
    parent: &str,
    unknown: &mut Vec<String>,
) -> Option<String> {
    let mut out = None;
    if let Some(sub) = val.as_struct() {
        parse_fields!(sub, unknown, parent, v => {
            "THLD" => out = v.as_str().map(str::to_owned),
        });
    }
    out
}

/// Generates the 25 GameManager RPC request types whose wire schema differs between Blaze 3.15
/// (`u32` game/session IDs) and Blaze 3.19 (`u64` game/session IDs) only in the ID integer width.
macro_rules! define_gm_gid_requests {
    ($id:ty, $val_id:path, $opt_pos_id:path, $with_id:ident) => {
        #[derive(Debug, Clone, Default)]
        pub struct CancelMatchmakingRequest {
            pub msid: $id,
            pub unknown_tags: Vec<String>,
        }

        impl CancelMatchmakingRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "MSID" => req.msid = $val_id(val),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct CreateGameRequest {
            pub admin_list: Vec<i64>,
            pub game_attributes: std::collections::BTreeMap<String, String>,
            pub group_id: Option<(u16, u16, i64)>,
            pub entry_criteria: std::collections::BTreeMap<String, String>,
            pub game_create_token: String,
            pub game_entry_type: i64,
            pub game_name: String,
            pub game_settings: u32,
            pub game_type: String,
            pub game_url: String,
            pub host_network_addresses: Vec<$crate::heat2::TdfValue>,
            pub ignore_entry_criteria: bool,
            pub mesh_attributes: std::collections::BTreeMap<String, String>,
            pub not_resetable: bool,
            pub network_topology: i64,
            pub player_attributes: std::collections::BTreeMap<String, String>,
            pub slot_capacities: Vec<u16>,
            pub persisted_game_id: String,
            pub persisted_game_secret: Vec<u8>,
            pub max_player_capacity: u16,
            pub presence_mode: i64,
            pub queue_capacity: u16,
            pub reserved_game_id: $id,
            pub seat_ids: Vec<i64>,
            pub session_id_list: Vec<i64>,
            pub slot_type: i64,
            pub team_capacity: u16,
            pub team_ids: Vec<u16>,
            pub team_index: u16,
            pub voip_topology: i64,
            pub protocol_version: String,
            pub unknown_tags: Vec<String>,
        }

        impl CreateGameRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::{
                    val_blob, val_bool, val_i64, val_str, val_u16_or,
                };
                let mut req = Self {
                    presence_mode: PRESENCE_MODE_STANDARD,
                    team_index: 0xFFFF,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "ADMN" => req.admin_list = val.as_i64_list(),
                        "ATTR" => req.game_attributes = val.as_str_map(),
                        "BTPL" => req.group_id = val.as_object_id(),
                        "CRIT" => req.entry_criteria = val.as_str_map(),
                        "GCTR" => req.game_create_token = val_str(val),
                        "GENT" => req.game_entry_type = val_i64(val, GAME_ENTRY_TYPE_DIRECT),
                        "GNAM" => req.game_name = val_str(val),
                        "GSET" => req.game_settings = val_i64(val, 0) as u32,
                        "GTYP" => req.game_type = val_str(val),
                        "GURL" => req.game_url = val_str(val),
                        "HNET" => if let Some(items) = val.as_list() { req.host_network_addresses = items.to_vec(); },
                        "IGNO" => req.ignore_entry_criteria = val_bool(val, 0),
                        "MATR" => req.mesh_attributes = val.as_str_map(),
                        "NRES" => req.not_resetable = val_bool(val, 0),
                        "NTOP" => req.network_topology = val_i64(val, TOPOLOGY_CLIENT_SERVER_DEDICATED),
                        "PATT" => req.player_attributes = val.as_str_map(),
                        "PCAP" => req.slot_capacities = val.as_i64_list().into_iter().map(|x| x.max(0) as u16).collect(),
                        "PGID" => req.persisted_game_id = val_str(val),
                        "PGSC" => req.persisted_game_secret = val_blob(val),
                        "PMAX" => req.max_player_capacity = val_u16_or(val, 0),
                        "PRES" => req.presence_mode = val_i64(val, PRESENCE_MODE_STANDARD),
                        "QCAP" => req.queue_capacity = val_u16_or(val, 0),
                        "RGID" => req.reserved_game_id = $val_id(val),
                        "SEAT" => req.seat_ids = val.as_i64_list(),
                        "SIDL" => req.session_id_list = val.as_i64_list(),
                        "SLOT" => req.slot_type = val_i64(val, SLOT_PUBLIC),
                        "TCAP" => req.team_capacity = val_u16_or(val, 0),
                        "TIDS" => req.team_ids = val.as_i64_list().into_iter().map(|x| x as u16).collect(),
                        "TIDX" => req.team_index = val_i64(val, 0xFFFF) as u16,
                        "VOIP" => req.voip_topology = val_i64(val, VOIP_DISABLED),
                        "VSTR" => req.protocol_version = val_str(val),
                    }
                );
                req
            }

            /// Encode all 31 members of `CreateGameRequest` for `NotifyCreateDynamicDedicatedServerGame (4:220)`.
            pub fn encode_tdf(&self) -> $crate::heat2::TdfStruct {
                let (c, t, id) = self.group_id.unwrap_or((0, 0, 0));
                $crate::heat2::TdfStruct::new()
                    .with_i64_list("ADMN", self.admin_list.iter().copied())
                    .with_str_btree("ATTR", &self.game_attributes)
                    .with_object_id("BTPL", c, t, id)
                    .with_str_btree("CRIT", &self.entry_criteria)
                    .with_str("GCTR", &self.game_create_token)
                    .with_i64("GENT", self.game_entry_type)
                    .with_str("GNAM", &self.game_name)
                    .with_u32("GSET", self.game_settings)
                    .with_str("GTYP", &self.game_type)
                    .with_str("GURL", &self.game_url)
                    .with_list(
                        "HNET",
                        $crate::heat2::WireType::Struct,
                        self.host_network_addresses.clone(),
                    )
                    .with_bool("IGNO", self.ignore_entry_criteria)
                    .with_str_btree("MATR", &self.mesh_attributes)
                    .with_bool("NRES", self.not_resetable)
                    .with_i64("NTOP", self.network_topology)
                    .with_str_btree("PATT", &self.player_attributes)
                    .with_i64_list("PCAP", self.slot_capacities.iter().map(|&v| i64::from(v)))
                    .with_str("PGID", &self.persisted_game_id)
                    .with_blob("PGSC", self.persisted_game_secret.clone())
                    .with_u16("PMAX", self.max_player_capacity)
                    .with_i64("PRES", self.presence_mode)
                    .with_u16("QCAP", self.queue_capacity)
                    .$with_id("RGID", self.reserved_game_id)
                    .with_i64_list("SEAT", self.seat_ids.iter().copied())
                    .with_i64_list("SIDL", self.session_id_list.iter().copied())
                    .with_i64("SLOT", self.slot_type)
                    .with_u16("TCAP", self.team_capacity)
                    .with_i64_list("TIDS", self.team_ids.iter().map(|&v| i64::from(v)))
                    .with_u16("TIDX", self.team_index)
                    .with_i64("VOIP", self.voip_topology)
                    .with_str("VSTR", &self.protocol_version)
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct DestroyGameRequest {
            pub gid: $id,
            pub reason: i64,
            pub unknown_tags: Vec<String>,
        }

        impl DestroyGameRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "REAS" => req.reason = val_i64(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct UpdateMeshConnectionRequest {
            pub gid: $id,
            pub targets: Vec<PlayerConnectionStatus>,
            pub unknown_tags: Vec<String>,
        }

        impl UpdateMeshConnectionRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "TARG" => for sub in val
                            .as_list()
                            .into_iter()
                            .flatten()
                            .filter_map($crate::heat2::TdfValue::as_struct)
                        {
                            let mut entry = PlayerConnectionStatus::default();
                            $crate::v3_common::gamemanager::requests::parse_fields!(
                                sub,
                                &mut req.unknown_tags,
                                "TARG[]",
                                v => {
                                    "FLGS" => entry.flags = PlayerConnectionFlags(val_i64(v, 0) as u32),
                                    "PID" => entry.pid = val_i64(v, 0),
                                    "STAT" => entry.status = val_i64(v, 0),
                                }
                            );
                            req.targets.push(entry);
                        },
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct UpdateGameSessionRequest {
            pub gid: $id,
            pub xnnc: Vec<u8>,
            pub xses: Vec<u8>,
            pub unknown_tags: Vec<String>,
        }

        impl UpdateGameSessionRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_blob;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "XNNC" => req.xnnc = val_blob(val),
                        "XSES" => req.xses = val_blob(val),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct UpdateGameHostMigrationStatusRequest {
            pub gid: $id,
            pub migration_type: i64,
            pub unknown_tags: Vec<String>,
        }

        impl UpdateGameHostMigrationStatusRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "MTYP" => req.migration_type = val_i64(val, HOST_MIGRATION_TOPOLOGY),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct EjectHostRequest {
            pub gid: $id,
            pub unknown_tags: Vec<String>,
        }

        impl EjectHostRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetPlayerAttributesRequest {
            pub attrs: std::collections::BTreeMap<String, String>,
            pub gid: $id,
            pub pid: i64,
            pub unknown_tags: Vec<String>,
        }

        impl SetPlayerAttributesRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "ATTR" => req.attrs = val.as_str_map(),
                        "GID" => req.gid = $val_id(val),
                        "PID" => req.pid = val_i64(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct AdvanceGameStateRequest {
            pub gid: $id,
            pub new_state: i64,
            pub unknown_tags: Vec<String>,
        }

        impl AdvanceGameStateRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self {
                    new_state: GAME_STATE_IN_GAME,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "GSTA" => req.new_state = val_i64(val, GAME_STATE_IN_GAME),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetGameSettingsRequest {
            pub gid: $id,
            pub settings: u32,
            pub unknown_tags: Vec<String>,
        }

        impl SetGameSettingsRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self {
                    settings: DEFAULT_GAME_SETTINGS,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "GSET" | "ATTR" => req.settings = val_i64(val, 0) as u32,
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetPlayerCapacityRequest {
            pub gid: $id,
            pub slot_capacities: Vec<u16>,
            pub team_capacity: Option<u16>,
            pub unknown_tags: Vec<String>,
        }

        impl SetPlayerCapacityRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_u16_or;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "PCAP" | "CAP" => req.slot_capacities = val.as_i64_list().into_iter().map(|x| x.max(0) as u16).collect(),
                        "TCAP" => req.team_capacity = Some(val_u16_or(val, 0)),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetPresenceModeRequest {
            pub gid: $id,
            pub presence_mode: i64,
            pub unknown_tags: Vec<String>,
        }

        impl SetPresenceModeRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self {
                    presence_mode: PRESENCE_MODE_STANDARD,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "PRES" => req.presence_mode = val_i64(val, PRESENCE_MODE_STANDARD),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetGameAttributesRequest {
            pub attrs: std::collections::BTreeMap<String, String>,
            pub gid: $id,
            pub unknown_tags: Vec<String>,
        }

        impl SetGameAttributesRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "ATTR" => req.attrs = val.as_str_map(),
                        "GID" => req.gid = $val_id(val),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetPlayerCustomDataRequest {
            pub custom_data: Vec<u8>,
            pub gid: $id,
            pub pid: i64,
            pub unknown_tags: Vec<String>,
        }

        impl SetPlayerCustomDataRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::{val_blob, val_i64};
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "CDAT" | "BLOB" => req.custom_data = val_blob(val),
                        "GID" => req.gid = $val_id(val),
                        "PID" => req.pid = val_i64(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct UpdateGameNameRequest {
            pub gid: $id,
            pub name: String,
            pub unknown_tags: Vec<String>,
        }

        impl UpdateGameNameRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_str;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "GNAM" => req.name = val_str(val),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct UpdateAdminListRequest {
            pub gid: $id,
            pub target_uid: i64,
            pub unknown_tags: Vec<String>,
        }

        impl UpdateAdminListRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "UID" | "PID" | "ALST" => req.target_uid = val_i64(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct BanPlayerRequest {
            pub context: u16,
            pub gid: $id,
            pub player_ids: Vec<i64>,
            pub reason: i64,
            pub unknown_tags: Vec<String>,
        }

        impl BanPlayerRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self {
                    reason: PLAYER_REMOVED_KICKED_WITH_BAN,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "CNTX" => req.context = val_i64(val, 0).clamp(0, i64::from(u16::MAX)) as u16,
                        "GID" => req.gid = $val_id(val),
                        "PID" => if let Some(id) = val.as_i64().filter(|&x| x > 0) { req.player_ids.push(id); },
                        "PLST" => for id in val.as_i64_list() {
                            if id > 0 && !req.player_ids.contains(&id) {
                                req.player_ids.push(id);
                            }
                        },
                        "REAS" => req.reason = val_i64(val, PLAYER_REMOVED_KICKED_WITH_BAN),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct RemovePlayerFromBannedListRequest {
            pub gid: $id,
            pub pid: i64,
            pub unknown_tags: Vec<String>,
        }

        impl RemovePlayerFromBannedListRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "PID" | "UID" => req.pid = val_i64(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct GameIdOnlyRequest {
            pub gid: $id,
            pub unknown_tags: Vec<String>,
        }

        impl GameIdOnlyRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct MigrateGameRequest {
            pub gid: $id,
            pub new_host_id: i64,
            pub migration_type: i64,
            pub unknown_tags: Vec<String>,
        }

        impl MigrateGameRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self {
                    migration_type: HOST_MIGRATION_TOPOLOGY,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "HOST" | "NHID" | "PID" => req.new_host_id = val_i64(val, 0),
                        "MTYP" | "PMIG" => req.migration_type = val_i64(val, HOST_MIGRATION_TOPOLOGY),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct AddQueuedPlayerToGameRequest {
            pub gid: $id,
            pub pid: i64,
            pub slot_type: i64,
            pub team_index: u16,
            pub unknown_tags: Vec<String>,
        }

        impl AddQueuedPlayerToGameRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self {
                    slot_type: SLOT_PUBLIC,
                    team_index: 0xFFFF,
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "PID" | "UID" => req.pid = val_i64(val, 0),
                        "SLOT" => req.slot_type = val_i64(val, SLOT_PUBLIC),
                        "TIDX" => req.team_index = val_i64(val, 0xFFFF) as u16,
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SetPlayerTeamRequest {
            pub gid: $id,
            pub pid: i64,
            pub team_index: u16,
            pub unknown_tags: Vec<String>,
        }

        impl SetPlayerTeamRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::{val_i64, val_u16_or};
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "PID" | "UID" => req.pid = val_i64(val, 0),
                        "TIDX" => req.team_index = val_u16_or(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct ChangeGameTeamIdRequest {
            pub gid: $id,
            pub new_team_id: u16,
            pub old_team_id: u16,
            pub team_index: u16,
            pub unknown_tags: Vec<String>,
        }

        impl ChangeGameTeamIdRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_u16_or;
                let mut req = Self::default();
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "NTID" => req.new_team_id = val_u16_or(val, 0),
                        "OTID" => req.old_team_id = val_u16_or(val, 0),
                        "TIDX" => req.team_index = val_u16_or(val, 0),
                    }
                );
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct SwapPlayersTeamRequest {
            pub gid: $id,
            pub swaps: Vec<(i64, i64)>,
            pub unknown_tags: Vec<String>,
        }

        impl SwapPlayersTeamRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                use $crate::v3_common::gamemanager::requests::val_i64;
                let mut req = Self::default();
                let (mut p1, mut p2) = (None, None);
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "GID" => req.gid = $val_id(val),
                        "LGAM" | "SWAP" | "PLST" => {
                            for sub in val
                                .as_list()
                                .into_iter()
                                .flatten()
                                .filter_map($crate::heat2::TdfValue::as_struct)
                            {
                                let (mut a, mut b) = (0, 0);
                                $crate::v3_common::gamemanager::requests::parse_fields!(
                                    sub,
                                    &mut req.unknown_tags,
                                    "SWAP[]",
                                    v => {
                                        "PID1" | "PID" | "UID1" => a = val_i64(v, 0),
                                        "PID2" | "UID2" => b = val_i64(v, 0),
                                    }
                                );
                                if a > 0 && b > 0 {
                                    req.swaps.push((a, b));
                                }
                            }
                        },
                        "PID1" | "PID" => p1 = val.as_i64(),
                        "PID2" => p2 = val.as_i64(),
                    }
                );
                if let (Some(a), Some(b)) = (p1, p2)
                    && a > 0
                    && b > 0
                {
                    req.swaps.push((a, b));
                }
                req
            }
        }

        #[derive(Debug, Clone, Default)]
        pub struct GetGameDataRequest {
            pub list_config_name: String,
            pub game_ids: Vec<$id>,
            pub persisted_game_ids: Vec<String>,
            pub unknown_tags: Vec<String>,
        }

        impl GetGameDataRequest {
            pub fn parse(fields: &$crate::heat2::TdfStruct) -> Self {
                let mut req = Self {
                    list_config_name: DEFAULT_LIST_CONFIG_NAME.to_owned(),
                    ..Self::default()
                };
                $crate::v3_common::gamemanager::requests::parse_fields!(
                    fields,
                    &mut req.unknown_tags,
                    "",
                    val => {
                        "DNAM" => req.list_config_name = val.as_str().unwrap_or(DEFAULT_LIST_CONFIG_NAME).to_owned(),
                        "GLST" | "GIDL" => req.game_ids = val.as_i64_list().into_iter().filter(|&id| id > 0).map(|id| id as $id).collect(),
                        "PIDL" | "PGID" => match val.as_str() {
                            Some(s) if !s.is_empty() => req.persisted_game_ids.push(s.to_owned()),
                            Some(_) => {}
                            None => req.persisted_game_ids = val.as_str_list(),
                        },
                        "GID" => if let Some(id) = $opt_pos_id(val) { req.game_ids.push(id); },
                    }
                );
                req
            }
        }
    };
}
pub(crate) use define_gm_gid_requests;

// ============================================================================
// Typed `MatchmakingCriteriaData` & Sub-Rules
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct GenericRulePrefs {
    pub name: String,
    pub threshold: String,
    pub desired_values: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct GameSizeRulePrefs {
    pub is_single_group_match: u8,
    pub max_player_capacity: u16,
    pub desired_player_count: u16,
    pub min_player_count: u16,
    pub threshold: String,
}

impl Default for GameSizeRulePrefs {
    fn default() -> Self {
        Self {
            is_single_group_match: 0,
            max_player_capacity: 1,
            desired_player_count: 1,
            min_player_count: 1,
            threshold: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RosterSizeRulePrefs {
    pub max_player_capacity: u16,
    pub min_player_count: u16,
}

impl Default for RosterSizeRulePrefs {
    fn default() -> Self {
        Self {
            max_player_capacity: 0xFFFF,
            min_player_count: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TeamSizeRulePrefs {
    pub max_player_capacity: u16,
    pub desired_player_count: u16,
    pub min_player_count: u16,
    pub max_team_size_diff: u16,
    pub threshold: String,
    pub team_id: u16,
    pub team_id_list: Vec<u16>,
}

impl Default for TeamSizeRulePrefs {
    fn default() -> Self {
        Self {
            max_player_capacity: 0,
            desired_player_count: 0,
            min_player_count: 0,
            max_team_size_diff: 0,
            threshold: String::new(),
            team_id: 0xFFFF,
            team_id_list: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SkillRulePrefs {
    pub skill_desired: i64,
    pub rule_name: String,
    pub value_override: i64,
    pub threshold: String,
}

#[derive(Debug, Clone)]
pub struct UedRuleCriteria {
    pub client_value: i64,
    pub name: String,
    pub override_value: i64,
    pub threshold: String,
}

impl Default for UedRuleCriteria {
    fn default() -> Self {
        Self {
            client_value: i64::MIN,
            name: String::new(),
            override_value: i64::MIN,
            threshold: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RankedGameRulePrefs {
    pub threshold: String,
    pub value: i64,
}

impl Default for RankedGameRulePrefs {
    fn default() -> Self {
        Self {
            threshold: String::new(),
            value: RANKED_PREF_UNRANKED,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VirtualGameRulePrefs {
    pub threshold: String,
    pub value: i64,
}

impl Default for VirtualGameRulePrefs {
    fn default() -> Self {
        Self {
            threshold: String::new(),
            value: VIRTUAL_PREF_STANDARD,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PlayerConnectionStatus {
    pub flags: PlayerConnectionFlags,
    pub pid: i64,
    pub status: i64,
}

#[derive(Debug, Clone, Default)]
pub struct MatchmakingCriteriaData {
    pub dnf_max_percent: Option<i64>,
    pub geo_threshold: Option<String>,
    pub game_name_substring: Option<String>,
    pub host_balancing_threshold: Option<String>,
    pub ping_site_threshold: Option<String>,
    pub ranked_rule: Option<RankedGameRulePrefs>,
    pub generic_rules: Vec<GenericRulePrefs>,
    pub roster_size: Option<RosterSizeRulePrefs>,
    pub game_size: Option<GameSizeRulePrefs>,
    pub skill_rules: Vec<SkillRulePrefs>,
    pub team_size: Option<TeamSizeRulePrefs>,
    pub ued_rules: BTreeMap<String, UedRuleCriteria>,
    pub host_viability_threshold: Option<String>,
    pub virtual_game_rule: Option<VirtualGameRulePrefs>,
    pub has_custom_criteria: bool,
}

impl MatchmakingCriteriaData {
    pub fn parse(fields: &TdfStruct, unknown: &mut Vec<String>) -> Self {
        let mut crit = Self::default();
        parse_fields!(fields, unknown, "CRIT", val => {
            "CUST" => crit.has_custom_criteria = true,
            "DNF" => if let Some(sub) = val.as_struct() {
                let mut dnf = 101;
                parse_fields!(sub, unknown, "CRIT.DNF", v => {
                    "DNF" => dnf = val_i64(v, 101),
                });
                crit.dnf_max_percent = Some(dnf);
            },
            "GEO" => crit.geo_threshold = parse_threshold_only(val, "CRIT.GEO", unknown),
            "NAT" => crit.host_balancing_threshold = parse_threshold_only(val, "CRIT.NAT", unknown),
            "PSR" => crit.ping_site_threshold = parse_threshold_only(val, "CRIT.PSR", unknown),
            "VIAB" => crit.host_viability_threshold = parse_threshold_only(val, "CRIT.VIAB", unknown),
            "GNAM" => if let Some(sub) = val.as_struct() {
                parse_fields!(sub, unknown, "CRIT.GNAM", v => {
                    "SUBS" => crit.game_name_substring = v.as_str().filter(|s| !s.is_empty()).map(str::to_owned),
                });
            },
            "RANK" => if let Some(sub) = val.as_struct() {
                let mut rule = RankedGameRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.RANK", v => {
                    "THLD" => rule.threshold = val_str(v),
                    "VALU" => rule.value = val_i64(v, RANKED_PREF_ABSTAIN),
                });
                crit.ranked_rule = Some(rule);
            },
            "RLST" => for sub in val.as_list().into_iter().flatten().filter_map(TdfValue::as_struct) {
                let mut gr = GenericRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.RLST[]", v => {
                    "NAME" => gr.name = val_str(v),
                    "THLD" => gr.threshold = val_str(v),
                    "VALU" => gr.desired_values = v.as_str_list(),
                });
                crit.generic_rules.push(gr);
            },
            "RSZR" => if let Some(sub) = val.as_struct() {
                let mut r = RosterSizeRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.RSZR", v => {
                    "PCAP" => r.max_player_capacity = val_u16_or(v, 0xFFFF),
                    "PMIN" => r.min_player_count = val_u16_or(v, 0),
                });
                crit.roster_size = Some(r);
            },
            "SIZE" => if let Some(sub) = val.as_struct() {
                let mut sz = GameSizeRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.SIZE", v => {
                    "ISSG" => sz.is_single_group_match = val_i64(v, 0) as u8,
                    "PCAP" => sz.max_player_capacity = val_u16_or(v, 1),
                    "PCNT" => sz.desired_player_count = val_u16_or(v, 1),
                    "PMIN" => sz.min_player_count = val_u16_or(v, 1),
                    "THLD" => sz.threshold = val_str(v),
                });
                crit.game_size = Some(sz);
            },
            "SKLZ" => for sub in val.as_list().into_iter().flatten().filter_map(TdfValue::as_struct) {
                let mut sk = SkillRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.SKLZ[]", v => {
                    "SKDS" => sk.skill_desired = val_i64(v, 0),
                    "SKRN" => sk.rule_name = val_str(v),
                    "SVOR" => sk.value_override = val_i64(v, 0),
                    "THLD" => sk.threshold = val_str(v),
                });
                crit.skill_rules.push(sk);
            },
            "TEAM" => if let Some(sub) = val.as_struct() {
                let mut tm = TeamSizeRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.TEAM", v => {
                    "PCAP" => tm.max_player_capacity = val_u16_or(v, 0),
                    "PCNT" => tm.desired_player_count = val_u16_or(v, 0),
                    "PMIN" => tm.min_player_count = val_u16_or(v, 0),
                    "SDIF" => tm.max_team_size_diff = val_u16_or(v, 0),
                    "THLD" => tm.threshold = val_str(v),
                    "TID" => tm.team_id = val_i64(v, 0xFFFF) as u16,
                    "TLST" => tm.team_id_list = v.as_i64_list().into_iter().map(|x| x as u16).collect(),
                });
                crit.team_size = Some(tm);
            },
            "UED" => for (k, v) in val.as_map().into_iter().flatten() {
                let mut u = UedRuleCriteria::default();
                if let Some(sub) = v.as_struct() {
                    parse_fields!(sub, unknown, "CRIT.UED[]", sv => {
                        "CVAL" => u.client_value = val_i64(sv, i64::MIN),
                        "NAME" => u.name = val_str(sv),
                        "OVAL" => u.override_value = val_i64(sv, i64::MIN),
                        "THLD" => u.threshold = val_str(sv),
                    });
                }
                crit.ued_rules.insert(val_str(k), u);
            },
            "VIRT" => if let Some(sub) = val.as_struct() {
                let mut vr = VirtualGameRulePrefs::default();
                parse_fields!(sub, unknown, "CRIT.VIRT", v => {
                    "THLD" => vr.threshold = val_str(v),
                    "VALU" => vr.value = val_i64(v, VIRTUAL_PREF_ABSTAIN),
                });
                crit.virtual_game_rule = Some(vr);
            },
        });
        crit
    }

    /// Find the first generic matchmaking rule matching any of `names` (ASCII case-insensitive).
    pub fn generic_rule(&self, names: &[&str]) -> Option<&GenericRulePrefs> {
        self.generic_rules
            .iter()
            .find(|r| names.iter().any(|n| r.name.eq_ignore_ascii_case(n)))
    }

    /// Return the first non-empty, non-`"abstain"` desired value for a generic rule matching `names`.
    pub fn generic_rule_first_value(&self, names: &[&str]) -> Option<&str> {
        self.generic_rule(names)?
            .desired_values
            .first()
            .map(String::as_str)
            .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("abstain"))
    }
}

// ============================================================================
// Typed Request Structs for Blaze 3.15 `GameManager` RPCs
// ============================================================================

define_gm_gid_requests!(u32, val_u32, opt_pos_u32, with_u32);

#[derive(Debug, Clone, Default)]
pub struct StartMatchmakingRequest {
    pub game_attributes: BTreeMap<String, String>,
    pub group_id: Option<(u16, u16, i64)>,
    pub criteria: MatchmakingCriteriaData,
    pub duration_ms: u32,
    pub entry_criteria: BTreeMap<String, String>,
    pub game_entry_type: i64,
    pub game_name: String,
    pub game_settings: u32,
    pub game_protocol_version: String,
    pub ignore_entry_criteria: bool,
    pub mode: MatchmakingMode,
    pub network_topology: i64,
    pub player_attributes: BTreeMap<String, String>,
    pub player_id_list: Vec<i64>,
    pub max_player_capacity: u16,
    pub player_network_addr: Option<TdfValue>,
    pub queue_capacity: u16,
    pub session_id_list: Vec<i64>,
    pub voip_topology: i64,
    pub unknown_tags: Vec<String>,
}

impl StartMatchmakingRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self::default();
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "ATTR" => req.game_attributes = val.as_str_map(),
            "BTPL" => req.group_id = val.as_object_id(),
            "CRIT" => if let Some(sub) = val.as_struct() {
                req.criteria = MatchmakingCriteriaData::parse(sub, &mut req.unknown_tags);
            },
            "DUR" => req.duration_ms = val_u32(val),
            "ECRI" => req.entry_criteria = val.as_str_map(),
            "GENT" => req.game_entry_type = val_i64(val, GAME_ENTRY_TYPE_DIRECT),
            "GNAM" => req.game_name = val_str(val),
            "GSET" => req.game_settings = val_i64(val, 0) as u32,
            "GVER" => req.game_protocol_version = val_str(val),
            "IGNO" => req.ignore_entry_criteria = val_bool(val, 0),
            "MODE" => req.mode = MatchmakingMode(val_i64(val, 0) as u32),
            "NTOP" => req.network_topology = val_i64(val, TOPOLOGY_CLIENT_SERVER_DEDICATED),
            "PATT" => req.player_attributes = val.as_str_map(),
            "PLST" => req.player_id_list = val.as_i64_list(),
            "PMAX" => req.max_player_capacity = val_u16_or(val, 0),
            "PNET" => if !is_unset_union(val) { req.player_network_addr = Some(val.clone()); },
            "QCAP" => req.queue_capacity = val_u16_or(val, 0),
            "SIDL" => req.session_id_list = val.as_i64_list(),
            "VOIP" => req.voip_topology = val_i64(val, VOIP_DISABLED),
        });
        req
    }

    pub fn effective_timeout_ms(&self) -> u64 {
        if self.duration_ms == 0 {
            u64::from(DEFAULT_MATCHMAKING_DURATION_MS)
        } else {
            u64::from(self.duration_ms).clamp(1_000, 300_000)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct JoinGameRequest {
    pub player_attributes: BTreeMap<String, String>,
    pub group_id: Option<(u16, u16, i64)>,
    pub game_entry_type: i64,
    pub gid: u32,
    pub protocol_version: String,
    pub join_method: i64,
    pub player_id_list: Vec<i64>,
    pub player_network_addr: Option<TdfValue>,
    pub requested_slot_id: u8,
    pub slot_type: i64,
    pub team_index: u16,
    pub target_user_id: i64,
    pub target_exid: i64,
    pub target_name: String,
    pub target_exbb: Vec<u8>,
    pub unknown_tags: Vec<String>,
}

impl JoinGameRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self {
            join_method: JOIN_BY_BROWSING,
            requested_slot_id: 0xFF,
            team_index: 0xFFFF,
            ..Self::default()
        };
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "ATTR" => req.player_attributes = val.as_str_map(),
            "BTPL" => req.group_id = val.as_object_id(),
            "GENT" => req.game_entry_type = val_i64(val, GAME_ENTRY_TYPE_DIRECT),
            "GID" => req.gid = val_u32(val),
            "GVER" => req.protocol_version = val_str(val),
            "JMET" => req.join_method = val_i64(val, JOIN_BY_BROWSING),
            "PLST" => req.player_id_list = val.as_i64_list(),
            "PNET" => if !is_unset_union(val) { req.player_network_addr = Some(val.clone()); },
            "SLID" => req.requested_slot_id = val_i64(val, 0xFF) as u8,
            "SLOT" => req.slot_type = val_i64(val, SLOT_PUBLIC),
            "TIDX" => req.team_index = val_i64(val, 0xFFFF) as u16,
            "USER" => if let Some(sub) = val.as_struct() {
                parse_fields!(sub, &mut req.unknown_tags, "USER", uv => {
                    "ID" => req.target_user_id = val_i64(uv, 0),
                    "EXID" | "AID" => if let Some(v) = uv.as_i64().filter(|&x| x != 0) { req.target_exid = v; },
                    "NAME" => if let Some(s) = uv.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                        req.target_name = s.to_owned();
                    },
                    "EXBB" => if let Some(b) = uv.as_blob() { req.target_exbb = b.to_vec(); },
                    "ALOC" => {},
                });
            },
        });
        req
    }
}

#[derive(Debug, Clone, Default)]
pub struct RemovePlayerRequest {
    pub group_id: Option<(u16, u16, i64)>,
    pub context: u16,
    pub gid: u32,
    pub pid: i64,
    pub reason: i64,
    pub unknown_tags: Vec<String>,
}

impl RemovePlayerRequest {
    pub fn parse(fields: &TdfStruct, default_reason: i64) -> Self {
        let mut req = Self {
            reason: default_reason,
            ..Self::default()
        };
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "BTPL" => req.group_id = val.as_object_id(),
            "CNTX" => req.context = val_i64(val, 0).clamp(0, i64::from(u16::MAX)) as u16,
            "GID" => req.gid = val_u32(val),
            "PID" => req.pid = val_i64(val, 0),
            "REAS" => req.reason = val_i64(val, default_reason),
        });
        req
    }
}

#[derive(Debug, Clone, Default)]
pub struct GetGameListRequest {
    pub list_config_name: String,
    pub criteria: MatchmakingCriteriaData,
    pub protocol_version: String,
    pub ignore_game_entry_criteria: bool,
    pub list_capacity: u32,
    pub no_join_method_check: bool,
    pub unknown_tags: Vec<String>,
}

impl GetGameListRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self {
            list_config_name: DEFAULT_LIST_CONFIG_NAME.to_owned(),
            list_capacity: u32::MAX,
            no_join_method_check: true,
            ..Self::default()
        };
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "DNAM" => req.list_config_name = val.as_str().unwrap_or(DEFAULT_LIST_CONFIG_NAME).to_owned(),
            "GLID" => if let Some(sub) = val.as_struct() {
                req.criteria = MatchmakingCriteriaData::parse(sub, &mut req.unknown_tags);
            },
            "GVER" => req.protocol_version = val_str(val),
            "IGNO" => req.ignore_game_entry_criteria = val_bool(val, 0),
            "LCAP" => req.list_capacity = val_i64(val, i64::from(u32::MAX)) as u32,
            "NOJM" => req.no_join_method_check = val_bool(val, 1),
        });
        req
    }
}

#[derive(Debug, Clone, Default)]
pub struct DestroyGameListRequest {
    pub glid: u32,
    pub unknown_tags: Vec<String>,
}

impl DestroyGameListRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self::default();
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "GLID" => req.glid = val_u32(val),
        });
        req
    }
}

#[derive(Debug, Clone, Default)]
pub struct GetUserSetGameListSubscriptionRequest {
    pub list_config_name: String,
    pub protocol_version: String,
    pub ignore_game_entry_criteria: bool,
    pub list_capacity: u32,
    pub no_join_method_check: bool,
    pub user_set_id: Option<(u16, u16, i64)>,
    pub unknown_tags: Vec<String>,
}

impl GetUserSetGameListSubscriptionRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self {
            list_config_name: DEFAULT_LIST_CONFIG_NAME.to_owned(),
            list_capacity: u32::MAX,
            no_join_method_check: true,
            ..Self::default()
        };
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "DNAM" => req.list_config_name = val.as_str().unwrap_or(DEFAULT_LIST_CONFIG_NAME).to_owned(),
            "GVER" => req.protocol_version = val_str(val),
            "IGNO" => req.ignore_game_entry_criteria = val_bool(val, 0),
            "LCAP" => req.list_capacity = val_i64(val, i64::from(u32::MAX)) as u32,
            "NOJM" => req.no_join_method_check = val_bool(val, 1),
            "USID" => req.user_set_id = val.as_object_id(),
        });
        req
    }
}

#[derive(Debug, Clone, Default)]
pub struct DynamicDedicatedServerCreatorRequest {
    pub machine_ids: Vec<String>,
    pub unknown_tags: Vec<String>,
}

impl DynamicDedicatedServerCreatorRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self::default();
        parse_fields!(fields, &mut req.unknown_tags, "", val => {
            "MID" => if let Some(s) = val.as_str().filter(|s| !s.is_empty()) {
                req.machine_ids.push(s.to_owned());
            },
            "MLST" | "MIDS" => req.machine_ids.extend(val.as_str_list()),
        });
        req
    }
}
