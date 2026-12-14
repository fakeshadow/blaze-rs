//! Blaze 3.15 `Locker` (`0x0014`) command IDs, error codes, request parsers, and TDF builders.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

pub const CMD_CREATE_CONTENT: u16 = 1;
pub const CMD_CREATE_SUB_CONTENT: u16 = 2;
pub const CMD_CONFIRM_UPLOAD: u16 = 3;
pub const CMD_UPDATE_CONTENT_INFO: u16 = 4;
pub const CMD_DELETE_CONTENT: u16 = 5;
pub const CMD_COPY_CONTENT_REFERENCE: u16 = 6;
pub const CMD_BOOKMARK_CONTENT_REFERENCE: u16 = 7;
pub const CMD_GET_CONTENT_INFO: u16 = 8;
pub const CMD_LIST_CONTENT: u16 = 9;
pub const CMD_GET_TOP_N: u16 = 10;
pub const CMD_GET_LEADERBOARD_VIEW: u16 = 11;
pub const CMD_UPDATE_RATING: u16 = 12;
pub const CMD_INCREMENT_USE_COUNT: u16 = 13;
pub const CMD_SET_OWNER_GROUP: u16 = 14;
pub const CMD_REMOVE_OWNER_GROUP: u16 = 15;
pub const CMD_LIST_CONTENT_FOR_USERS: u16 = 16;
pub const CMD_WIPE_CONTENT: u16 = 17;
pub const CMD_GET_CATEGORY_LIST: u16 = 18;
pub const CMD_GET_LEADERBOARD_LIST: u16 = 19;

/// All 19 standard Blaze 3.15 `Locker` (`0x0014`) RPC command IDs.
pub const ALL_LOCKER_COMMANDS: [u16; 19] = [
    CMD_CREATE_CONTENT,
    CMD_CREATE_SUB_CONTENT,
    CMD_CONFIRM_UPLOAD,
    CMD_UPDATE_CONTENT_INFO,
    CMD_DELETE_CONTENT,
    CMD_COPY_CONTENT_REFERENCE,
    CMD_BOOKMARK_CONTENT_REFERENCE,
    CMD_GET_CONTENT_INFO,
    CMD_LIST_CONTENT,
    CMD_GET_TOP_N,
    CMD_GET_LEADERBOARD_VIEW,
    CMD_UPDATE_RATING,
    CMD_INCREMENT_USE_COUNT,
    CMD_SET_OWNER_GROUP,
    CMD_REMOVE_OWNER_GROUP,
    CMD_LIST_CONTENT_FOR_USERS,
    CMD_WIPE_CONTENT,
    CMD_GET_CATEGORY_LIST,
    CMD_GET_LEADERBOARD_LIST,
];

pub fn locker_command_name(id: u16) -> &'static str {
    match id {
        CMD_CREATE_CONTENT => "createContent",
        CMD_CREATE_SUB_CONTENT => "createSubContent",
        CMD_CONFIRM_UPLOAD => "confirmUpload",
        CMD_UPDATE_CONTENT_INFO => "updateContentInfo",
        CMD_DELETE_CONTENT => "deleteContent",
        CMD_COPY_CONTENT_REFERENCE => "copyContentReference",
        CMD_BOOKMARK_CONTENT_REFERENCE => "bookmarkContentReference",
        CMD_GET_CONTENT_INFO => "getContentInfo",
        CMD_LIST_CONTENT => "ListContent",
        CMD_GET_TOP_N => "getTopN",
        CMD_GET_LEADERBOARD_VIEW => "getLeaderboardView",
        CMD_UPDATE_RATING => "updateRating",
        CMD_INCREMENT_USE_COUNT => "incrementUseCount",
        CMD_SET_OWNER_GROUP => "setOwnerGroup",
        CMD_REMOVE_OWNER_GROUP => "removeOwnerGroup",
        CMD_LIST_CONTENT_FOR_USERS => "listContentForUsers",
        CMD_WIPE_CONTENT => "WipeContent",
        CMD_GET_CATEGORY_LIST => "getCategoryList",
        CMD_GET_LEADERBOARD_LIST => "getLeaderboardList",
        _ => "unknownLockerCommand",
    }
}

