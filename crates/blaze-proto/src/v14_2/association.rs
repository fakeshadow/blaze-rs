//! Blaze 14.2 `AssociationLists` (`0x0019`) command IDs, notification IDs, and TDF codecs.
//!
//! Covers all 11 standard Blaze 14.2 `AssociationLists` commands and `NotifyUpdateListMembership`
//! (both legacy `1` and Blaze 14.2 wire ID `100` / `0x0064`).

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const COMP_ASSOC_LISTS: u16 = 0x0019;

pub const CMD_ADD_USERS_TO_LIST: u16 = 1;
pub const CMD_REMOVE_USERS_FROM_LIST: u16 = 2;
pub const CMD_CLEAR_LISTS: u16 = 3;
pub const CMD_SET_USERS_TO_LIST: u16 = 4;
pub const CMD_GET_LIST_FOR_USER: u16 = 5;
pub const CMD_GET_LISTS: u16 = 6;
pub const CMD_SUBSCRIBE_TO_LISTS: u16 = 7;
pub const CMD_UNSUBSCRIBE_FROM_LISTS: u16 = 8;
pub const CMD_GET_CONFIG_LISTS_INFO: u16 = 9;
pub const CMD_GET_MEMBER_HASH: u16 = 10;
pub const CMD_SET_USERS_ATTRIBUTES_IN_LIST: u16 = 13;

/// All 11 standard Blaze 14.2 `AssociationLists` (`0x0019`) command IDs.
pub const ALL_ASSOC_COMMANDS: [u16; 11] = [
    CMD_ADD_USERS_TO_LIST,
    CMD_REMOVE_USERS_FROM_LIST,
    CMD_CLEAR_LISTS,
    CMD_SET_USERS_TO_LIST,
    CMD_GET_LIST_FOR_USER,
    CMD_GET_LISTS,
    CMD_SUBSCRIBE_TO_LISTS,
    CMD_UNSUBSCRIBE_FROM_LISTS,
    CMD_GET_CONFIG_LISTS_INFO,
    CMD_GET_MEMBER_HASH,
    CMD_SET_USERS_ATTRIBUTES_IN_LIST,
];

pub fn assoc_command_name(id: u16) -> &'static str {
    match id {
        CMD_ADD_USERS_TO_LIST => "addUsersToList",
        CMD_REMOVE_USERS_FROM_LIST => "removeUsersFromList",
        CMD_CLEAR_LISTS => "clearLists",
        CMD_SET_USERS_TO_LIST => "setUsersToList",
        CMD_GET_LIST_FOR_USER => "getListForUser",
        CMD_GET_LISTS => "getLists",
        CMD_SUBSCRIBE_TO_LISTS => "subscribeToLists",
        CMD_UNSUBSCRIBE_FROM_LISTS => "unsubscribeFromLists",
        CMD_GET_CONFIG_LISTS_INFO => "getConfigListsInfo",
        CMD_GET_MEMBER_HASH => "getMemberHash",
        CMD_SET_USERS_ATTRIBUTES_IN_LIST => "setUsersAttributesInList",
        _ => "unknownAssociationListsCommand",
    }
}

/// Legacy `NotifyUpdateListMembership` ID (`1`, Blaze 3.x compatibility).
pub const NOTIF_UPDATE_LIST_MEMBERSHIP: u16 = 1;
/// Blaze 14.2 wire notification ID (`0x0064` = `100`) for `NotifyUpdateListMembership`.
pub const NOTIF_UPDATE_LIST_MEMBERSHIP_V14: u16 = 100;

/// Legacy 1-element notification list preserved for backwards compatibility.
pub const ALL_ASSOC_NOTIFICATIONS: [u16; 1] = [NOTIF_UPDATE_LIST_MEMBERSHIP];

pub fn assoc_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_UPDATE_LIST_MEMBERSHIP | NOTIF_UPDATE_LIST_MEMBERSHIP_V14 => {
            "NotifyUpdateListMembership"
        }
        _ => "UnknownAssociationListsNotification",
    }
}

/// `Blaze::Association::ListIdentification` (`LNM`, `TYPE`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListIdentification {
    pub list_name: String,
    pub list_type: u32,
}

impl ListIdentification {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            list_name: fields.get_str("LNM").unwrap_or("").to_owned(),
            list_type: fields.get_u32("TYPE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("LNM", &self.list_name, 32)
            .with_u32("TYPE", self.list_type)
    }
}

/// `Blaze::Association::ListInfo` (`BOID`, `FLGS`, `LID`, `LMS`, `PRID`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListInfo {
    pub blaze_obj_id: (u16, u16, i64),
    pub flags: u32,
    pub id: ListIdentification,
    pub max_size: u32,
    pub pair_id: u32,
}

