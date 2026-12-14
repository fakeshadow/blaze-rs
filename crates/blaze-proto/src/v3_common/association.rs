//! Blaze 3.15 `AssociationLists` (`0x0019`) command IDs, notification ID, error codes, and TDF codecs.

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const CMD_ADD_USERS_TO_LIST: u16 = 1;
pub const CMD_REMOVE_USERS_FROM_LIST: u16 = 2;
pub const CMD_CLEAR_LISTS: u16 = 3;
pub const CMD_SET_USERS_TO_LIST: u16 = 4;
pub const CMD_GET_LIST_FOR_USER: u16 = 5;
pub const CMD_GET_LISTS: u16 = 6;
pub const CMD_SUBSCRIBE_TO_LISTS: u16 = 7;
pub const CMD_UNSUBSCRIBE_FROM_LISTS: u16 = 8;
pub const CMD_GET_CONFIG_LISTS_INFO: u16 = 9;

/// All 9 standard Blaze 3.15 `AssociationLists` (`0x0019`) RPC command IDs.
pub const ALL_ASSOC_COMMANDS: [u16; 9] = [
    CMD_ADD_USERS_TO_LIST,
    CMD_REMOVE_USERS_FROM_LIST,
    CMD_CLEAR_LISTS,
    CMD_SET_USERS_TO_LIST,
    CMD_GET_LIST_FOR_USER,
    CMD_GET_LISTS,
    CMD_SUBSCRIBE_TO_LISTS,
    CMD_UNSUBSCRIBE_FROM_LISTS,
    CMD_GET_CONFIG_LISTS_INFO,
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
        _ => "unknownAssociationListsCommand",
    }
}

pub const NOTIF_UPDATE_LIST_MEMBERSHIP: u16 = 1;

/// All 1 Blaze 3.15 `AssociationLists` (`0x0019`) async notification IDs.
pub const ALL_ASSOC_NOTIFICATIONS: [u16; 1] = [NOTIF_UPDATE_LIST_MEMBERSHIP];

pub fn assoc_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_UPDATE_LIST_MEMBERSHIP => "NotifyUpdateListMembership",
        _ => "UnknownAssociationListsNotification",
    }
}

pub fn assoc_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_UPDATE_LIST_MEMBERSHIP => "Blaze::Association::UpdateListWithMembersRequest",
        _ => "UnknownAssociationListsNotificationTdf",
    }
}

pub const ERR_ASSOC_USER_NOT_FOUND: u16 = 0x0001;
pub const ERR_ASSOC_DUPLICATE_USER_FOUND: u16 = 0x0002;
pub const ERR_ASSOC_CANNOT_INCLUDE_SELF: u16 = 0x0003;
pub const ERR_ASSOC_INVALID_USER: u16 = 0x0004;
pub const ERR_ASSOC_MEMBER_ALREADY_IN_THE_LIST: u16 = 0x0005;
pub const ERR_ASSOC_MEMBER_NOT_FOUND_IN_THE_LIST: u16 = 0x0006;
pub const ERR_ASSOC_LIST_ALREADY_SUBSCRIBED: u16 = 0x0007;
pub const ERR_ASSOC_LIST_NOT_SUBSCRIBED: u16 = 0x0008;
pub const ERR_ASSOC_INVALID_LIST_NAME: u16 = 0x0009;
pub const ERR_ASSOC_LIST_NOT_FOUND: u16 = 0x000A;
pub const ERR_ASSOC_LIST_IS_FULL_OR_TOO_MANY_USERS: u16 = 0x000B;
pub const ERR_ASSOC_LIST_IS_EMPTY: u16 = 0x000C;
pub const ERR_ASSOC_LIST_DB_ERROR: u16 = 0x000D;
pub const ERR_ASSOC_MUTUAL_ACTION_NOT_SUPPORTED: u16 = 0x000E;
pub const ERR_ASSOC_NON_MUTUAL_ACTION_NOT_SUPPORTED: u16 = 0x000F;
pub const ERR_ASSOC_PAIRED_LIST_MODIFICATION_NOT_SUPPORTED: u16 = 0x0010;
pub const ERR_ASSOC_PAIRED_LIST_IS_FULL_OR_TOO_MANY_USERS: u16 = 0x0011;

