//! Blaze 3.15 `Stats` (`0x0007`) command IDs, notification IDs, error codes, and TDF codecs.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const CMD_GET_STAT_DESCS: u16 = 1;
pub const CMD_GET_STATS: u16 = 2;
pub const CMD_GET_STAT_GROUP_LIST: u16 = 3;
pub const CMD_GET_STAT_GROUP: u16 = 4;
pub const CMD_GET_STATS_BY_GROUP: u16 = 5;
pub const CMD_GET_DATE_RANGE: u16 = 6;
pub const CMD_GET_ENTITY_COUNT: u16 = 7;
pub const CMD_GET_LEADERBOARD_GROUP: u16 = 10;
pub const CMD_GET_LEADERBOARD_FOLDER_GROUP: u16 = 11;
pub const CMD_GET_LEADERBOARD: u16 = 12;
pub const CMD_GET_CENTERED_LEADERBOARD: u16 = 13;
pub const CMD_GET_FILTERED_LEADERBOARD: u16 = 14;
pub const CMD_GET_KEY_SCOPES_MAP: u16 = 15;
pub const CMD_GET_STATS_BY_GROUP_ASYNC: u16 = 16;
pub const CMD_GET_LEADERBOARD_TREE_ASYNC: u16 = 17;
pub const CMD_GET_LEADERBOARD_ENTITY_COUNT: u16 = 18;
pub const CMD_GET_STAT_CATEGORY_LIST: u16 = 19;
pub const CMD_GET_PERIOD_IDS: u16 = 20;
pub const CMD_GET_LEADERBOARD_RAW: u16 = 21;
pub const CMD_GET_CENTERED_LEADERBOARD_RAW: u16 = 22;
pub const CMD_GET_FILTERED_LEADERBOARD_RAW: u16 = 23;
pub const CMD_CHANGE_KEYSCOPE_VALUE: u16 = 24;

/// All 22 standard Blaze 3.15 `Stats` (`0x0007`) RPC command IDs.
pub const ALL_STATS_COMMANDS: [u16; 22] = [
    CMD_GET_STAT_DESCS,
    CMD_GET_STATS,
    CMD_GET_STAT_GROUP_LIST,
    CMD_GET_STAT_GROUP,
    CMD_GET_STATS_BY_GROUP,
    CMD_GET_DATE_RANGE,
    CMD_GET_ENTITY_COUNT,
    CMD_GET_LEADERBOARD_GROUP,
    CMD_GET_LEADERBOARD_FOLDER_GROUP,
    CMD_GET_LEADERBOARD,
    CMD_GET_CENTERED_LEADERBOARD,
    CMD_GET_FILTERED_LEADERBOARD,
    CMD_GET_KEY_SCOPES_MAP,
    CMD_GET_STATS_BY_GROUP_ASYNC,
    CMD_GET_LEADERBOARD_TREE_ASYNC,
    CMD_GET_LEADERBOARD_ENTITY_COUNT,
    CMD_GET_STAT_CATEGORY_LIST,
    CMD_GET_PERIOD_IDS,
    CMD_GET_LEADERBOARD_RAW,
    CMD_GET_CENTERED_LEADERBOARD_RAW,
    CMD_GET_FILTERED_LEADERBOARD_RAW,
    CMD_CHANGE_KEYSCOPE_VALUE,
];