pub const ERR_LOCKER_INVALID_LEADERBOARD_VIEW: u16 = 0x0002;
pub const ERR_LOCKER_INVALID_CONTENT_ID: u16 = 0x0003;
pub const ERR_LOCKER_ATTR_NOT_FOUND: u16 = 0x0005;
pub const ERR_LOCKER_INVALID_LOCKER_TYPE: u16 = 0x0006;
pub const ERR_LOCKER_INVALID_PERMISSION_TYPE: u16 = 0x0008;
pub const ERR_LOCKER_NOT_AUTHORIZED: u16 = 0x0009;
pub const ERR_LOCKER_MAX_ITEMS_REACHED: u16 = 0x000A;
pub const ERR_LOCKER_MAX_SIZE: u16 = 0x000B;
pub const ERR_LOCKER_INVALID_ENTITY_ID: u16 = 0x000C;
pub const ERR_LOCKER_INVALID_GROUP_ID: u16 = 0x000D;
pub const ERR_LOCKER_NON_SEARCHABLE_ATTR: u16 = 0x000F;
pub const ERR_LOCKER_NOT_ACTIVE: u16 = 0x0011;
pub const ERR_LOCKER_CONTENT_NOT_FOUND: u16 = 0x0012;
pub const ERR_LOCKER_INVALID_LEADERBOARD_TYPE: u16 = 0x0013;
pub const ERR_LOCKER_INVALID_REFERENCE: u16 = 0x0016;
pub const ERR_LOCKER_SUBCONTENT_ALREADY_EXISTS: u16 = 0x0017;
pub const ERR_LOCKER_ACTION_NOT_ALLOWED: u16 = 0x0018;
pub const ERR_LOCKER_INVALID_REFERENCE_TYPE: u16 = 0x0019;
pub const ERR_LOCKER_INVALID_ATTRIBUTE_NAME: u16 = 0x001A;
pub const ERR_LOCKER_ATTRIBUTE_VALUE_NOT_MATCH_WITH_TYPE: u16 = 0x001B;
pub const ERR_LOCKER_NO_OWNER_GROUP: u16 = 0x001C;
pub const ERR_LOCKER_INVALID_OWNER_GROUP: u16 = 0x001D;
pub const ERR_LOCKER_INVALID_ENTITY_AND_GROUP_ID: u16 = 0x001E;
pub const ERR_LOCKER_LEADERBOARD_NOT_SUPPORTED: u16 = 0x001F;
pub const ERR_LOCKER_TOO_MANY_SUBCONTENT_ITEMS: u16 = 0x0020;
pub const ERR_LOCKER_CONTENT_ALREADY_CONFIRMED: u16 = 0x0021;
pub const ERR_LOCKER_INVALID_SUBCONTENT_NAME: u16 = 0x0022;
pub const ERR_LOCKER_INVALID_ENTITY_LIST_AND_GROUP_ID_AND_OBJECT_ID: u16 = 0x0023;

