//! Blaze 3.15 `Stats` (`0x0007`) command IDs, notification IDs, error codes, and TDF codecs.

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub use crate::v3_common::stats::*;

/// Blaze 3.15 9-field `Blaze::Stats::LeaderboardStatValuesRow`
/// (`ENAM`, `ENID`, `RANK`, `RSTA`, `RWFG`, `RWOT`, `RWST`, `STAT`, `UATT`).
#[derive(Debug, Clone)]
pub struct LeaderboardStatValuesRow {
    pub entity_name: String,
    pub entity_id: i64,
    pub rank: i32,
    pub ranked_stat: String,
    pub ranked_raw_stat_flag: bool,
    pub other_raw_stats: Vec<String>,
    pub ranked_raw_stat: TdfValue,
    pub other_stats: Vec<String>,
    pub user_info_attribute: u64,
}

impl Default for LeaderboardStatValuesRow {
    fn default() -> Self {
        Self {
            entity_name: String::new(),
            entity_id: 0,
            rank: 0,
            ranked_stat: String::new(),
            ranked_raw_stat_flag: false,
            other_raw_stats: Vec::new(),
            ranked_raw_stat: TdfValue::unset_union(),
            other_stats: Vec::new(),
            user_info_attribute: 0,
        }
    }
}

impl LeaderboardStatValuesRow {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("ENAM", &self.entity_name, 64)
            .with_i64("ENID", self.entity_id)
            .with_i32("RANK", self.rank)
            .with_str_capped("RSTA", &self.ranked_stat, 256)
            .with_bool("RWFG", self.ranked_raw_stat_flag)
            .with_str_list("RWOT", self.other_raw_stats.iter().cloned())
            .with("RWST", self.ranked_raw_stat.clone())
            .with_str_list("STAT", self.other_stats.iter().cloned())
            .with_u64("UATT", self.user_info_attribute)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            entity_name: fields.get_str("ENAM").unwrap_or("").to_owned(),
            entity_id: fields.get_i64("ENID").unwrap_or(0),
            rank: fields.get_i32("RANK").unwrap_or(0),
            ranked_stat: fields.get_str("RSTA").unwrap_or("").to_owned(),
            ranked_raw_stat_flag: fields.get_bool("RWFG").unwrap_or(false),
            other_raw_stats: fields.get_str_list("RWOT"),
            ranked_raw_stat: fields
                .get("RWST")
                .cloned()
                .unwrap_or_else(TdfValue::unset_union),
            other_stats: fields.get_str_list("STAT"),
            user_info_attribute: fields.get_u64("UATT").unwrap_or(0),
        }
    }
}

/// Build `Blaze::Stats::LeaderboardStatValues` (`LDLS: list<LeaderboardStatValuesRow>`).
pub fn build_leaderboard_stat_values(rows: &[LeaderboardStatValuesRow]) -> TdfStruct {
    TdfStruct::new().with_list(
        "LDLS",
        WireType::Struct,
        rows.iter()
            .map(|r| TdfValue::Struct(r.encode_tdf()))
            .collect(),
    )
}
