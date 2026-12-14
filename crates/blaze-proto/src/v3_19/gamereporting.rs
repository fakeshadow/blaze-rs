//! Blaze 3.19 `GameReporting` (`0x001C`) command IDs, notification ID, error codes, and generic TDF codecs.
//!
//! Title-specific game report payloads (embedded inside `GameReport.GAME`,
//! `SubmitGameReportRequest.PRVT`, and `ResultNotification.DATA`) are carried strictly as generic
//! Heat2 `VariableTdf` values (`Option<(u32, TdfStruct)>`) so title-specific schemas stay outside
//! `blaze-proto`.

use crate::heat2::TdfStruct;

pub use crate::v3_common::gamereporting::{
    ALL_GR_COMMANDS, ALL_GR_ERRORS, ALL_GR_NOTIFICATIONS, CMD_GET_GAME_REPORT_COLUMN_INFO,
    CMD_GET_GAME_REPORT_COLUMN_VALUES, CMD_GET_GAME_REPORT_QUERIES_LIST, CMD_GET_GAME_REPORT_QUERY,
    CMD_GET_GAME_REPORT_TYPES, CMD_GET_GAME_REPORT_VIEW, CMD_GET_GAME_REPORT_VIEW_INFO,
    CMD_GET_GAME_REPORT_VIEW_INFO_LIST, CMD_GET_GAME_REPORTS, CMD_SUBMIT_GAME_EVENTS,
    CMD_SUBMIT_GAME_REPORT, CMD_SUBMIT_OFFLINE_GAME_REPORT, CMD_SUBMIT_TRUSTED_END_GAME_REPORT,
    CMD_SUBMIT_TRUSTED_MID_GAME_REPORT, CMD_UPDATE_METRIC, ERR_GH_INVALID_COLUMNKEY,
    ERR_GH_INVALID_FILTER, ERR_GH_INVALID_GAMETYPE, ERR_GH_INVALID_QUERY, ERR_GH_INVALID_QVARS,
    ERR_GH_MISSING_QVARS, ERR_GR_COLLATION_INVALID_GAME_ATTRIBUTE,
    ERR_GR_COLLATION_MISSING_GAME_ATTRIBUTE, ERR_GR_COLLATION_NO_REPORTS,
    ERR_GR_COLLATION_NO_VALID_REPORTS, ERR_GR_COLLATION_REPORTS_INCONSISTENT,
    ERR_GR_CONFIG_INVALID_PROCESSOR_ATTRIBUTE, ERR_GR_CONFIG_MISSING_PROCESSOR_ATTRIBUTE,
    ERR_GR_CONFIG_STAT_UPDATE_FAILED, ERR_GR_CUSTOM_PROCESS_UPDATED_STATS_FAILED,
    ERR_GR_CUSTOM_PROCESSING_FAILED, ERR_GR_INVALID_GAME_TYPE, ERR_GR_OFFLINE_INVALID_GAME_TYPE,
    ERR_GR_OFFLINE_REPORT_INVALID, ERR_GR_TRUSTED_CLIENT_NOT_TRUSTED,
    ERR_GR_TRUSTED_INVALID_GAME_TYPE, ERR_GR_TRUSTED_REPORT_INVALID, ERR_GR_UNEXPECTED_REPORT,
    NOTIF_RESULT_NOTIFICATION, build_result_notification, gr_command_name, gr_error_name,
    gr_notification_name, gr_notification_tdf_name,
};

/// 4-field Blaze 3.19 `Blaze::GameReporting::GameReport`:
/// `GAME: VariableTdf`, `GRID: u64`, `GTYP[32]`, `PART: list<i64>` (added in Blaze 3.19).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameReport {
    /// Generic `VariableTdf` `(tdf_id, TdfStruct)` carrying the title-defined report payload.
    pub report: Option<(u32, TdfStruct)>,
    pub game_reporting_id: u64,
    pub game_report_name: String,
    /// `PART` — optional list of participant Blaze IDs.
    pub participants: Vec<i64>,
}

impl GameReport {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            report: fields
                .get_var_tdf("GAME")
                .map(|(tdf_id, s)| (tdf_id, s.clone())),
            game_reporting_id: fields.get_u64("GRID").unwrap_or(0),
            game_report_name: fields.get_str("GTYP").unwrap_or("").to_owned(),
            participants: fields.get_i64_list("PART"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_u64("GRID", self.game_reporting_id)
            .with_str_capped("GTYP", &self.game_report_name, 32)
            .with_i64_list("PART", self.participants.iter().copied());
        if let Some((tdf_id, body)) = &self.report {
            s = s.with_var_tdf("GAME", *tdf_id, Some(body.clone()));
        } else {
            s = s.with_var_tdf("GAME", 0, None);
        }
        s
    }
}

/// `Blaze::GameReporting::SubmitGameReportRequest`
/// (`FNSH: i32`, `PRVT: VariableTdf`, `RPRT: GameReport`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubmitGameReportRequest {
    pub finished_status: i32,
    pub private_report: Option<(u32, TdfStruct)>,
    pub game_report: GameReport,
}

impl SubmitGameReportRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            finished_status: fields.get_i32("FNSH").unwrap_or(0),
            private_report: fields
                .get_var_tdf("PRVT")
                .map(|(tdf_id, s)| (tdf_id, s.clone())),
            game_report: fields
                .get_struct("RPRT")
                .map(GameReport::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_i32("FNSH", self.finished_status)
            .with_struct("RPRT", self.game_report.encode_tdf());
        if let Some((tdf_id, body)) = &self.private_report {
            s = s.with_var_tdf("PRVT", *tdf_id, Some(body.clone()));
        } else {
            s = s.with_var_tdf("PRVT", 0, None);
        }
        s
    }
}
