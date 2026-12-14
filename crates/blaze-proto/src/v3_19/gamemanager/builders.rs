//! Wire builders and formatters for Blaze 3.19 `GameManager` (`0x0004`).

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};
use crate::v3_19::dirty_net_hash;
use crate::v3_common::gamemanager::builders::define_gm_gid_builders;

use super::catalog::*;
use super::requests::CreateGameRequest;

pub use crate::v3_common::gamemanager::{
    GameBrowserPlayerData, GenericRuleStatus, GenericRuleSummary, IpPairAddress, NetworkIpAddress,
    SkillRuleStatus, UedRuleStatus, build_entry_criteria_error, build_game_browser_match_data,
    build_get_banned_list_response, build_get_game_list_response,
    build_get_matchmaking_config_response, build_host_info, build_matchmaking_criteria_error,
    build_notify_game_reset, build_notify_game_setup, decode_ip_network_address,
    decode_ip_pair_network_address, encode_dataless_setup_reason, encode_hostname_network_address,
    encode_indirect_join_setup_reason, encode_ip_network_address, encode_ip_pair_network_address,
    encode_ip_pair_network_address_distinct, encode_reset_dedicated_setup_reason,
    encode_xbox_client_network_address, encode_xbox_server_network_address, format_generic_rules,
    format_mesh_targets,
};

// ============================================================================
// Complete 16-Member Blaze 3.19 `MatchmakingAsyncStatusData` (adds `CVAR`)
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct MatchmakingAsyncStatusData {
    pub create_game_status: Option<(EvaluatedStatus, u32, u32)>,
    /// Generic `CUST` custom async status struct (title-specific fields remain outside `blaze-rs`).
    pub custom_status: Option<TdfStruct>,
    /// `CVAR` — map of custom variable async status entries (`map<String, VariableTdf>`).
    pub custom_var_status: BTreeMap<String, (u32, TdfStruct)>,
    pub dnf_status: Option<(i64, i64)>,
    pub find_game_num_games: Option<u32>,
    pub geo_max_distance: Option<u32>,
    pub generic_rule_status: BTreeMap<String, GenericRuleStatus>,
    pub game_size_status: Option<(u32, u32)>,
    pub host_balance_status: Option<i64>,
    pub host_viability_status: Option<i64>,
    pub ping_site_values: Option<Vec<String>>,
    pub rank_rule_value: Option<u8>,
    pub skill_rule_status: BTreeMap<String, SkillRuleStatus>,
    pub team_size_status: Option<(u16, u16)>,
    pub ued_rule_status: BTreeMap<String, UedRuleStatus>,
    pub virtual_game_value: Option<u8>,
}

