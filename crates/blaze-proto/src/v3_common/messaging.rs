//! Blaze 3.15 `Messaging` (`0x000F`) command IDs, notification ID, error codes, and TDF codecs.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const CMD_SEND_MESSAGE: u16 = 1;
pub const CMD_FETCH_MESSAGES: u16 = 2;
pub const CMD_PURGE_MESSAGES: u16 = 3;
pub const CMD_TOUCH_MESSAGES: u16 = 4;
pub const CMD_GET_MESSAGES: u16 = 5;

/// All 5 standard Blaze 3.15 `Messaging` (`0x000F`) RPC command IDs.
pub const ALL_MSG_COMMANDS: [u16; 5] = [
    CMD_SEND_MESSAGE,
    CMD_FETCH_MESSAGES,
    CMD_PURGE_MESSAGES,
    CMD_TOUCH_MESSAGES,
    CMD_GET_MESSAGES,
];

pub fn msg_command_name(id: u16) -> &'static str {
    match id {
        CMD_SEND_MESSAGE => "sendMessage",
        CMD_FETCH_MESSAGES => "fetchMessages",
        CMD_PURGE_MESSAGES => "purgeMessages",
        CMD_TOUCH_MESSAGES => "touchMessages",
        CMD_GET_MESSAGES => "getMessages",
        _ => "unknownMessagingCommand",
    }
}

pub const NOTIF_MESSAGE: u16 = 1;

/// All 1 Blaze 3.15 `Messaging` (`0x000F`) async notification IDs.
pub const ALL_MSG_NOTIFICATIONS: [u16; 1] = [NOTIF_MESSAGE];

pub fn msg_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_MESSAGE => "NotifyMessage",
        _ => "UnknownMessagingNotification",
    }
}

pub fn msg_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_MESSAGE => "Blaze::Messaging::ServerMessage",
        _ => "UnknownMessagingNotificationTdf",
    }
}

pub const ERR_MSG_MAX_ATTR_EXCEEDED: u16 = 0x0002;
pub const ERR_MSG_DATABASE: u16 = 0x0003;
pub const ERR_MSG_TARGET_NOT_FOUND: u16 = 0x0004;
pub const ERR_MSG_TARGET_TYPE_INVALID: u16 = 0x0005;
pub const ERR_MSG_TARGET_INBOX_FULL: u16 = 0x0006;
pub const ERR_MSG_MATCH_NOT_FOUND: u16 = 0x0007;
pub const ERR_MSG_FEATURE_DISABLED: u16 = 0x0008;
pub const ERR_MSG_INVALID_PARAM: u16 = 0x0009;

/// All 8 Blaze 3.15 `Messaging` (`0x000F`) component error codes.
pub const ALL_MSG_ERRORS: [u16; 8] = [
    ERR_MSG_MAX_ATTR_EXCEEDED,
    ERR_MSG_DATABASE,
    ERR_MSG_TARGET_NOT_FOUND,
    ERR_MSG_TARGET_TYPE_INVALID,
    ERR_MSG_TARGET_INBOX_FULL,
    ERR_MSG_MATCH_NOT_FOUND,
    ERR_MSG_FEATURE_DISABLED,
    ERR_MSG_INVALID_PARAM,
];

pub fn msg_error_name(err: u16) -> &'static str {
    match err {
        ERR_MSG_MAX_ATTR_EXCEEDED => "MESSAGING_ERR_MAX_ATTR_EXCEEDED",
        ERR_MSG_DATABASE => "MESSAGING_ERR_DATABASE",
        ERR_MSG_TARGET_NOT_FOUND => "MESSAGING_ERR_TARGET_NOT_FOUND",
        ERR_MSG_TARGET_TYPE_INVALID => "MESSAGING_ERR_TARGET_TYPE_INVALID",
        ERR_MSG_TARGET_INBOX_FULL => "MESSAGING_ERR_TARGET_INBOX_FULL",
        ERR_MSG_MATCH_NOT_FOUND => "MESSAGING_ERR_MATCH_NOT_FOUND",
        ERR_MSG_FEATURE_DISABLED => "MESSAGING_ERR_FEATURE_DISABLED",
        ERR_MSG_INVALID_PARAM => "MESSAGING_ERR_INVALID_PARAM",
        _ => "MESSAGING_ERR_UNKNOWN",
    }
}