pub fn stats_command_name(id: u16) -> &'static str {
    match id {
        CMD_GET_STAT_DESCS => "getStatDescs",
        CMD_GET_STATS => "getStats",
        CMD_GET_STAT_GROUP_LIST => "getStatGroupList",
        CMD_GET_STAT_GROUP => "getStatGroup",
        CMD_GET_STATS_BY_GROUP => "getStatsByGroup",
        CMD_GET_DATE_RANGE => "getDateRange",
        CMD_GET_ENTITY_COUNT => "getEntityCount",
        CMD_GET_LEADERBOARD_GROUP => "getLeaderboardGroup",
        CMD_GET_LEADERBOARD_FOLDER_GROUP => "getLeaderboardFolderGroup",
        CMD_GET_LEADERBOARD => "getLeaderboard",
        CMD_GET_CENTERED_LEADERBOARD => "getCenteredLeaderboard",
        CMD_GET_FILTERED_LEADERBOARD => "getFilteredLeaderboard",
        CMD_GET_KEY_SCOPES_MAP => "getKeyScopesMap",
        CMD_GET_STATS_BY_GROUP_ASYNC => "getStatsByGroupAsync",
        CMD_GET_LEADERBOARD_TREE_ASYNC => "getLeaderboardTreeAsync",
        CMD_GET_LEADERBOARD_ENTITY_COUNT => "getLeaderboardEntityCount",
        CMD_GET_STAT_CATEGORY_LIST => "getStatCategoryList",
        CMD_GET_PERIOD_IDS => "getPeriodIds",
        CMD_GET_LEADERBOARD_RAW => "getLeaderboardRaw",
        CMD_GET_CENTERED_LEADERBOARD_RAW => "getCenteredLeaderboardRaw",
        CMD_GET_FILTERED_LEADERBOARD_RAW => "getFilteredLeaderboardRaw",
        CMD_CHANGE_KEYSCOPE_VALUE => "changeKeyscopeValue",
        _ => "unknownStatsCommand",
    }
}

pub const NOTIF_GET_STATS_ASYNC: u16 = 50;
pub const NOTIF_GET_LEADERBOARD_TREE: u16 = 51;

/// All 2 Blaze 3.15 `Stats` (`0x0007`) async notification IDs.
pub const ALL_STATS_NOTIFICATIONS: [u16; 2] = [NOTIF_GET_STATS_ASYNC, NOTIF_GET_LEADERBOARD_TREE];

pub fn stats_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_GET_STATS_ASYNC => "GetStatsAsyncNotification",
        NOTIF_GET_LEADERBOARD_TREE => "GetLeaderboardTreeNotification",
        _ => "UnknownStatsNotification",
    }
}

pub fn stats_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_GET_STATS_ASYNC => "Blaze::Stats::KeyScopedStatValues",
        NOTIF_GET_LEADERBOARD_TREE => "Blaze::Stats::LeaderboardTreeNode",
        _ => "UnknownStatsNotificationTdf",
    }
}

pub const ERR_STATS_CONFIG_NOTAVAILABLE: u16 = 0x0001;
pub const ERR_STATS_INVALID_LEADERBOARD_ID: u16 = 0x0002;
pub const ERR_STATS_INVALID_FOLDER_ID: u16 = 0x0003;
pub const ERR_STATS_STAT_NOT_FOUND: u16 = 0x0005;
pub const ERR_STATS_BAD_PERIOD_TYPE: u16 = 0x0006;
pub const ERR_STATS_NO_DB_CONNECTION: u16 = 0x0007;
pub const ERR_STATS_DB_DATA_NOT_AVAILABLE: u16 = 0x0008;
pub const ERR_STATS_DB_TRANSACTION_ERROR: u16 = 0x000A;
pub const ERR_STATS_INVALID_UPDATE_TYPE: u16 = 0x000B;
pub const ERR_STATS_DB_QUERY_FAILED: u16 = 0x000D;
pub const ERR_STATS_RANK_OUT_OF_RANGE: u16 = 0x000E;
pub const ERR_STATS_BAD_PERIOD_OFFSET: u16 = 0x000F;
pub const ERR_STATS_BAD_SCOPE_INFO: u16 = 0x0010;
pub const ERR_STATS_INVALID_FOLDER_NAME: u16 = 0x0011;
pub const ERR_STATS_OPERATION_IN_PROGRESS: u16 = 0x0012;
pub const ERR_STATS_INVALID_OPERATION: u16 = 0x0014;
pub const ERR_STATS_INVALID_OBJECT_ID: u16 = 0x0015;
pub const ERR_STATS_BAD_PERIOD_COUNTER: u16 = 0x0016;

