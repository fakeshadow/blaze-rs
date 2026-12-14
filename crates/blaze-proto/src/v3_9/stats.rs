//! Blaze 3.9 `Stats` (`0x0007`) command IDs, notification IDs, error codes, and TDF codecs.
//!
//! Defines the Blaze 3.9.x 6-field [`LeaderboardStatValuesRow`] (`ENAM`, `ENID`, `RANK`, `RSTA`,
//! `STAT`, `UATT` — omitting Blaze 3.15's `RWFG`/`RWOT`/`RWST` raw-stat tags) while re-exporting
//! all shared Blaze 3.x `Stats` definitions.

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub use crate::v3_common::stats::*;

/// Blaze 3.9.x 6-field `Blaze::Stats::LeaderboardStatValuesRow`
/// (`ENAM`, `ENID`, `RANK`, `RSTA`, `STAT`, `UATT`).
///
/// Omits the `RWFG`, `RWOT`, and `RWST` raw-stat fields introduced in Blaze 3.15
/// (see [`crate::v3_15::stats::LeaderboardStatValuesRow`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardStatValuesRow {
    pub entity_name: String,
    pub entity_id: i64,
    pub rank: i32,
    pub ranked_stat: String,
    pub other_stats: Vec<String>,
    pub user_info_attribute: u64,
}

impl LeaderboardStatValuesRow {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("ENAM", &self.entity_name, 64)
            .with_i64("ENID", self.entity_id)
            .with_i32("RANK", self.rank)
            .with_str_capped("RSTA", &self.ranked_stat, 256)
            .with_str_list("STAT", self.other_stats.iter().cloned())
            .with_u64("UATT", self.user_info_attribute)
    }

    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            entity_name: fields.get_str("ENAM").unwrap_or("").to_owned(),
            entity_id: fields.get_i64("ENID").unwrap_or(0),
            rank: fields.get_i32("RANK").unwrap_or(0),
            ranked_stat: fields.get_str("RSTA").unwrap_or("").to_owned(),
            other_stats: fields.get_str_list("STAT"),
            user_info_attribute: fields.get_u64("UATT").unwrap_or(0),
        }
    }
}

/// Build Blaze 3.9.x `Blaze::Stats::LeaderboardStatValues`
/// (`LDLS: list<LeaderboardStatValuesRow>` with 6-field rows).
pub fn build_leaderboard_stat_values(rows: &[LeaderboardStatValuesRow]) -> TdfStruct {
    TdfStruct::new().with_list(
        "LDLS",
        WireType::Struct,
        rows.iter()
            .map(|r| TdfValue::Struct(r.encode_tdf()))
            .collect(),
    )
}