/// All 28 Blaze 3.15 `Locker` (`0x0014`) component error codes.
pub const ALL_LOCKER_ERRORS: [u16; 28] = [
    ERR_LOCKER_INVALID_LEADERBOARD_VIEW,
    ERR_LOCKER_INVALID_CONTENT_ID,
    ERR_LOCKER_ATTR_NOT_FOUND,
    ERR_LOCKER_INVALID_LOCKER_TYPE,
    ERR_LOCKER_INVALID_PERMISSION_TYPE,
    ERR_LOCKER_NOT_AUTHORIZED,
    ERR_LOCKER_MAX_ITEMS_REACHED,
    ERR_LOCKER_MAX_SIZE,
    ERR_LOCKER_INVALID_ENTITY_ID,
    ERR_LOCKER_INVALID_GROUP_ID,
    ERR_LOCKER_NON_SEARCHABLE_ATTR,
    ERR_LOCKER_NOT_ACTIVE,
    ERR_LOCKER_CONTENT_NOT_FOUND,
    ERR_LOCKER_INVALID_LEADERBOARD_TYPE,
    ERR_LOCKER_INVALID_REFERENCE,
    ERR_LOCKER_SUBCONTENT_ALREADY_EXISTS,
    ERR_LOCKER_ACTION_NOT_ALLOWED,
    ERR_LOCKER_INVALID_REFERENCE_TYPE,
    ERR_LOCKER_INVALID_ATTRIBUTE_NAME,
    ERR_LOCKER_ATTRIBUTE_VALUE_NOT_MATCH_WITH_TYPE,
    ERR_LOCKER_NO_OWNER_GROUP,
    ERR_LOCKER_INVALID_OWNER_GROUP,
    ERR_LOCKER_INVALID_ENTITY_AND_GROUP_ID,
    ERR_LOCKER_LEADERBOARD_NOT_SUPPORTED,
    ERR_LOCKER_TOO_MANY_SUBCONTENT_ITEMS,
    ERR_LOCKER_CONTENT_ALREADY_CONFIRMED,
    ERR_LOCKER_INVALID_SUBCONTENT_NAME,
    ERR_LOCKER_INVALID_ENTITY_LIST_AND_GROUP_ID_AND_OBJECT_ID,
];

pub fn locker_error_name(err: u16) -> &'static str {
    match err {
        ERR_LOCKER_INVALID_LEADERBOARD_VIEW => "LOCKER_ERR_INVALID_LEADERBOARD_VIEW",
        ERR_LOCKER_INVALID_CONTENT_ID => "LOCKER_ERR_INVALID_CONTENT_ID",
        ERR_LOCKER_ATTR_NOT_FOUND => "LOCKER_ERR_ATTR_NOT_FOUND",
        ERR_LOCKER_INVALID_LOCKER_TYPE => "LOCKER_ERR_INVALID_LOCKER_TYPE",
        ERR_LOCKER_INVALID_PERMISSION_TYPE => "LOCKER_ERR_INVALID_PERMISSION_TYPE",
        ERR_LOCKER_NOT_AUTHORIZED => "LOCKER_ERR_NOT_AUTHORIZED",
        ERR_LOCKER_MAX_ITEMS_REACHED => "LOCKER_ERR_MAX_ITEMS_REACHED",
        ERR_LOCKER_MAX_SIZE => "LOCKER_ERR_MAX_SIZE",
        ERR_LOCKER_INVALID_ENTITY_ID => "LOCKER_ERR_INVALID_ENTITY_ID",
        ERR_LOCKER_INVALID_GROUP_ID => "LOCKER_ERR_INVALID_GROUP_ID",
        ERR_LOCKER_NON_SEARCHABLE_ATTR => "LOCKER_ERR_NON_SEARCHABLE_ATTR",
        ERR_LOCKER_NOT_ACTIVE => "LOCKER_ERR_NOT_ACTIVE",
        ERR_LOCKER_CONTENT_NOT_FOUND => "LOCKER_ERR_CONTENT_NOT_FOUND",
        ERR_LOCKER_INVALID_LEADERBOARD_TYPE => "LOCKER_ERR_INVALID_LEADERBOARD_TYPE",
        ERR_LOCKER_INVALID_REFERENCE => "LOCKER_ERR_INVALID_REFERENCE",
        ERR_LOCKER_SUBCONTENT_ALREADY_EXISTS => "LOCKER_ERR_SUBCONTENT_ALREADY_EXISTS",
        ERR_LOCKER_ACTION_NOT_ALLOWED => "LOCKER_ERR_ACTION_NOT_ALLOWED",
        ERR_LOCKER_INVALID_REFERENCE_TYPE => "LOCKER_ERR_INVALID_REFERENCE_TYPE",
        ERR_LOCKER_INVALID_ATTRIBUTE_NAME => "LOCKER_ERR_INVALID_ATTRIBUTE_NAME",
        ERR_LOCKER_ATTRIBUTE_VALUE_NOT_MATCH_WITH_TYPE => {
            "LOCKER_ERR_ATTRIBUTE_VALUE_NOT_MATCH_WITH_TYPE"
        }
        ERR_LOCKER_NO_OWNER_GROUP => "LOCKER_ERR_NO_OWNER_GROUP",
        ERR_LOCKER_INVALID_OWNER_GROUP => "LOCKER_ERR_INVALID_OWNER_GROUP",
        ERR_LOCKER_INVALID_ENTITY_AND_GROUP_ID => "LOCKER_ERR_INVALID_ENTITY_AND_GROUP_ID",
        ERR_LOCKER_LEADERBOARD_NOT_SUPPORTED => "LOCKER_ERR_LEADERBOARD_NOT_SUPPORTED",
        ERR_LOCKER_TOO_MANY_SUBCONTENT_ITEMS => "LOCKER_ERR_TOO_MANY_SUBCONTENT_ITEMS",
        ERR_LOCKER_CONTENT_ALREADY_CONFIRMED => "LOCKER_ERR_CONTENT_ALREADY_CONFIRMED",
        ERR_LOCKER_INVALID_SUBCONTENT_NAME => "LOCKER_ERR_INVALID_SUBCONTENT_NAME",
        ERR_LOCKER_INVALID_ENTITY_LIST_AND_GROUP_ID_AND_OBJECT_ID => {
            "LOCKER_ERR_INVALID_ENTITY_LIST_AND_GROUP_ID_AND_OBJECT_ID"
        }
        _ => "LOCKER_ERR_UNKNOWN",
    }
}

