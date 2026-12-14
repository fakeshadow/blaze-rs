//! Blaze 3.19 `Messaging` (`0x000F`) command IDs, notification ID, error codes, and TDF codecs.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const CMD_SEND_MESSAGE: u16 = 1;
pub const CMD_FETCH_MESSAGES: u16 = 2;
pub const CMD_PURGE_MESSAGES: u16 = 3;
pub const CMD_TOUCH_MESSAGES: u16 = 4;
pub const CMD_GET_MESSAGES: u16 = 5;
pub const CMD_SEND_GLOBAL_MESSAGE: u16 = 7;

/// All 6 standard Blaze 3.19 `Messaging` (`0x000F`) RPC command IDs.
pub const ALL_MSG_COMMANDS: [u16; 6] = [
    CMD_SEND_MESSAGE,
    CMD_FETCH_MESSAGES,
    CMD_PURGE_MESSAGES,
    CMD_TOUCH_MESSAGES,
    CMD_GET_MESSAGES,
    CMD_SEND_GLOBAL_MESSAGE,
];

pub fn msg_command_name(id: u16) -> &'static str {
    match id {
        CMD_SEND_MESSAGE => "sendMessage",
        CMD_FETCH_MESSAGES => "fetchMessages",
        CMD_PURGE_MESSAGES => "purgeMessages",
        CMD_TOUCH_MESSAGES => "touchMessages",
        CMD_GET_MESSAGES => "getMessages",
        CMD_SEND_GLOBAL_MESSAGE => "sendGlobalMessage",
        _ => "unknownMessagingCommand",
    }
}

pub use crate::v3_common::messaging::{
    ALL_MSG_ERRORS, ALL_MSG_NOTIFICATIONS, ERR_MSG_DATABASE, ERR_MSG_FEATURE_DISABLED,
    ERR_MSG_INVALID_PARAM, ERR_MSG_MATCH_NOT_FOUND, ERR_MSG_MAX_ATTR_EXCEEDED,
    ERR_MSG_TARGET_INBOX_FULL, ERR_MSG_TARGET_NOT_FOUND, ERR_MSG_TARGET_TYPE_INVALID,
    NOTIF_MESSAGE, build_message_count_response, msg_error_name, msg_notification_name,
    msg_notification_tdf_name,
};

/// 7-field Blaze 3.19 `Blaze::Messaging::ClientMessage`:
/// `ATTR: map<u32, String>`, `FLAG`, `STAT`, `TAG`, `TIDS: list<i64>`, `TTYP: ObjectType`, `TYPE`.
///
/// Note: Blaze 3.19 replaces Blaze 3.15's single `TARG: ObjectId` with `TIDS` + `TTYP`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientMessage {
    pub attr_map: BTreeMap<u32, String>,
    pub flags: u32,
    pub status: u32,
    pub tag: u32,
    pub target_ids: Vec<i64>,
    pub target_type: (u16, u16),
    pub message_type: u32,
}

impl ClientMessage {
    pub fn parse(fields: &TdfStruct) -> Self {
        let mut attr_map = BTreeMap::new();
        if let Some(entries) = fields.get_map("ATTR") {
            for (k, v) in entries {
                if let (Some(ki), Some(vs)) = (k.as_i64(), v.as_str()) {
                    attr_map.insert(ki as u32, vs.to_owned());
                }
            }
        }
        Self {
            attr_map,
            flags: fields.get_u32("FLAG").unwrap_or(0),
            status: fields.get_u32("STAT").unwrap_or(0),
            tag: fields.get_u32("TAG").unwrap_or(0),
            target_ids: fields.get_i64_list("TIDS"),
            target_type: fields.get_object_type("TTYP").unwrap_or((0, 0)),
            message_type: fields.get_u32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (tc, tt) = self.target_type;
        let attr = TdfValue::Map {
            key_type: WireType::Integer,
            val_type: WireType::String,
            entries: self
                .attr_map
                .iter()
                .map(|(&k, v)| (TdfValue::Int(i64::from(k)), TdfValue::String(v.clone())))
                .collect(),
        };
        TdfStruct::new()
            .with("ATTR", attr)
            .with_u32("FLAG", self.flags)
            .with_u32("STAT", self.status)
            .with_u32("TAG", self.tag)
            .with_i64_list("TIDS", self.target_ids.iter().copied())
            .with_object_type("TTYP", tc, tt)
            .with_u32("TYPE", self.message_type)
    }
}

/// `Blaze::Messaging::SendMessageResponse` (`MGID: u64`, `MIDS: list<u64>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageResponse {
    pub message_id: u64,
    pub message_ids: Vec<u64>,
}

impl SendMessageResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            message_id: fields.get_u64("MGID").unwrap_or(0),
            message_ids: fields
                .get_i64_list("MIDS")
                .into_iter()
                .map(|v| v as u64)
                .collect(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u64("MGID", self.message_id)
            .with_i64_list("MIDS", self.message_ids.iter().map(|&id| id as i64))
    }
}