/// `Blaze::Messaging::ClientMessage` (`ATTR: map<u32, String>`, `FLAG`, `STAT`, `TAG`, `TARG`, `TYPE`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientMessage {
    pub attr_map: BTreeMap<u32, String>,
    pub flags: u32,
    pub status: u32,
    pub tag: u32,
    pub target: (u16, u16, i64),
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
            target: fields.get_object_id("TARG").unwrap_or((0, 0, 0)),
            message_type: fields.get_u32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (tc, tt, tid) = self.target;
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
            .with_object_id("TARG", tc, tt, tid)
            .with_u32("TYPE", self.message_type)
    }
}

/// `Blaze::Messaging::SendMessageResponse` (`0x000F:1` response: `MGID: u32`, `MIDS: list<u32>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SendMessageResponse {
    pub message_id: u32,
    pub message_ids: Vec<u32>,
}

impl SendMessageResponse {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            message_id: fields.get_u32("MGID").unwrap_or(0),
            message_ids: fields
                .get_i64_list("MIDS")
                .into_iter()
                .map(|v| v as u32)
                .collect(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("MGID", self.message_id)
            .with_u32_list("MIDS", self.message_ids.iter().copied())
    }
}

/// Build `Blaze::Messaging::SendMessageResponse` (`MGID: u32`, `MIDS: list<u32>`).
pub fn build_send_message_response(message_id: u32, message_ids: &[u32]) -> TdfStruct {
    SendMessageResponse {
        message_id,
        message_ids: message_ids.to_vec(),
    }
    .encode_tdf()
}

/// `Blaze::Messaging::ServerMessage` (`0x000F:1` `NotifyMessage`: `FLAG`, `MGID`, `NAME[256]`, `PYLD`, `SRCE`, `TIME`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerMessage {
    pub flags: u32,
    pub message_id: u32,
    pub source_name: String,
    pub payload: ClientMessage,
    pub source: (u16, u16, i64),
    pub timestamp: u32,
}

impl ServerMessage {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            flags: fields.get_u32("FLAG").unwrap_or(0),
            message_id: fields.get_u32("MGID").unwrap_or(0),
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
            .with_u32("MGID", self.message_id)
            .with_str_capped("NAME", &self.source_name, 256)
            .with_struct("PYLD", self.payload.encode_tdf())
            .with_object_id("SRCE", sc, st, sid)
            .with_u32("TIME", self.timestamp)
    }
}

/// `Blaze::Messaging::FetchMessageRequest` (11 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchMessageRequest {
    pub flags: u32,
    pub message_id: u32,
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
            message_id: fields.get_u32("MGID").unwrap_or(0),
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
            .with_u32("MGID", self.message_id)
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

/// Build `Blaze::Messaging::FetchMessageResponse` / `PurgeMessageResponse` (`MCNT: u32`).
pub fn build_message_count_response(count: u32) -> TdfStruct {
    TdfStruct::new().with_u32("MCNT", count)
}

/// `Blaze::Messaging::PurgeMessageRequest` (6 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurgeMessageRequest {
    pub flags: u32,
    pub message_id: u32,
    pub status_mask: u32,
    pub source: (u16, u16, i64),
    pub status: u32,
    pub message_type: u32,
}

impl PurgeMessageRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            flags: fields.get_u32("FLAG").unwrap_or(0),
            message_id: fields.get_u32("MGID").unwrap_or(0),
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
            .with_u32("MGID", self.message_id)
            .with_u32("SMSK", self.status_mask)
            .with_object_id("SRCE", sc, st, sid)
            .with_u32("STAT", self.status)
            .with_u32("TYPE", self.message_type)
    }
}
