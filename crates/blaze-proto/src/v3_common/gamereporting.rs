//! Blaze 3.15 `GameReporting` (`0x001C`) command IDs, notification ID, error codes, and generic TDF codecs.
//!
//! Title-specific game report payloads (embedded inside `GameReport.GAME`, `SubmitGameReportRequest.PRVT`,
//! and `ResultNotification.DATA`) are carried as generic Heat2 `VariableTdf` values (`(tdf_id, TdfStruct)`)
//! so title-specific schemas stay outside `blaze-proto`.

use crate::heat2::TdfStruct;

pub const CMD_SUBMIT_GAME_REPORT: u16 = 1;
pub const CMD_SUBMIT_OFFLINE_GAME_REPORT: u16 = 2;
pub const CMD_SUBMIT_GAME_EVENTS: u16 = 3;
pub const CMD_GET_GAME_REPORT_QUERY: u16 = 4;
pub const CMD_GET_GAME_REPORT_QUERIES_LIST: u16 = 5;
pub const CMD_GET_GAME_REPORTS: u16 = 6;
pub const CMD_GET_GAME_REPORT_VIEW: u16 = 7;
pub const CMD_GET_GAME_REPORT_VIEW_INFO: u16 = 8;
pub const CMD_GET_GAME_REPORT_VIEW_INFO_LIST: u16 = 9;
pub const CMD_GET_GAME_REPORT_TYPES: u16 = 10;
pub const CMD_UPDATE_METRIC: u16 = 11;
pub const CMD_GET_GAME_REPORT_COLUMN_INFO: u16 = 12;
pub const CMD_GET_GAME_REPORT_COLUMN_VALUES: u16 = 13;
pub const CMD_SUBMIT_TRUSTED_MID_GAME_REPORT: u16 = 100;
pub const CMD_SUBMIT_TRUSTED_END_GAME_REPORT: u16 = 101;

/// All 15 standard Blaze 3.15 `GameReporting` (`0x001C`) RPC command IDs.
pub const ALL_GR_COMMANDS: [u16; 15] = [
    CMD_SUBMIT_GAME_REPORT,
    CMD_SUBMIT_OFFLINE_GAME_REPORT,
    CMD_SUBMIT_GAME_EVENTS,
    CMD_GET_GAME_REPORT_QUERY,
    CMD_GET_GAME_REPORT_QUERIES_LIST,
    CMD_GET_GAME_REPORTS,
    CMD_GET_GAME_REPORT_VIEW,
    CMD_GET_GAME_REPORT_VIEW_INFO,
    CMD_GET_GAME_REPORT_VIEW_INFO_LIST,
    CMD_GET_GAME_REPORT_TYPES,
    CMD_UPDATE_METRIC,
    CMD_GET_GAME_REPORT_COLUMN_INFO,
    CMD_GET_GAME_REPORT_COLUMN_VALUES,
    CMD_SUBMIT_TRUSTED_MID_GAME_REPORT,
    CMD_SUBMIT_TRUSTED_END_GAME_REPORT,
];

pub fn gr_command_name(id: u16) -> &'static str {
    match id {
        CMD_SUBMIT_GAME_REPORT => "submitGameReport",
        CMD_SUBMIT_OFFLINE_GAME_REPORT => "submitOfflineGameReport",
        CMD_SUBMIT_GAME_EVENTS => "submitGameEvents",
        CMD_GET_GAME_REPORT_QUERY => "getGameReportQuery",
        CMD_GET_GAME_REPORT_QUERIES_LIST => "getGameReportQueriesList",
        CMD_GET_GAME_REPORTS => "getGameReports",
        CMD_GET_GAME_REPORT_VIEW => "getGameReportView",
        CMD_GET_GAME_REPORT_VIEW_INFO => "getGameReportViewInfo",
        CMD_GET_GAME_REPORT_VIEW_INFO_LIST => "getGameReportViewInfoList",
        CMD_GET_GAME_REPORT_TYPES => "getGameReportTypes",
        CMD_UPDATE_METRIC => "updateMetric",
        CMD_GET_GAME_REPORT_COLUMN_INFO => "getGameReportColumnInfo",
        CMD_GET_GAME_REPORT_COLUMN_VALUES => "getGameReportColumnValues",
        CMD_SUBMIT_TRUSTED_MID_GAME_REPORT => "submitTrustedMidGameReport",
        CMD_SUBMIT_TRUSTED_END_GAME_REPORT => "submitTrustedEndGameReport",
        _ => "unknownGameReportingCommand",
    }
}

pub const NOTIF_RESULT_NOTIFICATION: u16 = 114;

/// All 1 Blaze 3.15 `GameReporting` (`0x001C`) async notification IDs.
pub const ALL_GR_NOTIFICATIONS: [u16; 1] = [NOTIF_RESULT_NOTIFICATION];

pub fn gr_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_RESULT_NOTIFICATION => "ResultNotification",
        _ => "UnknownGameReportingNotification",
    }
}