impl MatchmakingAsyncStatusData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new();
        if let Some((evst, mmsn, nomp)) = self.create_game_status {
            s = s.with_struct(
                "CGS",
                TdfStruct::new()
                    .with_u32("EVST", evst.0)
                    .with_u32("MMSN", mmsn)
                    .with_u32("NOMP", nomp),
            );
        }
        if let Some(cust) = &self.custom_status {
            s = s.with_struct("CUST", cust.clone());
        }
        if !self.custom_var_status.is_empty() {
            let entries = self
                .custom_var_status
                .iter()
                .map(|(k, (tdf_id, body))| {
                    (
                        TdfValue::String(k.clone()),
                        TdfValue::VariableTdf {
                            present: true,
                            tdf_id: *tdf_id,
                            value: Some(body.clone()),
                        },
                    )
                })
                .collect();
            s = s.with(
                "CVAR",
                TdfValue::Map {
                    key_type: WireType::String,
                    val_type: WireType::VariableTdf,
                    entries,
                },
            );
        }
        if let Some((mdnf, xdnf)) = self.dnf_status {
            s = s.with_struct(
                "DNFS",
                TdfStruct::new()
                    .with_i64("MDNF", mdnf)
                    .with_i64("XDNF", xdnf),
            );
        }
        if let Some(gnum) = self.find_game_num_games {
            s = s.with_struct("FGS", TdfStruct::new().with_u32("GNUM", gnum));
        }
        if let Some(dist) = self.geo_max_distance {
            s = s.with_struct("GEOS", TdfStruct::new().with_u32("DIST", dist));
        }
        if !self.generic_rule_status.is_empty() {
            s = s.with_str_struct_map(
                "GRDA",
                self.generic_rule_status.iter().map(|(k, v)| {
                    (
                        k.clone(),
                        TdfStruct::new()
                            .with_str("NAME", &v.name)
                            .with_str_list("VALU", v.matched_values.iter().cloned()),
                    )
                }),
            );
        }
        if let Some((pmin, pmax)) = self.game_size_status {
            s = s.with_struct(
                "GSRD",
                TdfStruct::new()
                    .with_u32("PMAX", pmax)
                    .with_u32("PMIN", pmin),
            );
        }
        if let Some(bval) = self.host_balance_status {
            s = s.with_struct("HBRD", TdfStruct::new().with_i64("BVAL", bval));
        }
        if let Some(vval) = self.host_viability_status {
            s = s.with_struct("HVRD", TdfStruct::new().with_i64("VVAL", vval));
        }
        if let Some(sites) = &self.ping_site_values {
            s = s.with_struct(
                "PSRS",
                TdfStruct::new().with_str_list("VALU", sites.iter().cloned()),
            );
        }
        if let Some(rval) = self.rank_rule_value {
            s = s.with_struct("RRDA", TdfStruct::new().with_u8("RVAL", rval));
        }
        if !self.skill_rule_status.is_empty() {
            s = s.with_str_struct_map(
                "SKRS",
                self.skill_rule_status.iter().map(|(k, v)| {
                    (
                        k.clone(),
                        TdfStruct::new()
                            .with_str("NAME", &v.name)
                            .with_i64("SKMN", v.min_skill_accepted)
                            .with_i64("SKMX", v.max_skill_accepted),
                    )
                }),
            );
        }
        if let Some((tmin, tmax)) = self.team_size_status {
            s = s.with_struct(
                "TSRS",
                TdfStruct::new()
                    .with_u16("TMAX", tmax)
                    .with_u16("TMIN", tmin),
            );
        }
        if !self.ued_rule_status.is_empty() {
            s = s.with_str_struct_map(
                "UEDS",
                self.ued_rule_status.iter().map(|(k, v)| {
                    (
                        k.clone(),
                        TdfStruct::new()
                            .with_i64("AMAX", v.max_accepted)
                            .with_i64("AMIN", v.min_accepted)
                            .with_i64("MUED", v.my_ued_value)
                            .with_str("NAME", &v.name),
                    )
                }),
            );
        }
        if let Some(vval) = self.virtual_game_value {
            s = s.with_struct("VGRS", TdfStruct::new().with_u8("VVAL", vval));
        }
        s
    }
}

define_gm_gid_builders!(u64, with_u64, u64, with_u64, u64, with_u64);

// ============================================================================
// Replicated Game (35-field) and GameBrowser (24-field)
// ============================================================================

/// Complete 35-field Blaze 3.19 `GameManager::ReplicatedGameData`
/// (adds `GURL` over Blaze 3.15's 34 fields and widens `GID`/`HSES` to `u64`).
#[derive(Debug, Clone)]
pub struct ReplicatedGameData {
    pub admin_ids: Vec<i64>,
    pub attributes: BTreeMap<String, String>,
    pub public_capacity: u16,
    pub private_capacity: u16,
    pub entry_criteria: BTreeMap<String, String>,
    pub gid: u64,
    pub name: String,
    pub settings: u32,
    pub game_reporting_id: u64,
    pub state: i64,
    pub game_type: String,
    /// `GURL` — optional game status/web URL (added in Blaze 3.19).
    pub game_url: String,
    pub host_network_addresses: Vec<TdfValue>,
    pub host_session_id: u64,
    pub ignore_entry_criteria: bool,
    pub mesh_attributes: BTreeMap<String, String>,
    pub not_resetable: bool,
    pub topology: i64,
    pub persisted_game_id: String,
    pub persisted_game_secret: Vec<u8>,
    pub platform_host_id: i64,
    pub platform_host_slot: u8,
    pub presence_mode: i64,
    pub ping_site_alias: String,
    pub queue_capacity: u16,
    pub seed: u32,
    pub team_capacity: u16,
    pub topology_host_id: i64,
    pub topology_host_slot: u8,
    pub team_ids: Vec<u16>,
    pub uuid: String,
    pub voip_topology: i64,
    pub protocol_version: String,
    pub xnnc: Vec<u8>,
    pub xses: Vec<u8>,
}

