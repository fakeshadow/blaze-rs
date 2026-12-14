//! Blaze 3.19 `Stats` (`0x0007`) command IDs, notification IDs, error codes, and TDF codecs.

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
pub const CMD_GET_ENTITY_RANK: u16 = 25;

/// All 23 standard Blaze 3.19 `Stats` (`0x0007`) RPC command IDs.
pub const ALL_STATS_COMMANDS: [u16; 23] = [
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
    CMD_GET_ENTITY_RANK,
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
        CMD_GET_ENTITY_RANK => "getEntityRank",
        _ => "unknownStatsCommand",
    }
}

pub use crate::v3_15::stats::{LeaderboardStatValuesRow, build_leaderboard_stat_values};
pub use crate::v3_common::stats::{
    ALL_STATS_ERRORS, ALL_STATS_NOTIFICATIONS, CenteredLeaderboardStatsRequest,
    ERR_STATS_BAD_PERIOD_COUNTER, ERR_STATS_BAD_PERIOD_OFFSET, ERR_STATS_BAD_PERIOD_TYPE,
    ERR_STATS_BAD_SCOPE_INFO, ERR_STATS_CONFIG_NOTAVAILABLE, ERR_STATS_DB_DATA_NOT_AVAILABLE,
    ERR_STATS_DB_QUERY_FAILED, ERR_STATS_DB_TRANSACTION_ERROR, ERR_STATS_INVALID_FOLDER_ID,
    ERR_STATS_INVALID_FOLDER_NAME, ERR_STATS_INVALID_LEADERBOARD_ID, ERR_STATS_INVALID_OBJECT_ID,
    ERR_STATS_INVALID_OPERATION, ERR_STATS_INVALID_UPDATE_TYPE, ERR_STATS_NO_DB_CONNECTION,
    ERR_STATS_OPERATION_IN_PROGRESS, ERR_STATS_RANK_OUT_OF_RANGE, ERR_STATS_STAT_NOT_FOUND,
    EntityStatAggregates, EntityStats, FilteredLeaderboardStatsRequest, GetStatGroupRequest,
    GetStatsByGroupRequest, KeyScopeItem, KeyScopedStatValues, KeyScopes, LeaderboardGroupRequest,
    LeaderboardGroupResponse, LeaderboardStatsRequest, LeaderboardTreeNode,
    NOTIF_GET_LEADERBOARD_TREE, NOTIF_GET_STATS_ASYNC, ScopeValues, StatDescSummary, StatValues,
    stats_error_name, stats_notification_name, stats_notification_tdf_name,
};

/// 7-field Blaze 3.19 `Blaze::Stats::StatGroupResponse` (`0x0007:4`:
/// `CNAM`, `DESC`, `ETYP`, `KSUM`, `META`, `NAME`, `STAT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatGroupResponse {
    pub category_name: String,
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
            .with_str_capped("CNAM", &self.category_name, 32)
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
}
