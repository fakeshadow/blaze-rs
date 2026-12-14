//! Blaze 14.2 `Stats` (`0x0007`) command IDs, notification IDs, and TDF codecs.
//!
//! Covers all 23 standard Blaze 14.2 `Stats` commands and both async notifications
//! (`50 = GetStatsAsyncNotification`, `51 = GetLeaderboardTreeNotification`).

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const COMP_STATS: u16 = 0x0007;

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

/// All 23 standard Blaze 14.2 `Stats` (`0x0007`) command IDs.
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

pub const NOTIF_GET_STATS_ASYNC: u16 = 50;
pub const NOTIF_GET_LEADERBOARD_TREE: u16 = 51;

/// All 2 Blaze 14.2 `Stats` (`0x0007`) async notification IDs.
pub const ALL_STATS_NOTIFICATIONS: [u16; 2] = [NOTIF_GET_STATS_ASYNC, NOTIF_GET_LEADERBOARD_TREE];

pub fn stats_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_GET_STATS_ASYNC => "GetStatsAsyncNotification",
        NOTIF_GET_LEADERBOARD_TREE => "GetLeaderboardTreeNotification",
        _ => "UnknownStatsNotification",
    }
}

/// `Blaze::Stats::EntityStatAggregates` (`AGGR`, `TYPE`).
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

/// `Blaze::Stats::EntityStats` (`EID`, `ETYP`, `POFF`, `STAT`).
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