/// Default `ContentInfo.URAT` (unrated sentinel `u32::MAX`).
pub const DEFAULT_UNRATED: u32 = u32::MAX;
/// Default `IncrementUseCountRequest.CID` / `UpdateRatingRequest.CID` unset sentinel (`-1`).
pub const DEFAULT_INVALID_CONTENT_ID: i32 = -1;

/// `Blaze::Locker::Attribute` (`NAME[32]`, `VALU[1024]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockerAttribute {
    pub name: String,
    pub value: String,
}

impl LockerAttribute {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
            value: fields.get_str("VALU").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("NAME", &self.name, 32)
            .with_str_capped("VALU", &self.value, 1024)
    }
}

/// `Blaze::Locker::Tag` (`TAG[32]`, `TGID: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockerTag {
    pub value: String,
    pub id: i32,
}

impl LockerTag {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            value: fields.get_str("TAG").unwrap_or("").to_owned(),
            id: fields.get_i32("TGID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("TAG", &self.value, 32)
            .with_i32("TGID", self.id)
    }
}

/// `Blaze::Locker::SubContentInfo` (`GURL[1024]`, `STTS: i32`, `UURL[1024]`, `XID[64]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubContentInfo {
    pub get_url: String,
    pub status: i32,
    pub upload_url: String,
    pub external_id: String,
}

impl SubContentInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            get_url: fields.get_str("GURL").unwrap_or("").to_owned(),
            status: fields.get_i32("STTS").unwrap_or(0),
            upload_url: fields.get_str("UURL").unwrap_or("").to_owned(),
            external_id: fields.get_str("XID").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("GURL", &self.get_url, 1024)
            .with_i32("STTS", self.status)
            .with_str_capped("UURL", &self.upload_url, 1024)
            .with_str_capped("XID", &self.external_id, 64)
    }
}