/// All 17 Blaze 3.15 `AssociationLists` (`0x0019`) component error codes.
pub const ALL_ASSOC_ERRORS: [u16; 17] = [
    ERR_ASSOC_USER_NOT_FOUND,
    ERR_ASSOC_DUPLICATE_USER_FOUND,
    ERR_ASSOC_CANNOT_INCLUDE_SELF,
    ERR_ASSOC_INVALID_USER,
    ERR_ASSOC_MEMBER_ALREADY_IN_THE_LIST,
    ERR_ASSOC_MEMBER_NOT_FOUND_IN_THE_LIST,
    ERR_ASSOC_LIST_ALREADY_SUBSCRIBED,
    ERR_ASSOC_LIST_NOT_SUBSCRIBED,
    ERR_ASSOC_INVALID_LIST_NAME,
    ERR_ASSOC_LIST_NOT_FOUND,
    ERR_ASSOC_LIST_IS_FULL_OR_TOO_MANY_USERS,
    ERR_ASSOC_LIST_IS_EMPTY,
    ERR_ASSOC_LIST_DB_ERROR,
    ERR_ASSOC_MUTUAL_ACTION_NOT_SUPPORTED,
    ERR_ASSOC_NON_MUTUAL_ACTION_NOT_SUPPORTED,
    ERR_ASSOC_PAIRED_LIST_MODIFICATION_NOT_SUPPORTED,
    ERR_ASSOC_PAIRED_LIST_IS_FULL_OR_TOO_MANY_USERS,
];

pub fn assoc_error_name(err: u16) -> &'static str {
    match err {
        ERR_ASSOC_USER_NOT_FOUND => "ASSOCIATIONLIST_ERR_USER_NOT_FOUND",
        ERR_ASSOC_DUPLICATE_USER_FOUND => "ASSOCIATIONLIST_ERR_DUPLICATE_USER_FOUND",
        ERR_ASSOC_CANNOT_INCLUDE_SELF => "ASSOCIATIONLIST_ERR_CANNOT_INCLUDE_SELF",
        ERR_ASSOC_INVALID_USER => "ASSOCIATIONLIST_ERR_INVALID_USER",
        ERR_ASSOC_MEMBER_ALREADY_IN_THE_LIST => "ASSOCIATIONLIST_ERR_MEMBER_ALREADY_IN_THE_LIST",
        ERR_ASSOC_MEMBER_NOT_FOUND_IN_THE_LIST => {
            "ASSOCIATIONLIST_ERR_MEMBER_NOT_FOUND_IN_THE_LIST"
        }
        ERR_ASSOC_LIST_ALREADY_SUBSCRIBED => "ASSOCIATIONLIST_ERR_LIST_ALREADY_SUBSCRIBED",
        ERR_ASSOC_LIST_NOT_SUBSCRIBED => "ASSOCIATIONLIST_ERR_LIST_NOT_SUBSCRIBED",
        ERR_ASSOC_INVALID_LIST_NAME => "ASSOCIATIONLIST_ERR_INVALID_LIST_NAME",
        ERR_ASSOC_LIST_NOT_FOUND => "ASSOCIATIONLIST_ERR_LIST_NOT_FOUND",
        ERR_ASSOC_LIST_IS_FULL_OR_TOO_MANY_USERS => {
            "ASSOCIATIONLIST_ERR_LIST_IS_FULL_OR_TOO_MANY_USERS"
        }
        ERR_ASSOC_LIST_IS_EMPTY => "ASSOCIATIONLIST_ERR_LIST_IS_EMPTY",
        ERR_ASSOC_LIST_DB_ERROR => "ASSOCIATIONLIST_ERR_LIST_DB_ERROR",
        ERR_ASSOC_MUTUAL_ACTION_NOT_SUPPORTED => "ASSOCIATIONLIST_ERR_MUTUAL_ACTION_NOT_SUPPORTED",
        ERR_ASSOC_NON_MUTUAL_ACTION_NOT_SUPPORTED => {
            "ASSOCIATIONLIST_ERR_NON_MUTUAL_ACTION_NOT_SUPPORTED"
        }
        ERR_ASSOC_PAIRED_LIST_MODIFICATION_NOT_SUPPORTED => {
            "ASSOCIATIONLIST_ERR_PAIRED_LIST_MODIFICATION_NOT_SUPPORTED"
        }
        ERR_ASSOC_PAIRED_LIST_IS_FULL_OR_TOO_MANY_USERS => {
            "ASSOCIATIONLIST_ERR_PAIRED_LIST_IS_FULL_OR_TOO_MANY_USERS"
        }
        _ => "ASSOCIATIONLIST_ERR_UNKNOWN",
    }
}

