//! Typed request parsers for Blaze 3.19 `GameManager` (`0x0004`) RPCs.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue};
use crate::v3_common::gamemanager::requests::{
    define_gm_gid_requests, is_unset_union, opt_pos_u64, parse_fields, parse_threshold_only,
    val_blob, val_bool, val_i32, val_i64, val_str, val_u16_or, val_u32, val_u64,
};

use super::catalog::*;

pub use crate::v3_common::gamemanager::{
    DestroyGameListRequest, DynamicDedicatedServerCreatorRequest, GameSizeRulePrefs,
    GenericRulePrefs, GetUserSetGameListSubscriptionRequest, PlayerConnectionStatus,
    RankedGameRulePrefs, RosterSizeRulePrefs, SkillRulePrefs, TeamSizeRulePrefs, UedRuleCriteria,
    VirtualGameRulePrefs,
};

define_gm_gid_requests!(u64, val_u64, opt_pos_u64, with_u64);

/// Alias matching `Blaze::GameManager::GetFullGameDataRequest` (`4:103`).
pub type GetFullGameDataRequest = GetGameDataRequest;

// ============================================================================
// Blaze 3.19 `MatchmakingCriteriaData` (19 fields, strictly title-neutral)
// ============================================================================

/// `Blaze::GameManager::AvoidPlayersRuleCriteria` (`ALST: list<i64>`, `ASTS: list<ObjectId>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AvoidPlayersRuleCriteria {
    pub avoid_list: Vec<i64>,
    pub avoid_sets: Vec<(u16, u16, i64)>,
}

/// `Blaze::GameManager::PreferredPlayersRuleCriteria`
/// (`PLST: list<i64>`, `PSET: ObjectId`, `REQP: bool`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreferredPlayersRuleCriteria {
    pub preferred_list: Vec<i64>,
    pub preferred_set: Option<(u16, u16, i64)>,
    pub require_preferred: bool,
}

/// 19-field Blaze 3.19 `Blaze::GameManager::MatchmakingCriteriaData`.
///
/// Title-specific `CUST` rules and `CVAR` variable criteria are preserved generically as
/// [`TdfStruct`] / `(tdf_id, TdfStruct)` so title schemas stay outside `blaze-proto`.
#[derive(Debug, Clone, Default)]
pub struct MatchmakingCriteriaData {
    pub avoid_games: Vec<u64>,
    pub avoid_players: Option<AvoidPlayersRuleCriteria>,
    /// Generic `CUST` custom criteria struct (`None` when absent).
    pub custom_criteria: Option<TdfStruct>,
    /// Generic `CVAR` map of custom variable criteria (`map<String, VariableTdf>`).
    pub custom_var_criteria: BTreeMap<String, (u32, TdfStruct)>,
    pub dnf_max_percent: Option<i64>,
    pub geo_threshold: Option<String>,
    pub game_name_substring: Option<String>,
    pub host_balancing_threshold: Option<String>,
    pub preferred_players: Option<PreferredPlayersRuleCriteria>,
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
}