/// Complete 26-member `Blaze::Locker::ContentInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentInfo {
    pub attributes: Vec<LockerAttribute>,
    pub blaze_obj_id: (u16, u16, i64),
    pub content_category: String,
    pub create_date: i32,
    pub content_id: i32,
    pub context_id: i64,
    pub description: String,
    pub data_format: String,
    pub expire_date: i32,
    pub entity_id: i64,
    pub entity_name: String,
    pub group_id: (u16, u16, i64),
    pub get_url: String,
    pub name: String,
    pub permission: i32,
    pub rating: u32,
    pub rating_count: u32,
    pub size: i32,
    pub status: i32,
    pub sub_content: BTreeMap<String, SubContentInfo>,
    pub tags: Vec<LockerTag>,
    pub use_count: i32,
    pub update_date: i32,
    pub user_rating: u32,
    pub upload_url: String,
    pub external_id: String,
}

impl Default for ContentInfo {
    fn default() -> Self {
        Self {
            attributes: Vec::new(),
            blaze_obj_id: (0, 0, 0),
            content_category: String::new(),
            create_date: 0,
            content_id: 0,
            context_id: 0,
            description: String::new(),
            data_format: String::new(),
            expire_date: 0,
            entity_id: 0,
            entity_name: String::new(),
            group_id: (0, 0, 0),
            get_url: String::new(),
            name: String::new(),
            permission: 0,
            rating: 0,
            rating_count: 0,
            size: 0,
            status: 0,
            sub_content: BTreeMap::new(),
            tags: Vec::new(),
            use_count: 0,
            update_date: 0,
            user_rating: DEFAULT_UNRATED,
            upload_url: String::new(),
            external_id: String::new(),
        }
    }
}

impl ContentInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        let attributes = fields
            .get_list("ATTR")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(LockerAttribute::parse)
            .collect();
        let mut sub_content = BTreeMap::new();
        if let Some(entries) = fields.get_map("SUBL") {
            for (k, v) in entries {
                if let (Some(key), Some(sub)) = (k.as_str(), v.as_struct()) {
                    sub_content.insert(key.to_owned(), SubContentInfo::parse(sub));
                }
            }
        }
        let tags = fields
            .get_list("TAGS")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(LockerTag::parse)
            .collect();
        Self {
            attributes,
            blaze_obj_id: fields.get_object_id("BOID").unwrap_or((0, 0, 0)),
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            create_date: fields.get_i32("CDAT").unwrap_or(0),
            content_id: fields.get_i32("CID").unwrap_or(0),
            context_id: fields.get_i64("COID").unwrap_or(0),
            description: fields.get_str("DESC").unwrap_or("").to_owned(),
            data_format: fields.get_str("DFMT").unwrap_or("").to_owned(),
            expire_date: fields.get_i32("EDAT").unwrap_or(0),
            entity_id: fields.get_i64("EID").unwrap_or(0),
            entity_name: fields.get_str("ENAM").unwrap_or("").to_owned(),
            group_id: fields.get_object_id("GPID").unwrap_or((0, 0, 0)),
            get_url: fields.get_str("GURL").unwrap_or("").to_owned(),
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
            permission: fields.get_i32("PERM").unwrap_or(0),
            rating: fields.get_u32("RATE").unwrap_or(0),
            rating_count: fields.get_u32("RCNT").unwrap_or(0),
            size: fields.get_i32("SIZE").unwrap_or(0),
            status: fields.get_i32("STTS").unwrap_or(0),
            sub_content,
            tags,
            use_count: fields.get_i32("UCNT").unwrap_or(0),
            update_date: fields.get_i32("UDAT").unwrap_or(0),
            user_rating: fields.get_u32("URAT").unwrap_or(DEFAULT_UNRATED),
            upload_url: fields.get_str("UURL").unwrap_or("").to_owned(),
            external_id: fields.get_str("XID").unwrap_or("").to_owned(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (bc, bt, bid) = self.blaze_obj_id;
        let (gc, gt, gid) = self.group_id;
        TdfStruct::new()
            .with_list(
                "ATTR",
                WireType::Struct,
                self.attributes
                    .iter()
                    .map(|a| TdfValue::Struct(a.encode_tdf()))
                    .collect(),
            )
            .with_object_id("BOID", bc, bt, bid)
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i32("CDAT", self.create_date)
            .with_i32("CID", self.content_id)
            .with_i64("COID", self.context_id)
            .with_str_capped("DESC", &self.description, 100)
            .with_str_capped("DFMT", &self.data_format, 45)
            .with_i32("EDAT", self.expire_date)
            .with_i64("EID", self.entity_id)
            .with_str_capped("ENAM", &self.entity_name, 64)
            .with_object_id("GPID", gc, gt, gid)
            .with_str_capped("GURL", &self.get_url, 1024)
            .with_str_capped("NAME", &self.name, 32)
            .with_i32("PERM", self.permission)
            .with_u32("RATE", self.rating)
            .with_u32("RCNT", self.rating_count)
            .with_i32("SIZE", self.size)
            .with_i32("STTS", self.status)
            .with_str_struct_map(
                "SUBL",
                self.sub_content
                    .iter()
                    .map(|(k, v)| (k.clone(), v.encode_tdf())),
            )
            .with_list(
                "TAGS",
                WireType::Struct,
                self.tags
                    .iter()
                    .map(|t| TdfValue::Struct(t.encode_tdf()))
                    .collect(),
            )
            .with_i32("UCNT", self.use_count)
            .with_i32("UDAT", self.update_date)
            .with_u32("URAT", self.user_rating)
            .with_str_capped("UURL", &self.upload_url, 1024)
            .with_str_capped("XID", &self.external_id, 64)
    }
}