/// `Blaze::Association::ListIdentification` (`LNM[32]`, `TYPE: u32`).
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

/// `Blaze::Association::ListMemberId` (`BLID: i64`, `PNAM[256]`, `XREF: u64`, `XTYP: i32`).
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

/// `Blaze::Association::ListMemberInfo` (`LMID`, `TIME: i64`).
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

/// `Blaze::Association::ListMemberInfoUpdate` (`LMID`, `LUPT: i32` default `1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListMemberInfoUpdate {
    pub member_id: ListMemberId,
    pub update_type: i32,
}

impl Default for ListMemberInfoUpdate {
    fn default() -> Self {
        Self {
            member_id: ListMemberId::default(),
            update_type: 1,
        }
    }
}

impl ListMemberInfoUpdate {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            member_id: fields
                .get_struct("LMID")
                .map(ListMemberId::parse)
                .unwrap_or_default(),
            update_type: fields.get_i32("LUPT").unwrap_or(1),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("LMID", self.member_id.encode_tdf())
            .with_i32("LUPT", self.update_type)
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

/// `Blaze::Association::GetListsRequest` (`ALST`, `MXRC` def `u32::MAX`, `OFRC`).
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

/// `Blaze::Association::UpdateListMembersRequest` (`BIDL`, `LID`, `MUTA`, `VALA` def `true`, `VALD` def `true`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateListMembersRequest {
    pub member_ids: Vec<ListMemberId>,
    pub list_id: ListIdentification,
    pub mutual_action: bool,
    pub validate_add: bool,
    pub validate_delete: bool,
}

impl Default for UpdateListMembersRequest {
    fn default() -> Self {
        Self {
            member_ids: Vec::new(),
            list_id: ListIdentification::default(),
            mutual_action: false,
            validate_add: true,
            validate_delete: true,
        }
    }
}

impl UpdateListMembersRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let member_ids = fields
            .get_list("BIDL")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(ListMemberId::parse)
            .collect();
        Self {
            member_ids,
            list_id: fields
                .get_struct("LID")
                .map(ListIdentification::parse)
                .unwrap_or_default(),
            mutual_action: fields.get_bool("MUTA").unwrap_or(false),
            validate_add: fields.get_bool("VALA").unwrap_or(true),
            validate_delete: fields.get_bool("VALD").unwrap_or(true),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_list(
                "BIDL",
                WireType::Struct,
                self.member_ids
                    .iter()
                    .map(|m| TdfValue::Struct(m.encode_tdf()))
                    .collect(),
            )
            .with_struct("LID", self.list_id.encode_tdf())
            .with_bool("MUTA", self.mutual_action)
            .with_bool("VALA", self.validate_add)
            .with_bool("VALD", self.validate_delete)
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

/// Build `0x0019:1` `NotifyUpdateListMembership` (`Blaze::Association::UpdateListWithMembersRequest`: `BIDL`, `LID`).
pub fn build_notify_update_list_membership(
    list_id: &ListIdentification,
    updates: &[ListMemberInfoUpdate],
) -> TdfStruct {
    TdfStruct::new()
        .with_list(
            "BIDL",
            WireType::Struct,
            updates
                .iter()
                .map(|u| TdfValue::Struct(u.encode_tdf()))
                .collect(),
        )
        .with_struct("LID", list_id.encode_tdf())
}