/// All 18 Blaze 3.15 `Stats` (`0x0007`) component error codes.
pub const ALL_STATS_ERRORS: [u16; 18] = [
    ERR_STATS_CONFIG_NOTAVAILABLE,
    ERR_STATS_INVALID_LEADERBOARD_ID,
    ERR_STATS_INVALID_FOLDER_ID,
    ERR_STATS_STAT_NOT_FOUND,
    ERR_STATS_BAD_PERIOD_TYPE,
    ERR_STATS_NO_DB_CONNECTION,
    ERR_STATS_DB_DATA_NOT_AVAILABLE,
    ERR_STATS_DB_TRANSACTION_ERROR,
    ERR_STATS_INVALID_UPDATE_TYPE,
    ERR_STATS_DB_QUERY_FAILED,
    ERR_STATS_RANK_OUT_OF_RANGE,
    ERR_STATS_BAD_PERIOD_OFFSET,
    ERR_STATS_BAD_SCOPE_INFO,
    ERR_STATS_INVALID_FOLDER_NAME,
    ERR_STATS_OPERATION_IN_PROGRESS,
    ERR_STATS_INVALID_OPERATION,
    ERR_STATS_INVALID_OBJECT_ID,
    ERR_STATS_BAD_PERIOD_COUNTER,
];

pub fn stats_error_name(err: u16) -> &'static str {
    match err {
        ERR_STATS_CONFIG_NOTAVAILABLE => "STATS_ERR_CONFIG_NOTAVAILABLE",
        ERR_STATS_INVALID_LEADERBOARD_ID => "STATS_ERR_INVALID_LEADERBOARD_ID",
        ERR_STATS_INVALID_FOLDER_ID => "STATS_ERR_INVALID_FOLDER_ID",
        ERR_STATS_STAT_NOT_FOUND => "STATS_ERR_STAT_NOT_FOUND",
        ERR_STATS_BAD_PERIOD_TYPE => "STATS_ERR_BAD_PERIOD_TYPE",
        ERR_STATS_NO_DB_CONNECTION => "STATS_ERR_NO_DB_CONNECTION",
        ERR_STATS_DB_DATA_NOT_AVAILABLE => "STATS_ERR_DB_DATA_NOT_AVAILABLE",
        ERR_STATS_DB_TRANSACTION_ERROR => "STATS_ERR_DB_TRANSACTION_ERROR",
        ERR_STATS_INVALID_UPDATE_TYPE => "STATS_ERR_INVALID_UPDATE_TYPE",
        ERR_STATS_DB_QUERY_FAILED => "STATS_ERR_DB_QUERY_FAILED",
        ERR_STATS_RANK_OUT_OF_RANGE => "STATS_ERR_RANK_OUT_OF_RANGE",
        ERR_STATS_BAD_PERIOD_OFFSET => "STATS_ERR_BAD_PERIOD_OFFSET",
        ERR_STATS_BAD_SCOPE_INFO => "STATS_ERR_BAD_SCOPE_INFO",
        ERR_STATS_INVALID_FOLDER_NAME => "STATS_ERR_INVALID_FOLDER_NAME",
        ERR_STATS_OPERATION_IN_PROGRESS => "STATS_ERR_OPERATION_IN_PROGRESS",
        ERR_STATS_INVALID_OPERATION => "STATS_ERR_INVALID_OPERATION",
        ERR_STATS_INVALID_OBJECT_ID => "STATS_ERR_INVALID_OBJECT_ID",
        ERR_STATS_BAD_PERIOD_COUNTER => "STATS_ERR_BAD_PERIOD_COUNTER",
        _ => "STATS_ERR_UNKNOWN",
    }
}

/// `Blaze::Stats::EntityStatAggregates` (`AGGR: list<String>`, `TYPE: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntityStatAggregates {
    pub aggr_values: Vec<String>,
    pub aggr_type: i32,
}

impl EntityStatAggregates {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_list("AGGR", self.aggr_values.iter().cloned())
            .with_i32("TYPE", self.aggr_type)
    }
}

/// `Blaze::Stats::EntityStats` (`EID: i64`, `ETYP: ObjectType`, `POFF: i32`, `STAT: list<String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntityStats {
    pub entity_id: i64,
    pub entity_type: (u16, u16),
    pub period_offset: i32,
    pub stat_values: Vec<String>,
}