/// `Blaze::Locker::CreateContentInfoRequest` (9 fields).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreateContentInfoRequest {
    pub attributes: Vec<LockerAttribute>,
    pub content_category: String,
    pub context_id: i64,
    pub description: String,
    pub expire_date: i32,
    pub name: String,
    pub permission: i32,
    pub sub_content_names: Vec<String>,
    pub tags: Vec<String>,
}

impl CreateContentInfoRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let attributes = fields
            .get_list("ATTR")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(LockerAttribute::parse)
            .collect();
        Self {
            attributes,
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            context_id: fields.get_i64("COID").unwrap_or(0),
            description: fields.get_str("DESC").unwrap_or("").to_owned(),
            expire_date: fields.get_i32("EDAT").unwrap_or(0),
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
            permission: fields.get_i32("PERM").unwrap_or(0),
            sub_content_names: fields.get_str_list("SUBL"),
            tags: fields.get_str_list("TAGS"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_list(
                "ATTR",
                WireType::Struct,
                self.attributes
                    .iter()
                    .map(|a| TdfValue::Struct(a.encode_tdf()))
                    .collect(),
            )
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i64("COID", self.context_id)
            .with_str_capped("DESC", &self.description, 100)
            .with_i32("EDAT", self.expire_date)
            .with_str_capped("NAME", &self.name, 32)
            .with_i32("PERM", self.permission)
            .with_str_list("SUBL", self.sub_content_names.iter().cloned())
            .with_str_list("TAGS", self.tags.iter().cloned())
    }
}

/// Build `Blaze::Locker::CreateContentInfoResponse` / `ConfirmationResponse` (`INFO: ContentInfo`).
pub fn build_content_info_response(info: &ContentInfo) -> TdfStruct {
    TdfStruct::new().with_struct("INFO", info.encode_tdf())
}

/// `Blaze::Locker::ConfirmationRequest` (`INFO: ContentInfo`, `STST: i32`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfirmationRequest {
    pub info: ContentInfo,
    pub status: i32,
}

impl ConfirmationRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            info: fields
                .get_struct("INFO")
                .map(ContentInfo::parse)
                .unwrap_or_default(),
            status: fields.get_i32("STST").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_struct("INFO", self.info.encode_tdf())
            .with_i32("STST", self.status)
    }
}

/// `Blaze::Locker::DeleteContentRequest` (`CCAT[32]`, `CIDS: list<i32>`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteContentRequest {
    pub content_category: String,
    pub content_ids: Vec<i32>,
}