impl ListInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_obj_id: fields.get_object_id("BOID").unwrap_or((0, 0, 0)),
            flags: fields.get_u32("FLGS").unwrap_or(0),
            id: fields
                .get_struct("LID")
                .map(ListIdentification::parse)
                .unwrap_or_default(),
            max_size: fields.get_u32("LMS").unwrap_or(0),
            pair_id: fields.get_u32("PRID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (c, t, id) = self.blaze_obj_id;
        TdfStruct::new()
            .with_object_id("BOID", c, t, id)
            .with_u32("FLGS", self.flags)
            .with_struct("LID", self.id.encode_tdf())
            .with_u32("LMS", self.max_size)
            .with_u32("PRID", self.pair_id)
    }
}

/// `Blaze::Association::ListMemberId` (`BLID`, `PNAM`, `XREF`, `XTYP`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMemberId {
    pub blaze_id: i64,
    pub persona_name: String,
    pub external_id: u64,
    pub external_type: i32,
}

impl ListMemberId {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BLID").unwrap_or(0),
            persona_name: fields.get_str("PNAM").unwrap_or("").to_owned(),
            external_id: fields.get_u64("XREF").unwrap_or(0),
            external_type: fields.get_i32("XTYP").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("BLID", self.blaze_id)
            .with_str_capped("PNAM", &self.persona_name, 256)
            .with_u64("XREF", self.external_id)
            .with_i32("XTYP", self.external_type)
    }
}

/// `Blaze::Association::ListMemberInfo` (`LMID`, `TIME`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMemberInfo {
    pub member_id: ListMemberId,
    pub time_added: i64,
}

impl ListMemberInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            member_id: fields
                .get_struct("LMID")
                .map(ListMemberId::parse)
                .unwrap_or_default(),
            time_added: fields.get_i64("TIME").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("LMID", self.member_id.encode_tdf())
            .with_i64("TIME", self.time_added)
    }
}

/// `Blaze::Association::ListMembers` (`INFO`, `MEML`, `OFRC`, `TOCT`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMembers {
    pub info: ListInfo,
    pub members: Vec<ListMemberInfo>,
    pub offset: u32,
    pub total_count: u32,
}

impl ListMembers {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("INFO", self.info.encode_tdf())
            .with_list(
                "MEML",
                WireType::Struct,
                self.members
                    .iter()
                    .map(|m| TdfValue::Struct(m.encode_tdf()))
                    .collect(),
            )
            .with_u32("OFRC", self.offset)
            .with_u32("TOCT", self.total_count)
    }
}

/// Build `Blaze::Association::Lists` (`LMAP: list<ListMembers>`).
pub fn build_lists_response(lists: &[ListMembers]) -> TdfStruct {
    TdfStruct::new().with_list(
        "LMAP",
        WireType::Struct,
        lists
            .iter()
            .map(|l| TdfValue::Struct(l.encode_tdf()))
            .collect(),
    )
}

/// `Blaze::Association::GetListsRequest` (`ALST`, `MXRC`, `OFRC`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetListsRequest {
    pub list_ids: Vec<ListIdentification>,
    pub max_result_count: u32,
    pub offset: u32,
}

impl Default for GetListsRequest {
    fn default() -> Self {
        Self {
            list_ids: Vec::new(),
            max_result_count: u32::MAX,
            offset: 0,
        }
    }
}

impl GetListsRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let list_ids = fields
            .get_list("ALST")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(ListIdentification::parse)
            .collect();
        Self {
            list_ids,
            max_result_count: fields.get_u32("MXRC").unwrap_or(u32::MAX),
            offset: fields.get_u32("OFRC").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_list(
                "ALST",
                WireType::Struct,
                self.list_ids
                    .iter()
                    .map(|id| TdfValue::Struct(id.encode_tdf()))
                    .collect(),
            )
            .with_u32("MXRC", self.max_result_count)
            .with_u32("OFRC", self.offset)
    }
}

/// Build `Blaze::Association::UpdateListMembersResponse` (`LMID`, `REM`).
pub fn build_update_list_members_response(
    updated_members: &[ListMemberInfo],
    removed_members: &[ListMemberId],
) -> TdfStruct {
    TdfStruct::new()
        .with_list(
            "LMID",
            WireType::Struct,
            updated_members
                .iter()
                .map(|m| TdfValue::Struct(m.encode_tdf()))
                .collect(),
        )
        .with_list(
            "REM",
            WireType::Struct,
            removed_members
                .iter()
                .map(|m| TdfValue::Struct(m.encode_tdf()))
                .collect(),
        )
}
