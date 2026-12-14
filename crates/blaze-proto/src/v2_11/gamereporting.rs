//! Blaze 2.11 `GameReporting` (`0x000C`) constants, error codes, and fixed-width Heat2 TDF codecs.
//!
//! Shares command and notification IDs with Blaze 3.x while providing Blaze 2.11's attribute-map
//! `SubmitGameReportRequest` (`ATRB`, `FNSH`, `GRID: u32`, `GTYP: u32`, `PRCS`, `RPRT`, `RTM`),
//! 3-field `ResultNotification` (`EROR`, `FNL`, `GRID: u32`), and `ERR_GR_OFFLINE_REPORT_INVALID`
//! (`0x012F`, vs `0x012E` in Blaze 3.x).

use std::collections::BTreeMap;

pub use crate::v3_common::gamereporting::{
    CMD_SUBMIT_GAME_REPORT, CMD_SUBMIT_OFFLINE_GAME_REPORT, NOTIF_RESULT_NOTIFICATION,
    gr_command_name, gr_notification_name,
};

use crate::heat2_v2::{Heat2Struct, Heat2V2Error, Heat2Value, TdfMessage};

use super::tags;

/// Blaze 2.11 `GAMEREPORTING_OFFLINE_ERR_REPORT_INVALID` (`0x012F`; `0x012E` in Blaze 3.x).
pub const ERR_GR_OFFLINE_REPORT_INVALID: u16 = 0x012F;

/// Blaze 2.11 `Blaze::GameReporting::GameReportAttrMap` (`RPRT: map<String, String>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameReportAttrMap {
    pub attributes: BTreeMap<String, String>,
}

impl GameReportAttrMap {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let entries: Vec<(Heat2Value, Heat2Value)> = self
            .attributes
            .iter()
            .map(|(k, v)| (Heat2Value::String(k.clone()), Heat2Value::String(v.clone())))
            .collect();
        s.insert_map(tags::RPRT, entries);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut attributes = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::RPRT)? {
            for (k, v) in entries {
                if let (Some(ks), Some(vs)) = (k.to_lossy_string(), v.to_lossy_string()) {
                    attributes.insert(ks, vs);
                }
            }
        }
        Ok(Self { attributes })
    }
}

/// Blaze 2.11 `Blaze::GameReporting::GameReportPlayerMap` (`RPMP: map<u32, GameReportAttrMap>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameReportPlayerMap {
    pub players: BTreeMap<u32, GameReportAttrMap>,
}

fn parse_u32_key(key: &Heat2Value) -> Option<u32> {
    key.as_u32_lossy()
        .or_else(|| key.to_lossy_string()?.trim().parse::<u32>().ok())
}

fn attr_map_from_entries(entries: &[(Heat2Value, Heat2Value)]) -> GameReportAttrMap {
    let mut attributes = BTreeMap::new();
    for (k, v) in entries {
        if let (Some(ks), Some(vs)) = (k.to_lossy_string(), v.to_lossy_string()) {
            attributes.insert(ks, vs);
        }
    }
    GameReportAttrMap { attributes }
}