impl DeleteContentRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            content_ids: fields
                .get_i64_list("CIDS")
                .into_iter()
                .map(|v| v as i32)
                .collect(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i64_list("CIDS", self.content_ids.iter().map(|&id| i64::from(id)))
    }
}

/// `Blaze::Locker::IncrementUseCountRequest` (`CCAT[32]`, `CID: i32` def `-1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncrementUseCountRequest {
    pub content_category: String,
    pub content_id: i32,
}

impl Default for IncrementUseCountRequest {
    fn default() -> Self {
        Self {
            content_category: String::new(),
            content_id: DEFAULT_INVALID_CONTENT_ID,
        }
    }
}

impl IncrementUseCountRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            content_id: fields.get_i32("CID").unwrap_or(DEFAULT_INVALID_CONTENT_ID),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i32("CID", self.content_id)
    }
}

/// `Blaze::Locker::UpdateRatingRequest` (`CCAT[32]`, `CID: i32` def `-1`, `RATE: u32`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateRatingRequest {
    pub content_category: String,
    pub content_id: i32,
    pub rating: u32,
}

impl Default for UpdateRatingRequest {
    fn default() -> Self {
        Self {
            content_category: String::new(),
            content_id: DEFAULT_INVALID_CONTENT_ID,
            rating: 0,
        }
    }
}

impl UpdateRatingRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            content_id: fields.get_i32("CID").unwrap_or(DEFAULT_INVALID_CONTENT_ID),
            rating: fields.get_u32("RATE").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i32("CID", self.content_id)
            .with_u32("RATE", self.rating)
    }
}

/// `Blaze::Locker::ListContentRequest` (10 fields; defaults `MXRC=u32::MAX`, `REFF=1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListContentRequest {
    pub attributes: Vec<LockerAttribute>,
    pub content_category: String,
    pub entity_id: i64,
    pub group_id: (u16, u16, i64),
    pub max_result_count: u32,
    pub offset: u32,
    pub include_pending: bool,
    pub permission: i32,
    pub reference_filter: i32,
    pub tags: Vec<String>,
}

impl Default for ListContentRequest {
    fn default() -> Self {
        Self {
            attributes: Vec::new(),
            content_category: String::new(),
            entity_id: 0,
            group_id: (0, 0, 0),
            max_result_count: u32::MAX,
            offset: 0,
            include_pending: false,
            permission: 0,
            reference_filter: 1,
            tags: Vec::new(),
        }
    }
}

impl ListContentRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let attributes = fields
            .get_list("ATTR")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(LockerAttribute::parse)
            .collect();
        Self {
            attributes,
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            entity_id: fields.get_i64("EID").unwrap_or(0),
            group_id: fields.get_object_id("GPID").unwrap_or((0, 0, 0)),
            max_result_count: fields.get_u32("MXRC").unwrap_or(u32::MAX),
            offset: fields.get_u32("OFRC").unwrap_or(0),
            include_pending: fields.get_bool("PEND").unwrap_or(false),
            permission: fields.get_i32("PERM").unwrap_or(0),
            reference_filter: fields.get_i32("REFF").unwrap_or(1),
            tags: fields.get_str_list("TAGS"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (gc, gt, gid) = self.group_id;
        TdfStruct::new()
            .with_list(
                "ATTR",
                WireType::Struct,
                self.attributes
                    .iter()
                    .map(|a| TdfValue::Struct(a.encode_tdf()))
                    .collect(),
            )
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i64("EID", self.entity_id)
            .with_object_id("GPID", gc, gt, gid)
            .with_u32("MXRC", self.max_result_count)
            .with_u32("OFRC", self.offset)
            .with_bool("PEND", self.include_pending)
            .with_i32("PERM", self.permission)
            .with_i32("REFF", self.reference_filter)
            .with_str_list("TAGS", self.tags.iter().cloned())
    }
}

