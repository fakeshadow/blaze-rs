//! Blaze 2.11 `Stats` (`0x0007`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Shares command/notification/error constants and wire-identical structs
//! ([`GetStatGroupRequest`], [`LeaderboardGroupRequest`], [`EntityStatAggregates`]) directly with
//! Blaze 3.x while providing Blaze 2.11 32-bit entity ID/type and string-keyed keyscope schemas.

use std::collections::BTreeMap;

pub use crate::v3_common::stats::{
    CMD_GET_CENTERED_LEADERBOARD, CMD_GET_FILTERED_LEADERBOARD, CMD_GET_KEY_SCOPES_MAP,
    CMD_GET_LEADERBOARD, CMD_GET_LEADERBOARD_ENTITY_COUNT, CMD_GET_LEADERBOARD_GROUP,
    CMD_GET_STAT_GROUP, CMD_GET_STAT_GROUP_LIST, CMD_GET_STATS_BY_GROUP,
    CMD_GET_STATS_BY_GROUP_ASYNC, ERR_STATS_BAD_SCOPE_INFO, ERR_STATS_INVALID_LEADERBOARD_ID,
    EntityStatAggregates, GetStatGroupRequest, LeaderboardGroupRequest, NOTIF_GET_STATS_ASYNC,
    stats_command_name, stats_error_name, stats_notification_name,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, Heat2Value, TdfMessage};

use super::tags;

/// Blaze 2.11 `Stats` error code `STATS_ERR_UNKNOWN_STAT_GROUP` (`0x0009`).
pub const ERR_STATS_UNKNOWN_STAT_GROUP: u16 = 0x0009;

/// Entity type constant for Blaze user entities (`uint32` in Blaze 2.11).
pub const ENTITY_TYPE_USER: u32 = 1;

/// Alias for [`EntityStatAggregates`] matching Blaze 2.x aggregate row naming.
pub type StatAggregateRow = EntityStatAggregates;

fn decode_key_scopes(s: &Heat2Struct) -> Result<BTreeMap<String, String>, Heat2V2Error> {
    let mut map = BTreeMap::new();
    if let Some(entries) = s.get_map(tags::KSUM)? {
        for (k, v) in entries {
            if let (Some(ks), Some(vs)) = (k.to_lossy_string(), v.to_lossy_string()) {
                map.insert(ks, vs);
            }
        }
    }
    Ok(map)
}

fn encode_key_scopes(s: &mut Heat2Struct, scopes: &BTreeMap<String, String>) {
    let entries: Vec<(Heat2Value, Heat2Value)> = scopes
        .iter()
        .map(|(k, v)| (Heat2Value::String(k.clone()), Heat2Value::String(v.clone())))
        .collect();
    s.insert_map(tags::KSUM, entries);
}

// Blaze 2.x fixed-width Heat2 codec implementations for structs shared with Blaze 3.x.

impl TdfMessage for GetStatGroupRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::NAME, &self.name);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
        })
    }
}

impl TdfMessage for LeaderboardGroupRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i32(tags::LBID, self.board_id);
        s.insert_string(tags::NAME, &self.board_name);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            board_id: s.get_i32(tags::LBID)?.unwrap_or(0),
            board_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
        })
    }
}

impl TdfMessage for EntityStatAggregates {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let vals: Vec<Heat2Value> = self
            .aggr_values
            .iter()
            .cloned()
            .map(Heat2Value::String)
            .collect();
        s.insert_list(tags::AGGR, vals);
        s.insert_i32(tags::TYPE, self.aggr_type);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut aggr_values = Vec::new();
        if let Some(items) = s.get_list(tags::AGGR)? {
            for item in items {
                if let Some(text) = item.to_lossy_string() {
                    aggr_values.push(text);
                }
            }
        }
        Ok(Self {
            aggr_values,
            aggr_type: s.get_i32(tags::TYPE)?.unwrap_or(0),
        })
    }
}

// Blaze 2.11 schema-specific Stats types.

/// Blaze 2.11 `Blaze::Stats::KeyScopeItem` (`KSIT: i32`, `KSVL: list<String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyScopeItem {
    pub enable_aggregation: i32,
    pub values: Vec<String>,
}