impl MatchmakingCriteriaData {
    pub fn parse(fields: &TdfStruct, unknown: &mut Vec<String>) -> Self {
        let mut crit = Self::default();
        parse_fields!(fields, unknown, "CRIT", val => {
            "AGAM" => if let Some(sub) = val.as_struct() {
                parse_fields!(sub, unknown, "CRIT.AGAM", v => {
                    "GIDL" => crit.avoid_games = v.as_i64_list().into_iter().map(|id| id as u64).collect(),
                });
            },
            "APLR" => if let Some(sub) = val.as_struct() {
                let mut ap = AvoidPlayersRuleCriteria::default();
                parse_fields!(sub, unknown, "CRIT.APLR", v => {
                    "ALST" => ap.avoid_list = v.as_i64_list(),
                    "ASTS" => if let Some(list) = v.as_list() {
                        ap.avoid_sets = list.iter().filter_map(TdfValue::as_object_id).collect();
                    },
                });
                crit.avoid_players = Some(ap);
            },
            "CUST" => if let Some(sub) = val.as_struct() {
                crit.custom_criteria = Some(sub.clone());
            },
            "CVAR" => for (k, v) in val.as_map().into_iter().flatten() {
                if let (Some(ks), Some((tdf_id, sub))) = (k.as_str(), v.as_var_tdf()) {
                    crit.custom_var_criteria.insert(ks.to_owned(), (tdf_id, sub.clone()));
                }
            },
            "DNF" => if let Some(sub) = val.as_struct() {
                let mut dnf = 101;
                parse_fields!(sub, unknown, "CRIT.DNF", v => {
                    "DNF" => dnf = val_i64(v, 101),
                });
                crit.dnf_max_percent = Some(dnf);
            },
            "GEO" => crit.geo_threshold = parse_threshold_only(val, "CRIT.GEO", unknown),
            "NAT" => crit.host_balancing_threshold = parse_threshold_only(val, "CRIT.NAT", unknown),
            "PPLR" => if let Some(sub) = val.as_struct() {
                let mut pp = PreferredPlayersRuleCriteria::default();
                parse_fields!(sub, unknown, "CRIT.PPLR", v => {
                    "PLST" => pp.preferred_list = v.as_i64_list(),
                    "PSET" => pp.preferred_set = v.as_object_id(),
                    "REQP" => pp.require_preferred = val_bool(v, 0),
                });
                crit.preferred_players = Some(pp);
            },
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
// Blaze 3.19-Specific Request Structs
// ============================================================================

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
    /// `PRES` — presence mode enum (added in Blaze 3.19).
    pub presence_mode: i64,
    pub queue_capacity: u16,
    pub session_id_list: Vec<i64>,
    pub voip_topology: i64,
    pub unknown_tags: Vec<String>,
}

impl StartMatchmakingRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut req = Self {
            presence_mode: PRESENCE_MODE_STANDARD,
            ..Self::default()
        };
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
            "PRES" => req.presence_mode = val_i64(val, PRESENCE_MODE_STANDARD),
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
    pub gid: u64,
    pub protocol_version: String,
    pub join_method: i64,
    pub player_id_list: Vec<i64>,
    pub player_network_addr: Option<TdfValue>,
    pub session_length: i32,
    pub requested_slot_id: u8,
    pub slot_type: i64,
    pub start_time: i32,
    pub team_index: u16,
    pub target_user_id: i64,
    pub target_exid: i64,
    pub target_name: String,
    pub target_exbb: Vec<u8>,
    pub xses: Vec<u8>,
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
            "GID" => req.gid = val_u64(val),
            "GVER" => req.protocol_version = val_str(val),
            "JMET" => req.join_method = val_i64(val, JOIN_BY_BROWSING),
            "PLST" => req.player_id_list = val.as_i64_list(),
            "PNET" => if !is_unset_union(val) { req.player_network_addr = Some(val.clone()); },
            "SLEN" => req.session_length = val_i32(val, 0),
            "SLID" => req.requested_slot_id = val_i64(val, 0xFF) as u8,
            "SLOT" => req.slot_type = val_i64(val, SLOT_PUBLIC),
            "STRT" => req.start_time = val_i32(val, 0),
            "TIDX" => req.team_index = val_i64(val, 0xFFFF) as u16,
            "USER" => if let Some(sub) = val.as_struct() {
                parse_fields!(sub, &mut req.unknown_tags, "USER", uv => {
                    "ID" => req.target_user_id = val_i64(uv, 0),
                    "EXID" | "AID" => if let Some(v) = uv.as_i64().filter(|&x| x != 0) { req.target_exid = v; },
                    "NAME" => if let Some(s) = uv.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                        req.target_name = s.to_owned();
                    },
                    "EXBB" => if let Some(b) = uv.as_blob() { req.target_exbb = b.to_vec(); },
                    "ALOC" | "ORIG" => {},
                });
            },
            "XSES" => req.xses = val_blob(val),
        });
        req
    }
}

#[derive(Debug, Clone, Default)]
pub struct RemovePlayerRequest {
    pub group_id: Option<(u16, u16, i64)>,
    pub context: u16,
    pub gid: u64,
    pub pid: i64,
    pub reason: i64,
    /// `SCTX` — title-specific removal context string (added in Blaze 3.19).
    pub title_context_string: String,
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
            "GID" => req.gid = val_u64(val),
            "PID" => req.pid = val_i64(val, 0),
            "REAS" => req.reason = val_i64(val, default_reason),
            "SCTX" => req.title_context_string = val_str(val),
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