impl EntityStats {
    pub fn encode_tdf(&self) -> TdfStruct {
        let (comp, etype) = self.entity_type;
        TdfStruct::new()
            .with_i64("EID", self.entity_id)
            .with_object_type("ETYP", comp, etype)
            .with_i32("POFF", self.period_offset)
            .with_str_list("STAT", self.stat_values.iter().cloned())
    }
}

/// `Blaze::Stats::StatValues` (`AGGR`, `STAT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatValues {
    pub aggregates: Vec<EntityStatAggregates>,
    pub entity_stats: Vec<EntityStats>,
}

impl StatValues {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_list(
                "AGGR",
                WireType::Struct,
                self.aggregates
                    .iter()
                    .map(|a| TdfValue::Struct(a.encode_tdf()))
                    .collect(),
            )
            .with_list(
                "STAT",
                WireType::Struct,
                self.entity_stats
                    .iter()
                    .map(|s| TdfValue::Struct(s.encode_tdf()))
                    .collect(),
            )
    }
}

/// `Blaze::Stats::KeyScopedStatValues` (`0x0007:50` `GetStatsAsyncNotification`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyScopedStatValues {
    pub group_name: String,
    pub key_scope_string: String,
    pub is_last: bool,
    pub stat_values: StatValues,
    pub view_id: u32,
}

impl KeyScopedStatValues {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("GRNM", &self.group_name, 32)
            .with_str_capped("KEY", &self.key_scope_string, 1024)
            .with_bool("LAST", self.is_last)
            .with_struct("STS", self.stat_values.encode_tdf())
            .with_u32("VID", self.view_id)
    }
}

/// `Blaze::Stats::LeaderboardTreeNode` (`0x0007:51` `GetLeaderboardTreeNotification`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardTreeNode {
    pub last_child_id: u32,
    pub first_child_id: u32,
    pub is_last: bool,
    pub name: String,
    pub node_id: u32,
    pub root_name: String,
    pub short_desc: String,
}

impl LeaderboardTreeNode {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("CHDE", self.last_child_id)
            .with_u32("CHDS", self.first_child_id)
            .with_bool("LAST", self.is_last)
            .with_str_capped("NAME", &self.name, 64)
            .with_u32("NDID", self.node_id)
            .with_str_capped("RTNM", &self.root_name, 64)
            .with_str_capped("SDES", &self.short_desc, 32)
    }
}

/// `Blaze::Stats::LeaderboardGroupRequest` (`LBID: i32`, `NAME[64]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardGroupRequest {
    pub board_id: i32,
    pub board_name: String,
}

impl LeaderboardGroupRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            board_id: fields.get_i32("LBID").unwrap_or(0),
            board_name: fields.get_str("NAME").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i32("LBID", self.board_id)
            .with_str_capped("NAME", &self.board_name, 64)
    }
}

/// `Blaze::Stats::ScopeValues` (`KSVL: map<i64, i64>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScopeValues {
    pub key_scope_values: BTreeMap<i64, i64>,
}

impl ScopeValues {
    pub fn encode_tdf(&self) -> TdfStruct {
        let map = TdfValue::Map {
            key_type: WireType::Integer,
            val_type: WireType::Integer,
            entries: self
                .key_scope_values
                .iter()
                .map(|(&k, &v)| (TdfValue::Int(k), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new().with("KSVL", map)
    }
}

/// `Blaze::Stats::StatDescSummary` (10 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatDescSummary {
    pub category: String,
    pub default_value: String,
    pub derived: bool,
    pub format: String,
    pub kind: String,
    pub long_desc: String,
    pub metadata: String,
    pub name: String,
    pub short_desc: String,
    pub stat_type: i32,
}

impl StatDescSummary {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CATG", &self.category, 32)
            .with_str_capped("DFLT", &self.default_value, 256)
            .with_bool("DRVD", self.derived)
            .with_str_capped("FRMT", &self.format, 32)
            .with_str_capped("KIND", &self.kind, 8)
            .with_str_capped("LDSC", &self.long_desc, 128)
            .with_str_capped("META", &self.metadata, 128)
            .with_str_capped("NAME", &self.name, 32)
            .with_str_capped("SDSC", &self.short_desc, 32)
            .with_i32("TYPE", self.stat_type)
    }
}

/// `Blaze::Stats::LeaderboardGroupResponse` (10 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardGroupResponse {
    pub ascending: bool,
    pub board_name: String,
    pub description: String,
    pub entity_type: (u16, u16),
    pub key_scope_map: BTreeMap<String, ScopeValues>,
    pub leaderboard_size: i32,
    pub stat_desc_summaries: Vec<StatDescSummary>,
    pub metadata: String,
    pub group_name: String,
    pub stat_name: String,
}