impl Default for ReplicatedGameData {
    fn default() -> Self {
        Self {
            admin_ids: Vec::new(),
            attributes: BTreeMap::new(),
            public_capacity: 0,
            private_capacity: 0,
            entry_criteria: BTreeMap::new(),
            gid: 0,
            name: String::new(),
            settings: 0,
            game_reporting_id: 0,
            state: GAME_STATE_INITIALIZING,
            game_type: String::new(),
            game_url: String::new(),
            host_network_addresses: Vec::new(),
            host_session_id: 0,
            ignore_entry_criteria: false,
            mesh_attributes: BTreeMap::new(),
            not_resetable: false,
            topology: TOPOLOGY_PEER_TO_PEER_FULL_MESH,
            persisted_game_id: String::new(),
            persisted_game_secret: Vec::new(),
            platform_host_id: 0,
            platform_host_slot: 0,
            presence_mode: PRESENCE_MODE_STANDARD,
            ping_site_alias: String::new(),
            queue_capacity: 0,
            seed: 0,
            team_capacity: 0,
            topology_host_id: 0,
            topology_host_slot: 0,
            team_ids: Vec::new(),
            uuid: String::new(),
            voip_topology: VOIP_DISABLED,
            protocol_version: String::new(),
            xnnc: Vec::new(),
            xses: Vec::new(),
        }
    }
}

impl ReplicatedGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let nqos = TdfStruct::new()
            .with_i64("DBPS", 0)
            .with_i64("NATT", NAT_TYPE_UNKNOWN)
            .with_i64("UBPS", 0);
        let total_cap = self.public_capacity.saturating_add(self.private_capacity);
        let team_cap = if self.team_capacity > 0 {
            self.team_capacity
        } else {
            total_cap
        };
        let gpvh = if self.protocol_version.is_empty()
            || self
                .protocol_version
                .eq_ignore_ascii_case(MATCH_ANY_PROTOCOL)
        {
            0
        } else {
            dirty_net_hash(&self.protocol_version)
        };
        let admn = if self.admin_ids.is_empty() {
            vec![self.topology_host_id]
        } else {
            self.admin_ids.clone()
        };
        let tids = if self.team_ids.is_empty() {
            vec![0xFFFFu16]
        } else {
            self.team_ids.clone()
        };

        TdfStruct::new()
            .with_i64_list("ADMN", admn)
            .with_str_btree("ATTR", &self.attributes)
            .with_i64_list(
                "CAP",
                [
                    i64::from(self.public_capacity),
                    i64::from(self.private_capacity),
                ],
            )
            .with_str_btree("CRIT", &self.entry_criteria)
            .with_u64("GID", self.gid)
            .with_str("GNAM", &self.name)
            .with_u32("GPVH", gpvh)
            .with_u32("GSET", self.settings)
            .with_u64("GSID", self.game_reporting_id)
            .with_i64("GSTA", self.state)
            .with_str("GTYP", &self.game_type)
            .with_str("GURL", &self.game_url)
            .with_list(
                "HNET",
                WireType::Struct,
                self.host_network_addresses.clone(),
            )
            .with_u64("HSES", self.host_session_id)
            .with_bool("IGNO", self.ignore_entry_criteria)
            .with_str_btree("MATR", &self.mesh_attributes)
            .with_u16("MCAP", total_cap)
            .with_struct("NQOS", nqos)
            .with_bool("NRES", self.not_resetable)
            .with_i64("NTOP", self.topology)
            .with_str("PGID", &self.persisted_game_id)
            .with_blob("PGSR", self.persisted_game_secret.clone())
            .with_struct(
                "PHST",
                build_host_info(self.platform_host_id, self.platform_host_slot),
            )
            .with_i64("PRES", self.presence_mode)
            .with_str("PSAS", &self.ping_site_alias)
            .with_u16("QCAP", self.queue_capacity)
            .with_u32("SEED", self.seed)
            .with_u16("TCAP", team_cap)
            .with_struct(
                "THST",
                build_host_info(self.topology_host_id, self.topology_host_slot),
            )
            .with_i64_list("TIDS", tids.into_iter().map(i64::from))
            .with_str("UUID", &self.uuid)
            .with_i64("VOIP", self.voip_topology)
            .with_str("VSTR", &self.protocol_version)
            .with_blob("XNNC", self.xnnc.clone())
            .with_blob("XSES", self.xses.clone())
    }
}

/// Complete 24-field Blaze 3.19 `GameBrowserGameData` (adds `GURL` over Blaze 3.15).
#[derive(Debug, Clone)]
pub struct GameBrowserGameData {
    pub admin_ids: Vec<i64>,
    pub attributes: BTreeMap<String, String>,
    pub public_capacity: u16,
    pub private_capacity: u16,
    pub entry_criteria: BTreeMap<String, String>,
    pub gid: u64,
    pub name: String,
    pub settings: u32,
    pub state: i64,
    pub game_url: String,
    pub host_network_addresses: Vec<TdfValue>,
    pub host_blaze_id: i64,
    pub topology: i64,
    pub public_count: u16,
    pub private_count: u16,
    pub presence_mode: i64,
    pub ping_site_alias: String,
    pub persisted_game_id: String,
    pub queue_capacity: u16,
    pub queue_count: u16,
    pub roster: Vec<GameBrowserPlayerData>,
    pub team_capacity: u16,
    pub team_info: Vec<(u16, u16)>,
    pub voip_topology: i64,
    pub protocol_version: String,
}