/// Build `Blaze::Messaging::SendMessageResponse` (`MGID`, `MIDS`).
pub fn build_send_message_response(message_id: u64, message_ids: &[u64]) -> TdfStruct {
    SendMessageResponse {
        message_id,
        message_ids: message_ids.to_vec(),
    }
    .encode_tdf()
}

/// `Blaze::Messaging::ServerMessage` (`0x000F:1` `NotifyMessage`:
/// `FLAG`, `MGID: u64`, `NAME[256]`, `PYLD`, `SRCE`, `TIME`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerMessage {
    pub flags: u32,
    pub message_id: u64,
    pub source_name: String,
    pub payload: ClientMessage,
    pub source: (u16, u16, i64),
    pub timestamp: u32,
}

impl ServerMessage {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            flags: fields.get_u32("FLAG").unwrap_or(0),
            message_id: fields.get_u64("MGID").unwrap_or(0),
            source_name: fields.get_str("NAME").unwrap_or("").to_owned(),
            payload: fields
                .get_struct("PYLD")
                .map(ClientMessage::parse)
                .unwrap_or_default(),
            source: fields.get_object_id("SRCE").unwrap_or((0, 0, 0)),
            timestamp: fields.get_u32("TIME").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (sc, st, sid) = self.source;
        TdfStruct::new()
            .with_u32("FLAG", self.flags)
            .with_u64("MGID", self.message_id)
            .with_str_capped("NAME", &self.source_name, 256)
            .with_struct("PYLD", self.payload.encode_tdf())
            .with_object_id("SRCE", sc, st, sid)
            .with_u32("TIME", self.timestamp)
    }
}

/// 11-field `Blaze::Messaging::FetchMessageRequest` (`MGID: u64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchMessageRequest {
    pub flags: u32,
    pub message_id: u64,
    pub page_index: u32,
    pub page_size: u32,
    pub status_mask: u32,
    pub sort_order: i32,
    pub source: (u16, u16, i64),
    pub status: u32,
    pub target: (u16, u16, i64),
    pub message_type: u32,
    pub type_list: Vec<u32>,
}

impl FetchMessageRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            flags: fields.get_u32("FLAG").unwrap_or(0),
            message_id: fields.get_u64("MGID").unwrap_or(0),
            page_index: fields.get_u32("PIDX").unwrap_or(0),
            page_size: fields.get_u32("PSIZ").unwrap_or(0),
            status_mask: fields.get_u32("SMSK").unwrap_or(0),
            sort_order: fields.get_i32("SORT").unwrap_or(0),
            source: fields.get_object_id("SRCE").unwrap_or((0, 0, 0)),
            status: fields.get_u32("STAT").unwrap_or(0),
            target: fields.get_object_id("TARG").unwrap_or((0, 0, 0)),
            message_type: fields.get_u32("TYPE").unwrap_or(0),
            type_list: fields
                .get_i64_list("TYPL")
                .into_iter()
                .map(|v| v as u32)
                .collect(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (sc, st, sid) = self.source;
        let (tc, tt, tid) = self.target;
        TdfStruct::new()
            .with_u32("FLAG", self.flags)
            .with_u64("MGID", self.message_id)
            .with_u32("PIDX", self.page_index)
            .with_u32("PSIZ", self.page_size)
            .with_u32("SMSK", self.status_mask)
            .with_i32("SORT", self.sort_order)
            .with_object_id("SRCE", sc, st, sid)
            .with_u32("STAT", self.status)
            .with_object_id("TARG", tc, tt, tid)
            .with_u32("TYPE", self.message_type)
            .with_u32_list("TYPL", self.type_list.iter().copied())
    }
}

/// 6-field `Blaze::Messaging::PurgeMessageRequest` (`MGID: u64`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurgeMessageRequest {
    pub flags: u32,
    pub message_id: u64,
    pub status_mask: u32,
    pub source: (u16, u16, i64),
    pub status: u32,
    pub message_type: u32,
}

impl PurgeMessageRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            flags: fields.get_u32("FLAG").unwrap_or(0),
            message_id: fields.get_u64("MGID").unwrap_or(0),
            status_mask: fields.get_u32("SMSK").unwrap_or(0),
            source: fields.get_object_id("SRCE").unwrap_or((0, 0, 0)),
            status: fields.get_u32("STAT").unwrap_or(0),
            message_type: fields.get_u32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (sc, st, sid) = self.source;
        TdfStruct::new()
            .with_u32("FLAG", self.flags)
            .with_u64("MGID", self.message_id)
            .with_u32("SMSK", self.status_mask)
            .with_object_id("SRCE", sc, st, sid)
            .with_u32("STAT", self.status)
            .with_u32("TYPE", self.message_type)
    }
}