impl LeaderboardGroupResponse {
    pub fn encode_tdf(&self) -> TdfStruct {
        let (comp, etype) = self.entity_type;
        TdfStruct::new()
            .with_bool("ASCD", self.ascending)
            .with_str_capped("BNAM", &self.board_name, 64)
            .with_str_capped("DESC", &self.description, 128)
            .with_object_type("ETYP", comp, etype)
            .with_str_struct_map(
                "KSUM",
                self.key_scope_map
                    .iter()
                    .map(|(k, v)| (k.clone(), v.encode_tdf())),
            )
            .with_i32("LBSZ", self.leaderboard_size)
            .with_list(
                "LIST",
                WireType::Struct,
                self.stat_desc_summaries
                    .iter()
                    .map(|d| TdfValue::Struct(d.encode_tdf()))
                    .collect(),
            )
            .with_str_capped("META", &self.metadata, 128)
            .with_str_capped("NAME", &self.group_name, 32)
            .with_str_capped("SNAM", &self.stat_name, 32)
    }
}

/// `Blaze::Stats::FilteredLeaderboardStatsRequest` (8 fields; `FILT` default `true`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredLeaderboardStatsRequest {
    pub include_statless_entities: bool,
    pub id_list: Vec<i64>,
    pub key_scope_name_value_map: BTreeMap<String, i64>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
    pub time: i32,
    pub user_set_id: (u16, u16, i64),
}

impl Default for FilteredLeaderboardStatsRequest {
    fn default() -> Self {
        Self {
            include_statless_entities: true,
            id_list: Vec::new(),
            key_scope_name_value_map: BTreeMap::new(),
            board_id: 0,
            board_name: String::new(),
            period_offset: 0,
            time: 0,
            user_set_id: (0, 0, 0),
        }
    }
}

impl FilteredLeaderboardStatsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut ksum = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSUM") {
            for (k, v) in entries {
                if let (Some(ks), Some(vi)) = (k.as_str(), v.as_i64()) {
                    ksum.insert(ks.to_owned(), vi);
                }
            }
        }
        Self {
            include_statless_entities: fields.get_bool("FILT").unwrap_or(true),
            id_list: fields.get_i64_list("IDLS"),
            key_scope_name_value_map: ksum,
            board_id: fields.get_i32("LBID").unwrap_or(0),
            board_name: fields.get_str("NAME").unwrap_or("").to_owned(),
            period_offset: fields.get_i32("POFF").unwrap_or(0),
            time: fields.get_i32("TIME").unwrap_or(0),
            user_set_id: fields.get_object_id("USET").unwrap_or((0, 0, 0)),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (uc, ut, uid) = self.user_set_id;
        let ksum = TdfValue::Map {
            key_type: WireType::String,
            val_type: WireType::Integer,
            entries: self
                .key_scope_name_value_map
                .iter()
                .map(|(k, &v)| (TdfValue::String(k.clone()), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new()
            .with_bool("FILT", self.include_statless_entities)
            .with_i64_list("IDLS", self.id_list.iter().copied())
            .with("KSUM", ksum)
            .with_i32("LBID", self.board_id)
            .with_str_capped("NAME", &self.board_name, 64)
            .with_i32("POFF", self.period_offset)
            .with_i32("TIME", self.time)
            .with_object_id("USET", uc, ut, uid)
    }
}

/// `Blaze::Stats::GetStatGroupRequest` (`0x0007:4`: `NAME[32]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetStatGroupRequest {
    pub name: String,
}

impl GetStatGroupRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_capped("NAME", &self.name, 32)
    }
}