impl GameReportPlayerMap {
    #[must_use]
    pub fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let entries: Vec<(Heat2Value, Heat2Value)> = self
            .players
            .iter()
            .map(|(&id, attrs)| (Heat2Value::UInt32(id), Heat2Value::Struct(attrs.to_heat2())))
            .collect();
        s.insert_map(tags::RPMP, entries);
        s
    }

    pub fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut players = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::RPMP)? {
            for (k, v) in entries {
                if let Some(id) = parse_u32_key(k) {
                    match v {
                        Heat2Value::Struct(inner) => {
                            players.insert(id, GameReportAttrMap::from_heat2(inner)?);
                        }
                        Heat2Value::Map(flat_entries) => {
                            players.insert(id, attr_map_from_entries(flat_entries));
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(Self { players })
    }
}

/// Blaze 2.11 `Blaze::GameReporting::SubmitGameReportRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubmitGameReportRequest {
    pub attributes: BTreeMap<String, String>,
    pub finished: bool,
    pub game_reporting_id: u32,
    pub game_type_id: u32,
    pub process: bool,
    /// Section map keyed by section/entry ID -> `GameReportPlayerMap` (`RPMP`) -> `GameReportAttrMap` (`RPRT`).
    pub report_sections: BTreeMap<u32, GameReportPlayerMap>,
    /// Flat named report table map (`RTM` entries encoded as `GameReportAttrMap` / `RPRT`).
    pub named_tables: BTreeMap<String, GameReportAttrMap>,
    /// Nested named report table map (`RTM` entries encoded as `GameReportPlayerMap` / `RPMP`).
    pub named_player_tables: BTreeMap<String, GameReportPlayerMap>,
}

impl TdfMessage for SubmitGameReportRequest {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        let atrb: Vec<(Heat2Value, Heat2Value)> = self
            .attributes
            .iter()
            .map(|(k, v)| (Heat2Value::String(k.clone()), Heat2Value::String(v.clone())))
            .collect();
        s.insert_map(tags::ATRB, atrb);
        s.insert_bool(tags::FNSH, self.finished);
        s.insert_u32(tags::GRID, self.game_reporting_id);
        s.insert_u32(tags::GTYP, self.game_type_id);
        s.insert_bool(tags::PRCS, self.process);
        let rprt: Vec<(Heat2Value, Heat2Value)> = self
            .report_sections
            .iter()
            .map(|(&sec_id, pmap)| {
                (
                    Heat2Value::UInt32(sec_id),
                    Heat2Value::Struct(pmap.to_heat2()),
                )
            })
            .collect();
        s.insert_map(tags::RPRT, rprt);
        let mut rtm_structs: BTreeMap<&str, Heat2Struct> = BTreeMap::new();
        for (name, table) in &self.named_tables {
            rtm_structs.insert(name.as_str(), table.to_heat2());
        }
        for (name, pmap) in &self.named_player_tables {
            rtm_structs.insert(name.as_str(), pmap.to_heat2());
        }
        let rtm: Vec<(Heat2Value, Heat2Value)> = rtm_structs
            .into_iter()
            .map(|(name, inner)| {
                (
                    Heat2Value::String(name.to_owned()),
                    Heat2Value::Struct(inner),
                )
            })
            .collect();
        s.insert_map(tags::RTM, rtm);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        let mut attributes = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::ATRB)? {
            for (k, v) in entries {
                if let (Some(ks), Some(vs)) = (k.to_lossy_string(), v.to_lossy_string()) {
                    attributes.insert(ks, vs);
                }
            }
        }
        let mut report_sections = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::RPRT)? {
            for (k, v) in entries {
                if let Some(sec_id) = parse_u32_key(k) {
                    match v {
                        Heat2Value::Struct(inner) => {
                            let pmap = if inner.get(tags::RPMP).is_some() {
                                GameReportPlayerMap::from_heat2(inner)?
                            } else if inner.get(tags::RPRT).is_some() {
                                let attrs = GameReportAttrMap::from_heat2(inner)?;
                                let mut single = GameReportPlayerMap::default();
                                single.players.insert(0, attrs);
                                single
                            } else {
                                GameReportPlayerMap::default()
                            };
                            report_sections.insert(sec_id, pmap);
                        }
                        Heat2Value::Map(flat_entries) => {
                            let mut single = GameReportPlayerMap::default();
                            single
                                .players
                                .insert(0, attr_map_from_entries(flat_entries));
                            report_sections.insert(sec_id, single);
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut named_tables = BTreeMap::new();
        let mut named_player_tables = BTreeMap::new();
        if let Some(entries) = s.get_map(tags::RTM)? {
            for (k, v) in entries {
                if let (Some(name), Heat2Value::Struct(inner)) = (k.to_lossy_string(), v) {
                    if inner.get(tags::RPMP).is_some() {
                        named_player_tables.insert(name, GameReportPlayerMap::from_heat2(inner)?);
                    } else {
                        named_tables.insert(name, GameReportAttrMap::from_heat2(inner)?);
                    }
                }
            }
        }
        Ok(Self {
            attributes,
            finished: s.get_bool(tags::FNSH)?.unwrap_or(true),
            game_reporting_id: s.get_u32(tags::GRID)?.unwrap_or(0),
            game_type_id: s.get_u32(tags::GTYP)?.unwrap_or(0),
            process: s.get_bool(tags::PRCS)?.unwrap_or(true),
            report_sections,
            named_tables,
            named_player_tables,
        })
    }
}

/// Blaze 2.11 `Blaze::GameReporting::ResultNotification` (`0x000C:114`: `EROR`, `FNL`, `GRID: u32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResultNotification {
    pub error: i32,
    pub final_result: bool,
    pub game_reporting_id: u32,
}

impl TdfMessage for ResultNotification {
    fn to_heat2(&self) -> Heat2Struct {
        let mut s = Heat2Struct::new();
        s.insert_i32(tags::EROR, self.error);
        s.insert_bool(tags::FNL, self.final_result);
        s.insert_u32(tags::GRID, self.game_reporting_id);
        s
    }

    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error> {
        Ok(Self {
            error: s.get_i32(tags::EROR)?.unwrap_or(0),
            final_result: s.get_bool(tags::FNL)?.unwrap_or(false),
            game_reporting_id: s.get_u32(tags::GRID)?.unwrap_or(0),
        })
    }
}