impl KeyScopeItem {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i32(tags::KSIT, self.enable_aggregation);
        let ksvl: Vec<Heat2Value> = self
            .values
            .iter()
            .cloned()
            .map(Heat2Value::String)
            .collect();
        s.insert_list(tags::KSVL, ksvl);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut values = Vec::new();
        if let Some(items) = s.get_list(tags::KSVL)? {
            for item in items {
                if let Some(text) = item.to_lossy_string() {
                    values.push(text);
                }
            }
        }
        Ok(Self {
            enable_aggregation: s.get_i32(tags::KSIT)?.unwrap_or(0),
            values,
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::KeyScopes` (`KSIT: map<String, KeyScopeItem>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyScopes {
    pub items: BTreeMap<String, KeyScopeItem>,
}

impl TdfMessage for KeyScopes {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let entries: Vec<(Heat2Value, Heat2Value)> = self
            .items
            .iter()
            .map(|(k, v)| {
                (
                    Heat2Value::String(k.clone()),
                    Heat2Value::Struct(v.to_heat2()),
                )
            })
            .collect();
        s.insert_map(tags::KSIT, entries);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut items = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::KSIT)? {
            for (k, v) in entries {
                if let (Some(name), Heat2Value::Struct(inner)) = (k.to_lossy_string(), v) {
                    items.insert(name, KeyScopeItem::from_heat2(inner)?);
                }
            }
        }
        Ok(Self { items })
    }
}

/// Blaze 2.11 `Blaze::Stats::StatGroupSummary` (`DESC`, `KSUM`, `META`, `NAME`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatGroupSummary {
    pub description: String,
    pub key_scopes: BTreeMap<String, String>,
    pub metadata: String,
    pub name: String,
}

impl StatGroupSummary {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::DESC, &self.description);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_string(tags::META, &self.metadata);
        s.insert_string(tags::NAME, &self.name);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            description: s.get_string(tags::DESC)?.unwrap_or_default().to_owned(),
            key_scopes: decode_key_scopes(s)?,
            metadata: s.get_string(tags::META)?.unwrap_or_default().to_owned(),
            name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::StatGroupList` (`GRPS: list<StatGroupSummary>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatGroupList {
    pub groups: Vec<StatGroupSummary>,
}

impl TdfMessage for StatGroupList {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let grps: Vec<Heat2Value> = self
            .groups
            .iter()
            .map(|g| Heat2Value::Struct(g.to_heat2()))
            .collect();
        s.insert_list(tags::GRPS, grps);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut groups = Vec::new();
        if let Some(items) = s.get_list(tags::GRPS)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    groups.push(StatGroupSummary::from_heat2(inner)?);
                }
            }
        }
        Ok(Self { groups })
    }
}

/// Blaze 2.11 7-field `Blaze::Stats::StatDescSummary` (`FRMT`, `KIND`, `LDSC`, `META`, `NAME`, `SDSC`, `TYPE`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatDescSummary {
    pub format: String,
    pub kind: String,
    pub long_desc: String,
    pub metadata: String,
    pub name: String,
    pub short_desc: String,
    pub stat_type: i32,
}

impl StatDescSummary {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::FRMT, &self.format);
        s.insert_string(tags::KIND, &self.kind);
        s.insert_string(tags::LDSC, &self.long_desc);
        s.insert_string(tags::META, &self.metadata);
        s.insert_string(tags::NAME, &self.name);
        s.insert_string(tags::SDSC, &self.short_desc);
        s.insert_i32(tags::TYPE, self.stat_type);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            format: s.get_string(tags::FRMT)?.unwrap_or_default().to_owned(),
            kind: s.get_string(tags::KIND)?.unwrap_or_default().to_owned(),
            long_desc: s.get_string(tags::LDSC)?.unwrap_or_default().to_owned(),
            metadata: s.get_string(tags::META)?.unwrap_or_default().to_owned(),
            name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            short_desc: s.get_string(tags::SDSC)?.unwrap_or_default().to_owned(),
            stat_type: s.get_i32(tags::TYPE)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::StatGroupResponse` (`CTYP`, `DESC`, `ETYP`, `KSUM`, `META`, `NAME`, `STAT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatGroupResponse {
    pub category_type: u32,
    pub description: String,
    pub entity_type: u32,
    pub key_scopes: BTreeMap<String, String>,
    pub metadata: String,
    pub name: String,
    pub stat_descs: Vec<StatDescSummary>,
}