/// 6-field Blaze 3.9–3.15 `Blaze::Stats::StatGroupResponse` (`0x0007:4`:
/// `DESC`, `ETYP`, `KSUM`, `META`, `NAME`, `STAT`).
///
/// Note: Blaze 3.19 adds a 7th `CNAM` (`category_name`) tag (see
/// [`crate::v3_19::stats::StatGroupResponse`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatGroupResponse {
    pub description: String,
    pub entity_type: (u16, u16),
    pub key_scope_map: BTreeMap<String, i64>,
    pub metadata: String,
    pub name: String,
    pub stat_descs: Vec<StatDescSummary>,
}

impl StatGroupResponse {
    pub fn encode_tdf(&self) -> TdfStruct {
        let (comp, etype) = self.entity_type;
        let ksum = TdfValue::Map {
            key_type: WireType::String,
            val_type: WireType::Integer,
            entries: self
                .key_scope_map
                .iter()
                .map(|(k, &v)| (TdfValue::String(k.clone()), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new()
            .with_str_capped("DESC", &self.description, 128)
            .with_object_type("ETYP", comp, etype)
            .with("KSUM", ksum)
            .with_str_capped("META", &self.metadata, 128)
            .with_str_capped("NAME", &self.name, 32)
            .with_list(
                "STAT",
                WireType::Struct,
                self.stat_descs
                    .iter()
                    .map(|d| TdfValue::Struct(d.encode_tdf()))
                    .collect(),
            )
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let mut key_scope_map = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSUM") {
            for (k, v) in entries {
                if let (Some(ks), Some(vi)) = (k.as_str(), v.as_i64()) {
                    key_scope_map.insert(ks.to_owned(), vi);
                }
            }
        }
        let stat_descs = fields
            .get_list("STAT")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(|s| StatDescSummary {
                category: s.get_str("CATG").unwrap_or("").to_owned(),
                default_value: s.get_str("DFLT").unwrap_or("").to_owned(),
                derived: s.get_bool("DRVD").unwrap_or(false),
                format: s.get_str("FRMT").unwrap_or("").to_owned(),
                kind: s.get_str("KIND").unwrap_or("").to_owned(),
                long_desc: s.get_str("LDSC").unwrap_or("").to_owned(),
                metadata: s.get_str("META").unwrap_or("").to_owned(),
                name: s.get_str("NAME").unwrap_or("").to_owned(),
                short_desc: s.get_str("SDSC").unwrap_or("").to_owned(),
                stat_type: s.get_i32("TYPE").unwrap_or(0),
            })
            .collect();
        Self {
            description: fields.get_str("DESC").unwrap_or("").to_owned(),
            entity_type: fields.get_object_type("ETYP").unwrap_or((0, 0)),
            key_scope_map,
            metadata: fields.get_str("META").unwrap_or("").to_owned(),
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
            stat_descs,
        }
    }
}

/// `Blaze::Stats::KeyScopeItem` (`AGKY: i64`, `ENAG: bool`, `KSVL: map<i64, i64>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyScopeItem {
    pub aggregate_key_value: i64,
    pub enable_aggregation: bool,
    pub key_scope_values: BTreeMap<i64, i64>,
}

impl KeyScopeItem {
    pub fn encode_tdf(&self) -> TdfStruct {
        let ksvl = TdfValue::Map {
            key_type: WireType::Integer,
            val_type: WireType::Integer,
            entries: self
                .key_scope_values
                .iter()
                .map(|(&k, &v)| (TdfValue::Int(k), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new()
            .with_i64("AGKY", self.aggregate_key_value)
            .with_bool("ENAG", self.enable_aggregation)
            .with("KSVL", ksvl)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let mut ksvl = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSVL") {
            for (k, v) in entries {
                if let (Some(ki), Some(vi)) = (k.as_i64(), v.as_i64()) {
                    ksvl.insert(ki, vi);
                }
            }
        }
        Self {
            aggregate_key_value: fields.get_i64("AGKY").unwrap_or(0),
            enable_aggregation: fields.get_bool("ENAG").unwrap_or(false),
            key_scope_values: ksvl,
        }
    }
}

/// `Blaze::Stats::KeyScopes` (`0x0007:15` `getKeyScopesMap` response: `KSIT: map<String, KeyScopeItem>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyScopes {
    pub key_scopes: BTreeMap<String, KeyScopeItem>,
}

impl KeyScopes {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_struct_map(
            "KSIT",
            self.key_scopes
                .iter()
                .map(|(k, v)| (k.clone(), v.encode_tdf())),
        )
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        let mut key_scopes = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSIT") {
            for (k, v) in entries {
                if let (Some(ks), Some(sub)) = (k.as_str(), v.as_struct()) {
                    key_scopes.insert(ks.to_owned(), KeyScopeItem::parse(sub));
                }
            }
        }
        Self { key_scopes }
    }
}