pub fn gr_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_RESULT_NOTIFICATION => "Blaze::GameReporting::ResultNotification",
        _ => "UnknownGameReportingNotificationTdf",
    }
}

pub const ERR_GR_UNEXPECTED_REPORT: u16 = 0x0001;
pub const ERR_GR_COLLATION_NO_VALID_REPORTS: u16 = 0x0064;
pub const ERR_GR_COLLATION_NO_REPORTS: u16 = 0x0065;
pub const ERR_GR_COLLATION_REPORTS_INCONSISTENT: u16 = 0x0066;
pub const ERR_GR_COLLATION_MISSING_GAME_ATTRIBUTE: u16 = 0x0067;
pub const ERR_GR_COLLATION_INVALID_GAME_ATTRIBUTE: u16 = 0x0068;
pub const ERR_GR_CUSTOM_PROCESSING_FAILED: u16 = 0x00C8;
pub const ERR_GR_CONFIG_MISSING_PROCESSOR_ATTRIBUTE: u16 = 0x00C9;
pub const ERR_GR_CONFIG_INVALID_PROCESSOR_ATTRIBUTE: u16 = 0x00CA;
pub const ERR_GR_CONFIG_STAT_UPDATE_FAILED: u16 = 0x00CB;
pub const ERR_GR_CUSTOM_PROCESS_UPDATED_STATS_FAILED: u16 = 0x00CC;
pub const ERR_GR_INVALID_GAME_TYPE: u16 = 0x00CD;
pub const ERR_GR_OFFLINE_INVALID_GAME_TYPE: u16 = 0x012D;
pub const ERR_GR_OFFLINE_REPORT_INVALID: u16 = 0x012E;
pub const ERR_GR_TRUSTED_INVALID_GAME_TYPE: u16 = 0x0191;
pub const ERR_GR_TRUSTED_REPORT_INVALID: u16 = 0x0192;
pub const ERR_GR_TRUSTED_CLIENT_NOT_TRUSTED: u16 = 0x0193;
pub const ERR_GH_INVALID_COLUMNKEY: u16 = 0x01F6;
pub const ERR_GH_INVALID_FILTER: u16 = 0x01F7;
pub const ERR_GH_INVALID_GAMETYPE: u16 = 0x01F8;
pub const ERR_GH_INVALID_QUERY: u16 = 0x01FA;
pub const ERR_GH_MISSING_QVARS: u16 = 0x01FB;
pub const ERR_GH_INVALID_QVARS: u16 = 0x01FC;

/// All 23 Blaze 3.15 `GameReporting` / `GameHistory` (`0x001C`) component error codes.
pub const ALL_GR_ERRORS: [u16; 23] = [
    ERR_GR_UNEXPECTED_REPORT,
    ERR_GR_COLLATION_NO_VALID_REPORTS,
    ERR_GR_COLLATION_NO_REPORTS,
    ERR_GR_COLLATION_REPORTS_INCONSISTENT,
    ERR_GR_COLLATION_MISSING_GAME_ATTRIBUTE,
    ERR_GR_COLLATION_INVALID_GAME_ATTRIBUTE,
    ERR_GR_CUSTOM_PROCESSING_FAILED,
    ERR_GR_CONFIG_MISSING_PROCESSOR_ATTRIBUTE,
    ERR_GR_CONFIG_INVALID_PROCESSOR_ATTRIBUTE,
    ERR_GR_CONFIG_STAT_UPDATE_FAILED,
    ERR_GR_CUSTOM_PROCESS_UPDATED_STATS_FAILED,
    ERR_GR_INVALID_GAME_TYPE,
    ERR_GR_OFFLINE_INVALID_GAME_TYPE,
    ERR_GR_OFFLINE_REPORT_INVALID,
    ERR_GR_TRUSTED_INVALID_GAME_TYPE,
    ERR_GR_TRUSTED_REPORT_INVALID,
    ERR_GR_TRUSTED_CLIENT_NOT_TRUSTED,
    ERR_GH_INVALID_COLUMNKEY,
    ERR_GH_INVALID_FILTER,
    ERR_GH_INVALID_GAMETYPE,
    ERR_GH_INVALID_QUERY,
    ERR_GH_MISSING_QVARS,
    ERR_GH_INVALID_QVARS,
];