impl GameBrowserGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let admn = if self.admin_ids.is_empty() {
            vec![self.host_blaze_id]
        } else {
            self.admin_ids.clone()
        };
        let rost = self
            .roster
            .iter()
            .map(|p| TdfValue::Struct(p.encode_tdf()))
            .collect();
        let tinf = if self.team_info.is_empty() {
            vec![TdfValue::Struct(
                TdfStruct::new()
                    .with_u16("TID", 0xFFFF)
                    .with_u16("TSZE", self.roster.len() as u16),
            )]
        } else {
            self.team_info
                .iter()
                .map(|&(tid, tsze)| {
                    TdfValue::Struct(TdfStruct::new().with_u16("TID", tid).with_u16("TSZE", tsze))
                })
                .collect()
        };
        let team_cap = if self.team_capacity > 0 {
            self.team_capacity
        } else {
            self.public_capacity.saturating_add(self.private_capacity)
        };

        TdfStruct::new()
            .with_i64_list("ADMN", admn)
            .with_str_btree("ATTR", &self.attributes)
            .with_i64_list(
                "CAP",
                [
                    i64::from(self.public_capacity),
                    i64::from(self.private_capacity),
                ],
            )
            .with_str_btree("CRIT", &self.entry_criteria)
            .with_u64("GID", self.gid)
            .with_str("GNAM", &self.name)
            .with_u32("GSET", self.settings)
            .with_i64("GSTA", self.state)
            .with_str("GURL", &self.game_url)
            .with_list(
                "HNET",
                WireType::Struct,
                self.host_network_addresses.clone(),
            )
            .with_i64("HOST", self.host_blaze_id)
            .with_i64("NTOP", self.topology)
            .with_i64_list(
                "PCNT",
                [i64::from(self.public_count), i64::from(self.private_count)],
            )
            .with_i64("PRES", self.presence_mode)
            .with_str("PSAS", &self.ping_site_alias)
            .with_str("PSID", &self.persisted_game_id)
            .with_u16("QCAP", self.queue_capacity)
            .with_u16("QCNT", self.queue_count)
            .with_list("ROST", WireType::Struct, rost)
            .with_u64("SID", self.gid)
            .with_u16("TCAP", team_cap)
            .with_list("TINF", WireType::Struct, tinf)
            .with_i64("VOIP", self.voip_topology)
            .with_str("VSTR", &self.protocol_version)
    }
}

/// `Blaze::GameManager::ListGameData` (`GAME: ReplicatedGameData`, `PROS: list<ReplicatedGamePlayer>`),
/// used by `GetFullGameDataResponse (4:103)`.
#[derive(Debug, Clone, Default)]
pub struct ListGameData {
    pub game: ReplicatedGameData,
    pub roster: Vec<ReplicatedGamePlayer>,
}

impl ListGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("GAME", self.game.encode_tdf())
            .with_list(
                "PROS",
                WireType::Struct,
                self.roster
                    .iter()
                    .map(|p| TdfValue::Struct(p.encode_tdf()))
                    .collect(),
            )
    }
}

/// Build `Blaze::GameManager::GetFullGameDataResponse` (`4:103`: `LGAM: list<ListGameData>`).
pub fn build_get_full_game_data_response(games: &[ListGameData]) -> TdfStruct {
    TdfStruct::new().with_list(
        "LGAM",
        WireType::Struct,
        games
            .iter()
            .map(|g| TdfValue::Struct(g.encode_tdf()))
            .collect(),
    )
}

/// `4:121` Blaze 3.19 `NotifyQueueChanged` (`GID: u64`, `PIDL: list<i64>`).
pub fn build_notify_queue_changed(gid: u64, player_ids: &[i64]) -> TdfStruct {
    TdfStruct::new()
        .with_u64("GID", gid)
        .with_i64_list("PIDL", player_ids.iter().copied())
}

/// `4:122` Blaze 3.19 `NotifyGameRecreateRequested` (`GID: u64`).
pub fn build_notify_game_recreate_requested(gid: u64) -> TdfStruct {
    TdfStruct::new().with_u64("GID", gid)
}
