//! Blaze 3.19 `GpsContentController` (`0x001B`) command IDs and TDF codecs.

use std::collections::BTreeMap;

use crate::heat2::TdfStruct;

pub const COMP_GPS_CONTENT_CONTROLLER: u16 = 0x001B;

pub const CMD_FILE_PETITION: u16 = 1;
pub const CMD_FETCH_CONTENT: u16 = 2;
pub const CMD_SHOW_CONTENT: u16 = 3;

/// All 3 standard Blaze 3.19 `GpsContentController` (`0x001B`) RPC command IDs.
pub const ALL_GPS_COMMANDS: [u16; 3] = [CMD_FILE_PETITION, CMD_FETCH_CONTENT, CMD_SHOW_CONTENT];

pub fn gps_command_name(id: u16) -> &'static str {
    match id {
        CMD_FILE_PETITION => "filePetition",
        CMD_FETCH_CONTENT => "fetchContent",
        CMD_SHOW_CONTENT => "showContent",
        _ => "unknownGpsContentControllerCommand",
    }
}

/// 7-field Blaze 3.19 `Blaze::GpsContentController::FilePetitionRequest` (`0x001B:1`):
/// `ANVP: map<String, String>`, `COID: ObjectId`, `COTY: string`, `PTDE: string`, `SUBJ: string`,
/// `TMZO: string`, `TRGT: list<i64>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilePetitionRequest {
    pub attribute_map: BTreeMap<String, String>,
    pub content_id: (u16, u16, i64),
    pub complaint_type: String,
    pub petition_detail: String,
    pub subject: String,
    pub time_zone: String,
    pub target_users: Vec<i64>,
}

impl FilePetitionRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            attribute_map: fields.get_str_map("ANVP"),
            content_id: fields.get_object_id("COID").unwrap_or((0, 0, 0)),
            complaint_type: fields.get_str("COTY").unwrap_or("").to_owned(),
            petition_detail: fields.get_str("PTDE").unwrap_or("").to_owned(),
            subject: fields.get_str("SUBJ").unwrap_or("").to_owned(),
            time_zone: fields.get_str("TMZO").unwrap_or("").to_owned(),
            target_users: fields.get_i64_list("TRGT"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (comp, etype, eid) = self.content_id;
        TdfStruct::new()
            .with_str_btree("ANVP", &self.attribute_map)
            .with_object_id("COID", comp, etype, eid)
            .with_str_capped("COTY", &self.complaint_type, 64)
            .with_str_capped("PTDE", &self.petition_detail, 1024)
            .with_str_capped("SUBJ", &self.subject, 256)
            .with_str_capped("TMZO", &self.time_zone, 64)
            .with_i64_list("TRGT", self.target_users.iter().copied())
    }
}

/// `Blaze::GpsContentController::FilePetitionResponse` (`0x001B:1`, `GUID: string`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilePetitionResponse {
    pub petition_guid: String,
}

impl FilePetitionResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            petition_guid: fields.get_str("GUID").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new().with_str_capped("GUID", &self.petition_guid, 64)
    }
}

/// Build `Blaze::GpsContentController::FilePetitionResponse` (`GUID`).
pub fn build_file_petition_response(petition_guid: &str) -> TdfStruct {
    FilePetitionResponse {
        petition_guid: petition_guid.to_owned(),
    }
    .encode_tdf()
}