/// 10-field `Blaze::Stats::GetStatsByGroupRequest` (`0x0007:5` / `0x0007:16` `getStatsByGroupAsync`):
/// `AGGR: u32`, `EID: list<i64>`, `KSUM: map<String, i64>`, `NAME[32]`, `PCTR: i32` (def `1`),
/// `POFF: i32`, `PRID: i32`, `PTYP: i32`, `TIME: i32`, `VID: u32`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetStatsByGroupRequest {
    pub aggr_flags: u32,
    pub entity_ids: Vec<i64>,
    pub key_scope_name_value_map: BTreeMap<String, i64>,
    pub group_name: String,
    pub period_ctr: i32,
    pub period_offset: i32,
    pub period_id: i32,
    pub period_type: i32,
    pub time: i32,
    pub view_id: u32,
}

impl Default for GetStatsByGroupRequest {
    fn default() -> Self {
        Self {
            aggr_flags: 0,
            entity_ids: Vec::new(),
            key_scope_name_value_map: BTreeMap::new(),
            group_name: String::new(),
            period_ctr: 1,
            period_offset: 0,
            period_id: 0,
            period_type: 0,
            time: 0,
            view_id: 0,
        }
    }
}

impl GetStatsByGroupRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut ksum = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSUM") {
            for (k, v) in entries {
                if let (Some(ks), Some(vi)) = (k.as_str(), v.as_i64()) {
                    ksum.insert(ks.to_owned(), vi);
                }
            }
        }
        Self {
            aggr_flags: fields.get_u32("AGGR").unwrap_or(0),
            entity_ids: fields.get_i64_list("EID"),
            key_scope_name_value_map: ksum,
            group_name: fields.get_str("NAME").unwrap_or("").to_owned(),
            period_ctr: fields.get_i32("PCTR").unwrap_or(1),
            period_offset: fields.get_i32("POFF").unwrap_or(0),
            period_id: fields.get_i32("PRID").unwrap_or(0),
            period_type: fields.get_i32("PTYP").unwrap_or(0),
            time: fields.get_i32("TIME").unwrap_or(0),
            view_id: fields.get_u32("VID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let ksum = TdfValue::Map {
            key_type: WireType::String,
            val_type: WireType::Integer,
            entries: self
                .key_scope_name_value_map
                .iter()
                .map(|(k, &v)| (TdfValue::String(k.clone()), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new()
            .with_u32("AGGR", self.aggr_flags)
            .with_i64_list("EID", self.entity_ids.iter().copied())
            .with("KSUM", ksum)
            .with_str_capped("NAME", &self.group_name, 32)
            .with_i32("PCTR", self.period_ctr)
            .with_i32("POFF", self.period_offset)
            .with_i32("PRID", self.period_id)
            .with_i32("PTYP", self.period_type)
            .with_i32("TIME", self.time)
            .with_u32("VID", self.view_id)
    }
}

/// `Blaze::Stats::LeaderboardStatsRequest` (`0x0007:12` `getLeaderboard` / `0x0007:21`
/// `getLeaderboardRaw`: `COUN`, `KSUM`, `LBID`, `NAME`, `POFF`, `STRT`, `TIME`, `USET`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardStatsRequest {
    pub count: i32,
    pub key_scope_name_value_map: BTreeMap<String, i64>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
    pub rank_start: i32,
    pub time: i32,
    pub user_set_id: (u16, u16, i64),
}

impl LeaderboardStatsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut ksum = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSUM") {
            for (k, v) in entries {
                if let (Some(ks), Some(vi)) = (k.as_str(), v.as_i64()) {
                    ksum.insert(ks.to_owned(), vi);
                }
            }
        }
        Self {
            count: fields.get_i32("COUN").unwrap_or(0),
            key_scope_name_value_map: ksum,
            board_id: fields.get_i32("LBID").unwrap_or(0),
            board_name: fields.get_str("NAME").unwrap_or("").to_owned(),
            period_offset: fields.get_i32("POFF").unwrap_or(0),
            rank_start: fields.get_i32("STRT").unwrap_or(0),
            time: fields.get_i32("TIME").unwrap_or(0),
            user_set_id: fields.get_object_id("USET").unwrap_or((0, 0, 0)),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (uc, ut, uid) = self.user_set_id;
        let ksum = TdfValue::Map {
            key_type: WireType::String,
            val_type: WireType::Integer,
            entries: self
                .key_scope_name_value_map
                .iter()
                .map(|(k, &v)| (TdfValue::String(k.clone()), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new()
            .with_i32("COUN", self.count)
            .with("KSUM", ksum)
            .with_i32("LBID", self.board_id)
            .with_str_capped("NAME", &self.board_name, 64)
            .with_i32("POFF", self.period_offset)
            .with_i32("STRT", self.rank_start)
            .with_i32("TIME", self.time)
            .with_object_id("USET", uc, ut, uid)
    }
}

/// `Blaze::Stats::CenteredLeaderboardStatsRequest` (`0x0007:13` `getCenteredLeaderboard` /
/// `0x0007:22` `getCenteredLeaderboardRaw`: `CENT`, `COUN`, `KSUM`, `LBID`, `NAME`, `POFF`,
/// `SHOW`, `TIME`, `USET`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CenteredLeaderboardStatsRequest {
    pub center: i64,
    pub count: i32,
    pub key_scope_name_value_map: BTreeMap<String, i64>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
    pub show_at_bottom_if_not_found: bool,
    pub time: i32,
    pub user_set_id: (u16, u16, i64),
}

impl CenteredLeaderboardStatsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut ksum = BTreeMap::new();
        if let Some(entries) = fields.get_map("KSUM") {
            for (k, v) in entries {
                if let (Some(ks), Some(vi)) = (k.as_str(), v.as_i64()) {
                    ksum.insert(ks.to_owned(), vi);
                }
            }
        }
        Self {
            center: fields.get_i64("CENT").unwrap_or(0),
            count: fields.get_i32("COUN").unwrap_or(0),
            key_scope_name_value_map: ksum,
            board_id: fields.get_i32("LBID").unwrap_or(0),
            board_name: fields.get_str("NAME").unwrap_or("").to_owned(),
            period_offset: fields.get_i32("POFF").unwrap_or(0),
            show_at_bottom_if_not_found: fields.get_bool("SHOW").unwrap_or(false),
            time: fields.get_i32("TIME").unwrap_or(0),
            user_set_id: fields.get_object_id("USET").unwrap_or((0, 0, 0)),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (uc, ut, uid) = self.user_set_id;
        let ksum = TdfValue::Map {
            key_type: WireType::String,
            val_type: WireType::Integer,
            entries: self
                .key_scope_name_value_map
                .iter()
                .map(|(k, &v)| (TdfValue::String(k.clone()), TdfValue::Int(v)))
                .collect(),
        };
        TdfStruct::new()
            .with_i64("CENT", self.center)
            .with_i32("COUN", self.count)
            .with("KSUM", ksum)
            .with_i32("LBID", self.board_id)
            .with_str_capped("NAME", &self.board_name, 64)
            .with_i32("POFF", self.period_offset)
            .with_bool("SHOW", self.show_at_bottom_if_not_found)
            .with_i32("TIME", self.time)
            .with_object_id("USET", uc, ut, uid)
    }
}