/// Build `Blaze::Locker::ListContentResponse` (`LKRS: list<ContentInfo>`, `MSIZ: i32`, `TCNT: u32`).
pub fn build_list_content_response(
    items: &[ContentInfo],
    max_size: i32,
    total_count: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_list(
            "LKRS",
            WireType::Struct,
            items
                .iter()
                .map(|c| TdfValue::Struct(c.encode_tdf()))
                .collect(),
        )
        .with_i32("MSIZ", max_size)
        .with_u32("TCNT", total_count)
}

/// `Blaze::Locker::ListContentForUsersRequest` (10 fields; defaults `MXRC=u32::MAX`, `REFF=1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListContentForUsersRequest {
    pub attributes: Vec<LockerAttribute>,
    pub content_category: String,
    pub entity_ids: Vec<i64>,
    pub group_id: (u16, u16, i64),
    pub max_result_count: u32,
    pub offset: u32,
    pub object_id: (u16, u16, i64),
    pub permission: i32,
    pub reference_filter: i32,
    pub tags: Vec<String>,
}

impl Default for ListContentForUsersRequest {
    fn default() -> Self {
        Self {
            attributes: Vec::new(),
            content_category: String::new(),
            entity_ids: Vec::new(),
            group_id: (0, 0, 0),
            max_result_count: u32::MAX,
            offset: 0,
            object_id: (0, 0, 0),
            permission: 0,
            reference_filter: 1,
            tags: Vec::new(),
        }
    }
}

impl ListContentForUsersRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        let attributes = fields
            .get_list("ATTR")
            .into_iter()
            .flatten()
            .filter_map(TdfValue::as_struct)
            .map(LockerAttribute::parse)
            .collect();
        Self {
            attributes,
            content_category: fields.get_str("CCAT").unwrap_or("").to_owned(),
            entity_ids: fields.get_i64_list("EID"),
            group_id: fields.get_object_id("GPID").unwrap_or((0, 0, 0)),
            max_result_count: fields.get_u32("MXRC").unwrap_or(u32::MAX),
            offset: fields.get_u32("OFRC").unwrap_or(0),
            object_id: fields.get_object_id("OJID").unwrap_or((0, 0, 0)),
            permission: fields.get_i32("PERM").unwrap_or(0),
            reference_filter: fields.get_i32("REFF").unwrap_or(1),
            tags: fields.get_str_list("TAGS"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        let (gc, gt, gid) = self.group_id;
        let (oc, ot, oid) = self.object_id;
        TdfStruct::new()
            .with_list(
                "ATTR",
                WireType::Struct,
                self.attributes
                    .iter()
                    .map(|a| TdfValue::Struct(a.encode_tdf()))
                    .collect(),
            )
            .with_str_capped("CCAT", &self.content_category, 32)
            .with_i64_list("EID", self.entity_ids.iter().copied())
            .with_object_id("GPID", gc, gt, gid)
            .with_u32("MXRC", self.max_result_count)
            .with_u32("OFRC", self.offset)
            .with_object_id("OJID", oc, ot, oid)
            .with_i32("PERM", self.permission)
            .with_i32("REFF", self.reference_filter)
            .with_str_list("TAGS", self.tags.iter().cloned())
    }
}

/// Build `Blaze::Locker::ListContentForUsersResponse` (`LKRS: map<i64, ContentInfos>`, `MSIZ: i32`, `TCNT: u32`).
pub fn build_list_content_for_users_response(
    by_user: &BTreeMap<i64, Vec<ContentInfo>>,
    max_size: i32,
    total_count: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_i64_struct_map(
            "LKRS",
            by_user.iter().map(|(&uid, items)| {
                let content_infos = TdfStruct::new().with_list(
                    "LKRS",
                    WireType::Struct,
                    items
                        .iter()
                        .map(|c| TdfValue::Struct(c.encode_tdf()))
                        .collect(),
                );
                (uid, content_infos)
            }),
        )
        .with_i32("MSIZ", max_size)
        .with_u32("TCNT", total_count)
}