impl TdfMessage for StatGroupResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::CTYP, self.category_type);
        s.insert_string(tags::DESC, &self.description);
        s.insert_u32(tags::ETYP, self.entity_type);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_string(tags::META, &self.metadata);
        s.insert_string(tags::NAME, &self.name);
        let stat: Vec<Heat2Value> = self
            .stat_descs
            .iter()
            .map(|d| Heat2Value::Struct(d.to_heat2()))
            .collect();
        s.insert_list(tags::STAT, stat);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut stat_descs = Vec::new();
        if let Some(items) = s.get_list(tags::STAT)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    stat_descs.push(StatDescSummary::from_heat2(inner)?);
                }
            }
        }
        Ok(Self {
            category_type: s.get_u32(tags::CTYP)?.unwrap_or(0),
            description: s.get_string(tags::DESC)?.unwrap_or_default().to_owned(),
            entity_type: s.get_u32(tags::ETYP)?.unwrap_or(ENTITY_TYPE_USER),
            key_scopes: decode_key_scopes(s)?,
            metadata: s.get_string(tags::META)?.unwrap_or_default().to_owned(),
            name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            stat_descs,
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::GetStatsByGroupRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetStatsByGroupRequest {
    pub aggregate_flags: u32,
    pub context_id: u32,
    pub entity_ids: Vec<u32>,
    pub key_scopes: BTreeMap<String, String>,
    pub group_name: String,
    pub period_ctr: i32,
    pub period_offset: i32,
    pub period_type: i32,
    pub time: i32,
    pub view_id: u32,
}

impl TdfMessage for GetStatsByGroupRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::AGGR, self.aggregate_flags);
        s.insert_u32(tags::CID, self.context_id);
        let eids: Vec<Heat2Value> = self
            .entity_ids
            .iter()
            .copied()
            .map(Heat2Value::UInt32)
            .collect();
        s.insert_list(tags::EID, eids);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_string(tags::NAME, &self.group_name);
        s.insert_i32(tags::PCTR, self.period_ctr);
        s.insert_i32(tags::POFF, self.period_offset);
        s.insert_i32(tags::PTYP, self.period_type);
        s.insert_i32(tags::TIME, self.time);
        s.insert_u32(tags::VID, self.view_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut entity_ids = Vec::new();
        if let Some(items) = s.get_list(tags::EID)? {
            for item in items {
                if let Some(id) = item.as_u32_lossy() {
                    entity_ids.push(id);
                }
            }
        }
        Ok(Self {
            aggregate_flags: s.get_u32(tags::AGGR)?.unwrap_or(0),
            context_id: s.get_u32(tags::CID)?.unwrap_or(0),
            entity_ids,
            key_scopes: decode_key_scopes(s)?,
            group_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            period_ctr: s.get_i32(tags::PCTR)?.unwrap_or(0),
            period_offset: s.get_i32(tags::POFF)?.unwrap_or(0),
            period_type: s.get_i32(tags::PTYP)?.unwrap_or(0),
            time: s.get_i32(tags::TIME)?.unwrap_or(0),
            view_id: s.get_u32(tags::VID)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::EntityStats` (`EID: u32`, `ETYP: u32`, `POFF: i32`, `STAT: list<String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntityStats {
    pub entity_id: u32,
    pub entity_type: u32,
    pub period_offset: i32,
    pub stat_values: Vec<String>,
}

impl EntityStats {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::EID, self.entity_id);
        s.insert_u32(tags::ETYP, self.entity_type);
        s.insert_i32(tags::POFF, self.period_offset);
        let vals: Vec<Heat2Value> = self
            .stat_values
            .iter()
            .cloned()
            .map(Heat2Value::String)
            .collect();
        s.insert_list(tags::STAT, vals);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut stat_values = Vec::new();
        if let Some(items) = s.get_list(tags::STAT)? {
            for item in items {
                if let Some(text) = item.to_lossy_string() {
                    stat_values.push(text);
                }
            }
        }
        Ok(Self {
            entity_id: s.get_u32(tags::EID)?.unwrap_or(0),
            entity_type: s.get_u32(tags::ETYP)?.unwrap_or(ENTITY_TYPE_USER),
            period_offset: s.get_i32(tags::POFF)?.unwrap_or(0),
            stat_values,
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::StatValues` (`AGGR`, `STAT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatValues {
    pub aggregates: Vec<EntityStatAggregates>,
    pub entity_stats: Vec<EntityStats>,
}

impl TdfMessage for StatValues {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let aggr: Vec<Heat2Value> = self
            .aggregates
            .iter()
            .map(|a| Heat2Value::Struct(a.to_heat2()))
            .collect();
        s.insert_list(tags::AGGR, aggr);
        let rows: Vec<Heat2Value> = self
            .entity_stats
            .iter()
            .map(|e| Heat2Value::Struct(e.to_heat2()))
            .collect();
        s.insert_list(tags::STAT, rows);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut aggregates = Vec::new();
        if let Some(items) = s.get_list(tags::AGGR)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    aggregates.push(EntityStatAggregates::from_heat2(inner)?);
                }
            }
        }
        let mut entity_stats = Vec::new();
        if let Some(items) = s.get_list(tags::STAT)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    entity_stats.push(EntityStats::from_heat2(inner)?);
                }
            }
        }
        Ok(Self {
            aggregates,
            entity_stats,
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::GetStatsAsyncNotification` (`GRNM`, `KEY`, `LAST`, `STS`, `VID`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetStatsAsyncNotification {
    pub group_name: String,
    pub scope_key: String,
    pub last: bool,
    pub stats: StatValues,
    pub view_id: u32,
}

impl TdfMessage for GetStatsAsyncNotification {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::GRNM, &self.group_name);
        s.insert_string(tags::KEY, &self.scope_key);
        s.insert_bool(tags::LAST, self.last);
        s.insert_struct(tags::STS, self.stats.to_heat2());
        s.insert_u32(tags::VID, self.view_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let stats = match s.get_struct(tags::STS)? {
            Some(inner) => StatValues::from_heat2(inner)?,
            None => StatValues::default(),
        };
        Ok(Self {
            group_name: s.get_string(tags::GRNM)?.unwrap_or_default().to_owned(),
            scope_key: s.get_string(tags::KEY)?.unwrap_or_default().to_owned(),
            last: s.get_bool(tags::LAST)?.unwrap_or(false),
            stats,
            view_id: s.get_u32(tags::VID)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::LeaderboardGroupResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardGroupResponse {
    pub board_name: String,
    pub category_type: u32,
    pub description: String,
    pub entity_type: u32,
    pub key_scopes: BTreeMap<String, String>,
    pub leaderboard_size: i32,
    pub stat_descs: Vec<StatDescSummary>,
    pub metadata: String,
    pub group_name: String,
    pub stat_name: String,
}

impl TdfMessage for LeaderboardGroupResponse {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::BNAM, &self.board_name);
        s.insert_u32(tags::CTYP, self.category_type);
        s.insert_string(tags::DESC, &self.description);
        s.insert_u32(tags::ETYP, self.entity_type);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_i32(tags::LBSZ, self.leaderboard_size);
        let list: Vec<Heat2Value> = self
            .stat_descs
            .iter()
            .map(|d| Heat2Value::Struct(d.to_heat2()))
            .collect();
        s.insert_list(tags::LIST, list);
        s.insert_string(tags::META, &self.metadata);
        s.insert_string(tags::NAME, &self.group_name);
        s.insert_string(tags::SNAM, &self.stat_name);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut stat_descs = Vec::new();
        if let Some(items) = s.get_list(tags::LIST)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    stat_descs.push(StatDescSummary::from_heat2(inner)?);
                }
            }
        }
        Ok(Self {
            board_name: s.get_string(tags::BNAM)?.unwrap_or_default().to_owned(),
            category_type: s.get_u32(tags::CTYP)?.unwrap_or(0),
            description: s.get_string(tags::DESC)?.unwrap_or_default().to_owned(),
            entity_type: s.get_u32(tags::ETYP)?.unwrap_or(ENTITY_TYPE_USER),
            key_scopes: decode_key_scopes(s)?,
            leaderboard_size: s.get_i32(tags::LBSZ)?.unwrap_or(0),
            stat_descs,
            metadata: s.get_string(tags::META)?.unwrap_or_default().to_owned(),
            group_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            stat_name: s.get_string(tags::SNAM)?.unwrap_or_default().to_owned(),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::LeaderboardEntityCountRequest` (`CID`, `KSUM`, `LBID`, `NAME`, `POFF`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardEntityCountRequest {
    pub context_id: u32,
    pub key_scopes: BTreeMap<String, String>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
}

impl TdfMessage for LeaderboardEntityCountRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::CID, self.context_id);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_i32(tags::LBID, self.board_id);
        s.insert_string(tags::NAME, &self.board_name);
        s.insert_i32(tags::POFF, self.period_offset);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            context_id: s.get_u32(tags::CID)?.unwrap_or(0),
            key_scopes: decode_key_scopes(s)?,
            board_id: s.get_i32(tags::LBID)?.unwrap_or(0),
            board_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            period_offset: s.get_i32(tags::POFF)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::EntityCount` (`CNT: i32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EntityCount {
    pub count: i32,
}

impl TdfMessage for EntityCount {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i32(tags::CNT, self.count);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            count: s.get_i32(tags::CNT)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::LeaderboardStatsRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardStatsRequest {
    pub context_id: u32,
    pub count: i32,
    pub key_scopes: BTreeMap<String, String>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
    pub rank_start: i32,
    pub time: i32,
}

impl TdfMessage for LeaderboardStatsRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::CID, self.context_id);
        s.insert_i32(tags::COUN, self.count);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_i32(tags::LBID, self.board_id);
        s.insert_string(tags::NAME, &self.board_name);
        s.insert_i32(tags::POFF, self.period_offset);
        s.insert_i32(tags::STRT, self.rank_start);
        s.insert_i32(tags::TIME, self.time);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            context_id: s.get_u32(tags::CID)?.unwrap_or(0),
            count: s.get_i32(tags::COUN)?.unwrap_or(12),
            key_scopes: decode_key_scopes(s)?,
            board_id: s.get_i32(tags::LBID)?.unwrap_or(0),
            board_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            period_offset: s.get_i32(tags::POFF)?.unwrap_or(0),
            rank_start: s.get_i32(tags::STRT)?.unwrap_or(1),
            time: s.get_i32(tags::TIME)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::CenteredLeaderboardStatsRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CenteredLeaderboardStatsRequest {
    pub center_entity_id: u32,
    pub context_id: u32,
    pub count: i32,
    pub key_scopes: BTreeMap<String, String>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
    pub time: i32,
}

impl TdfMessage for CenteredLeaderboardStatsRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_u32(tags::CENT, self.center_entity_id);
        s.insert_u32(tags::CID, self.context_id);
        s.insert_i32(tags::COUN, self.count);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_i32(tags::LBID, self.board_id);
        s.insert_string(tags::NAME, &self.board_name);
        s.insert_i32(tags::POFF, self.period_offset);
        s.insert_i32(tags::TIME, self.time);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            center_entity_id: s.get_u32(tags::CENT)?.unwrap_or(0),
            context_id: s.get_u32(tags::CID)?.unwrap_or(0),
            count: s.get_i32(tags::COUN)?.unwrap_or(12),
            key_scopes: decode_key_scopes(s)?,
            board_id: s.get_i32(tags::LBID)?.unwrap_or(0),
            board_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            period_offset: s.get_i32(tags::POFF)?.unwrap_or(0),
            time: s.get_i32(tags::TIME)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::FilteredLeaderboardStatsRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilteredLeaderboardStatsRequest {
    pub list_name: String,
    pub context_id: u32,
    pub entity_ids: Vec<u32>,
    pub key_scopes: BTreeMap<String, String>,
    pub board_id: i32,
    pub board_name: String,
    pub period_offset: i32,
    pub time: i32,
}

impl TdfMessage for FilteredLeaderboardStatsRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::ANAM, &self.list_name);
        s.insert_u32(tags::CID, self.context_id);
        let idls: Vec<Heat2Value> = self
            .entity_ids
            .iter()
            .copied()
            .map(Heat2Value::UInt32)
            .collect();
        s.insert_list(tags::IDLS, idls);
        encode_key_scopes(&mut s, &self.key_scopes);
        s.insert_i32(tags::LBID, self.board_id);
        s.insert_string(tags::NAME, &self.board_name);
        s.insert_i32(tags::POFF, self.period_offset);
        s.insert_i32(tags::TIME, self.time);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut entity_ids = Vec::new();
        if let Some(items) = s.get_list(tags::IDLS)? {
            for item in items {
                if let Some(id) = item.as_u32_lossy() {
                    entity_ids.push(id);
                }
            }
        }
        Ok(Self {
            list_name: s.get_string(tags::ANAM)?.unwrap_or_default().to_owned(),
            context_id: s.get_u32(tags::CID)?.unwrap_or(0),
            entity_ids,
            key_scopes: decode_key_scopes(s)?,
            board_id: s.get_i32(tags::LBID)?.unwrap_or(0),
            board_name: s.get_string(tags::NAME)?.unwrap_or_default().to_owned(),
            period_offset: s.get_i32(tags::POFF)?.unwrap_or(0),
            time: s.get_i32(tags::TIME)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 6-field `Blaze::Stats::LeaderboardStatValuesRow` (`ENAM`, `ENID: u32`, `RANK`, `RSTA`, `STAT`, `UATT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardStatValuesRow {
    pub entity_name: String,
    pub entity_id: u32,
    pub rank: i32,
    pub ranked_stat: String,
    pub other_stats: Vec<String>,
    pub user_attribute: u64,
}

impl LeaderboardStatValuesRow {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_string(tags::ENAM, &self.entity_name);
        s.insert_u32(tags::ENID, self.entity_id);
        s.insert_i32(tags::RANK, self.rank);
        s.insert_string(tags::RSTA, &self.ranked_stat);
        let stat: Vec<Heat2Value> = self
            .other_stats
            .iter()
            .cloned()
            .map(Heat2Value::String)
            .collect();
        s.insert_list(tags::STAT, stat);
        s.insert_u64(tags::UATT, self.user_attribute);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut other_stats = Vec::new();
        if let Some(items) = s.get_list(tags::STAT)? {
            for item in items {
                if let Some(text) = item.to_lossy_string() {
                    other_stats.push(text);
                }
            }
        }
        Ok(Self {
            entity_name: s.get_string(tags::ENAM)?.unwrap_or_default().to_owned(),
            entity_id: s.get_u32(tags::ENID)?.unwrap_or(0),
            rank: s.get_i32(tags::RANK)?.unwrap_or(0),
            ranked_stat: s.get_string(tags::RSTA)?.unwrap_or_default().to_owned(),
            other_stats,
            user_attribute: s.get_u64(tags::UATT)?.unwrap_or(0),
        })
    }
}

/// Blaze 2.11 `Blaze::Stats::LeaderboardStatValues` (`LDLS: list<LeaderboardStatValuesRow>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderboardStatValues {
    pub rows: Vec<LeaderboardStatValuesRow>,
}

impl TdfMessage for LeaderboardStatValues {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let ldls: Vec<Heat2Value> = self
            .rows
            .iter()
            .map(|r| Heat2Value::Struct(r.to_heat2()))
            .collect();
        s.insert_list(tags::LDLS, ldls);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut rows = Vec::new();
        if let Some(items) = s.get_list(tags::LDLS)? {
            for item in items {
                if let Heat2Value::Struct(inner) = item {
                    rows.push(LeaderboardStatValuesRow::from_heat2(inner)?);
                }
            }
        }
        Ok(Self { rows })
    }
}