pub fn gr_error_name(err: u16) -> &'static str {
    match err {
        ERR_GR_UNEXPECTED_REPORT => "GAMEREPORTING_ERR_UNEXPECTED_REPORT",
        ERR_GR_COLLATION_NO_VALID_REPORTS => "GAMEREPORTING_COLLATION_ERR_NO_VALID_REPORTS",
        ERR_GR_COLLATION_NO_REPORTS => "GAMEREPORTING_COLLATION_ERR_NO_REPORTS",
        ERR_GR_COLLATION_REPORTS_INCONSISTENT => "GAMEREPORTING_COLLATION_REPORTS_INCONSISTENT",
        ERR_GR_COLLATION_MISSING_GAME_ATTRIBUTE => {
            "GAMEREPORTING_COLLATION_ERR_MISSING_GAME_ATTRIBUTE"
        }
        ERR_GR_COLLATION_INVALID_GAME_ATTRIBUTE => {
            "GAMEREPORTING_COLLATION_ERR_INVALID_GAME_ATTRIBUTE"
        }
        ERR_GR_CUSTOM_PROCESSING_FAILED => "GAMEREPORTING_CUSTOM_ERR_PROCESSING_FAILED",
        ERR_GR_CONFIG_MISSING_PROCESSOR_ATTRIBUTE => {
            "GAMEREPORTING_CONFIG_ERR_MISSING_PROCESSOR_ATTRIBUTE"
        }
        ERR_GR_CONFIG_INVALID_PROCESSOR_ATTRIBUTE => {
            "GAMEREPORTING_CONFIG_ERR_INVALID_PROCESSOR_ATTRIBUTE"
        }
        ERR_GR_CONFIG_STAT_UPDATE_FAILED => "GAMEREPORTING_CONFIG_ERR_STAT_UPDATE_FAILED",
        ERR_GR_CUSTOM_PROCESS_UPDATED_STATS_FAILED => {
            "GAMEREPORTING_CUSTOM_ERR_PROCESS_UPDATED_STATS_FAILED"
        }
        ERR_GR_INVALID_GAME_TYPE => "GAMEREPORTING_ERR_INVALID_GAME_TYPE",
        ERR_GR_OFFLINE_INVALID_GAME_TYPE => "GAMEREPORTING_OFFLINE_ERR_INVALID_GAME_TYPE",
        ERR_GR_OFFLINE_REPORT_INVALID => "GAMEREPORTING_OFFLINE_ERR_REPORT_INVALID",
        ERR_GR_TRUSTED_INVALID_GAME_TYPE => "GAMEREPORTING_TRUSTED_ERR_INVALID_GAME_TYPE",
        ERR_GR_TRUSTED_REPORT_INVALID => "GAMEREPORTING_TRUSTED_ERR_REPORT_INVALID",
        ERR_GR_TRUSTED_CLIENT_NOT_TRUSTED => "GAMEREPORTING_TRUSTED_ERR_CLIENT_NOT_TRUSTED",
        ERR_GH_INVALID_COLUMNKEY => "GAMEHISTORY_ERR_INVALID_COLUMNKEY",
        ERR_GH_INVALID_FILTER => "GAMEHISTORY_ERR_INVALID_FILTER",
        ERR_GH_INVALID_GAMETYPE => "GAMEHISTORY_ERR_INVALID_GAMETYPE",
        ERR_GH_INVALID_QUERY => "GAMEHISTORY_ERR_INVALID_QUERY",
        ERR_GH_MISSING_QVARS => "GAMEHISTORY_ERR_MISSING_QVARS",
        ERR_GH_INVALID_QVARS => "GAMEHISTORY_ERR_INVALID_QVARS",
        _ => "GAMEREPORTING_ERR_UNKNOWN",
    }
}

/// `Blaze::GameReporting::GameReport` (`GAME: VariableTdf`, `GRID: u64`, `GTYP[32]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameReport {
    pub report: Option<(u32, TdfStruct)>,
    pub game_reporting_id: u64,
    pub game_report_name: String,
}

impl GameReport {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            report: fields
                .get_var_tdf("GAME")
                .map(|(tdf_id, s)| (tdf_id, s.clone())),
            game_reporting_id: fields.get_u64("GRID").unwrap_or(0),
            game_report_name: fields.get_str("GTYP").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let mut s = TdfStruct::new()
            .with_u64("GRID", self.game_reporting_id)
            .with_str_capped("GTYP", &self.game_report_name, 32);
        if let Some((tdf_id, body)) = &self.report {
            s = s.with_var_tdf("GAME", *tdf_id, Some(body.clone()));
        } else {
            s = s.with_var_tdf("GAME", 0, None);
        }
        s
    }
}

/// `Blaze::GameReporting::SubmitGameReportRequest` (`FNSH: i32`, `PRVT: VariableTdf`, `RPRT: GameReport`).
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

/// Build `0x001C:114` `Blaze::GameReporting::ResultNotification` (`DATA`, `EROR`, `FNL`, `GHID`, `GRID`).
pub fn build_result_notification(
    game_reporting_id: u64,
    game_history_id: u64,
    error: i32,
    final_result: bool,
    custom_data: Option<(u32, TdfStruct)>,
) -> TdfStruct {
    let mut s = TdfStruct::new()
        .with_i32("EROR", error)
        .with_bool("FNL", final_result)
        .with_u64("GHID", game_history_id)
        .with_u64("GRID", game_reporting_id);
    if let Some((tdf_id, body)) = custom_data {
        s = s.with_var_tdf("DATA", tdf_id, Some(body));
    } else {
        s = s.with_var_tdf("DATA", 0, None);
    }
    s
}
