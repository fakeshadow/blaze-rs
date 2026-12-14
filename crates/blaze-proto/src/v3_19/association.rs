//! Blaze 3.19 `AssociationLists` (`0x0019`) command IDs, notification ID, error codes, and TDF codecs.

use crate::heat2::{TdfStruct, TdfValue, WireType};

use super::ClientPlatformType;

pub use crate::v3_common::association::{
    ALL_ASSOC_COMMANDS, ALL_ASSOC_ERRORS, ALL_ASSOC_NOTIFICATIONS, CMD_ADD_USERS_TO_LIST,
    CMD_CLEAR_LISTS, CMD_GET_CONFIG_LISTS_INFO, CMD_GET_LIST_FOR_USER, CMD_GET_LISTS,
    CMD_REMOVE_USERS_FROM_LIST, CMD_SET_USERS_TO_LIST, CMD_SUBSCRIBE_TO_LISTS,
    CMD_UNSUBSCRIBE_FROM_LISTS, ERR_ASSOC_CANNOT_INCLUDE_SELF, ERR_ASSOC_DUPLICATE_USER_FOUND,
    ERR_ASSOC_INVALID_LIST_NAME, ERR_ASSOC_INVALID_USER, ERR_ASSOC_LIST_ALREADY_SUBSCRIBED,
    ERR_ASSOC_LIST_DB_ERROR, ERR_ASSOC_LIST_IS_EMPTY, ERR_ASSOC_LIST_IS_FULL_OR_TOO_MANY_USERS,
    ERR_ASSOC_LIST_NOT_FOUND, ERR_ASSOC_LIST_NOT_SUBSCRIBED, ERR_ASSOC_MEMBER_ALREADY_IN_THE_LIST,
    ERR_ASSOC_MEMBER_NOT_FOUND_IN_THE_LIST, ERR_ASSOC_MUTUAL_ACTION_NOT_SUPPORTED,
    ERR_ASSOC_NON_MUTUAL_ACTION_NOT_SUPPORTED, ERR_ASSOC_PAIRED_LIST_IS_FULL_OR_TOO_MANY_USERS,
    ERR_ASSOC_PAIRED_LIST_MODIFICATION_NOT_SUPPORTED, ERR_ASSOC_USER_NOT_FOUND, GetListsRequest,
    ListIdentification, ListInfo, NOTIF_UPDATE_LIST_MEMBERSHIP, assoc_command_name,
    assoc_error_name, assoc_notification_name, assoc_notification_tdf_name,
};

/// 5-field Blaze 3.19 `Blaze::Association::ListMemberId`:
/// `BLID: i64`, `EXBB: blob`, `PLAT: i32` ([`ClientPlatformType`]), `PNAM[256]`, `XREF: u64`.
///
/// Note: Blaze 3.19 adds `EXBB` and replaces Blaze 3.15's `XTYP` with `PLAT`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMemberId {
    pub blaze_id: i64,
    pub external_blob: Vec<u8>,
    pub platform: i32,
    pub persona_name: String,
    pub external_id: u64,
}

impl ListMemberId {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("BLID").unwrap_or(0),
            external_blob: fields.get_blob("EXBB").unwrap_or(&[]).to_vec(),
            platform: fields
                .get_i32("PLAT")
                .unwrap_or(ClientPlatformType::Invalid.as_i32()),
            persona_name: fields.get_str("PNAM").unwrap_or("").to_owned(),
            external_id: fields.get_u64("XREF").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("BLID", self.blaze_id)
            .with_blob("EXBB", self.external_blob.clone())
            .with_i32("PLAT", self.platform)
            .with_str_capped("PNAM", &self.persona_name, 256)
            .with_u64("XREF", self.external_id)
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

/// 6-field Blaze 3.19 `Blaze::Association::UpdateListMembersRequest`:
/// `BID: i64`, `BIDL`, `LID`, `MUTA`, `VALA` (def `true`), `VALD` (def `true`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateListMembersRequest {
    pub owner_blaze_id: i64,
    pub member_ids: Vec<ListMemberId>,
    pub list_id: ListIdentification,
    pub mutual_action: bool,
    pub validate_add: bool,
    pub validate_delete: bool,
}

impl Default for UpdateListMembersRequest {
    fn default() -> Self {
        Self {
            owner_blaze_id: 0,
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
            owner_blaze_id: fields.get_i64("BID").unwrap_or(0),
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
            .with_i64("BID", self.owner_blaze_id)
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

/// Build `0x0019:1` `NotifyUpdateListMembership` (`Blaze::Association::UpdateListWithMembersRequest`:
/// `BIDL`, `LID`).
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
