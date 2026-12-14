//! Blaze 14.2 `Messaging` (`0x000F`) command IDs, notification ID, and TDF codecs.
//!
//! Covers all 6 standard Blaze 14.2 `Messaging` commands and `1 = NotifyMessage`.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const COMP_MESSAGING: u16 = 0x000f;

pub const CMD_SEND_MESSAGE: u16 = 1;
pub const CMD_FETCH_MESSAGES: u16 = 2;
pub const CMD_PURGE_MESSAGES: u16 = 3;
pub const CMD_TOUCH_MESSAGES: u16 = 4;
pub const CMD_GET_MESSAGES: u16 = 5;
pub const CMD_SEND_GLOBAL_MESSAGE: u16 = 7;

/// All 6 standard Blaze 14.2 `Messaging` (`0x000F`) command IDs.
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

pub const NOTIF_MESSAGE: u16 = 1;

/// All 1 Blaze 14.2 `Messaging` (`0x000F`) async notification IDs.
pub const ALL_MSG_NOTIFICATIONS: [u16; 1] = [NOTIF_MESSAGE];

pub fn msg_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_MESSAGE => "NotifyMessage",
        _ => "UnknownMessagingNotification",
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

/// `Blaze::Messaging::ServerMessage` (`0x000F:1` `NotifyMessage`).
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

/// Build `Blaze::Messaging::FetchMessageResponse` / `PurgeMessageResponse` (`MCNT: u32`).
pub fn build_message_count_response(count: u32) -> TdfStruct {
    TdfStruct::new().with_u32("MCNT", count)
}
