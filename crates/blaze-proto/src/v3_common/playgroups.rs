//! Blaze 3.15 `Playgroups` (`0x0006`) command IDs, notification IDs, enums, errors, and TDF builders.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

use super::user_sessions::UserIdentification;

pub const ENTITY_TYPE_PLAYGROUP: u16 = 1;

pub const CMD_PLAYGROUPS_CREATE: u16 = 1;
pub const CMD_PLAYGROUPS_DESTROY: u16 = 2;
pub const CMD_PLAYGROUPS_JOIN: u16 = 3;
pub const CMD_PLAYGROUPS_LEAVE: u16 = 4;
pub const CMD_PLAYGROUPS_SET_ATTRIBUTES: u16 = 5;
pub const CMD_PLAYGROUPS_SET_MEMBER_ATTRIBUTES: u16 = 6;
pub const CMD_PLAYGROUPS_KICK_MEMBER: u16 = 7;
pub const CMD_PLAYGROUPS_SET_JOIN_CONTROLS: u16 = 8;
pub const CMD_PLAYGROUPS_FINALIZE_CREATION: u16 = 9;
pub const CMD_PLAYGROUPS_LOOKUP_INFO: u16 = 10;
pub const CMD_PLAYGROUPS_RESET_SESSION: u16 = 11;

/// All 11 standard Blaze 3.15 `Playgroups` (`0x0006`) RPC command IDs.
pub const ALL_PG_COMMANDS: [u16; 11] = [
    CMD_PLAYGROUPS_CREATE,
    CMD_PLAYGROUPS_DESTROY,
    CMD_PLAYGROUPS_JOIN,
    CMD_PLAYGROUPS_LEAVE,
    CMD_PLAYGROUPS_SET_ATTRIBUTES,
    CMD_PLAYGROUPS_SET_MEMBER_ATTRIBUTES,
    CMD_PLAYGROUPS_KICK_MEMBER,
    CMD_PLAYGROUPS_SET_JOIN_CONTROLS,
    CMD_PLAYGROUPS_FINALIZE_CREATION,
    CMD_PLAYGROUPS_LOOKUP_INFO,
    CMD_PLAYGROUPS_RESET_SESSION,
];

pub fn pg_command_name(id: u16) -> &'static str {
    match id {
        CMD_PLAYGROUPS_CREATE => "createPlaygroup",
        CMD_PLAYGROUPS_DESTROY => "destroyPlaygroup",
        CMD_PLAYGROUPS_JOIN => "joinPlaygroup",
        CMD_PLAYGROUPS_LEAVE => "leavePlaygroup",
        CMD_PLAYGROUPS_SET_ATTRIBUTES => "setPlaygroupAttributes",
        CMD_PLAYGROUPS_SET_MEMBER_ATTRIBUTES => "setMemberAttributes",
        CMD_PLAYGROUPS_KICK_MEMBER => "kickPlaygroupMember",
        CMD_PLAYGROUPS_SET_JOIN_CONTROLS => "setPlaygroupJoinControls",
        CMD_PLAYGROUPS_FINALIZE_CREATION => "finalizePlaygroupCreation",
        CMD_PLAYGROUPS_LOOKUP_INFO => "lookupPlaygroupInfo",
        CMD_PLAYGROUPS_RESET_SESSION => "resetPlaygroupSession",
        _ => "unknownPlaygroupsCommand",
    }
}

pub const NOTIF_PLAYGROUPS_DESTROY: u16 = 50;
pub const NOTIF_PLAYGROUPS_JOIN: u16 = 51;
pub const NOTIF_PLAYGROUPS_MEMBER_JOINED: u16 = 52;
pub const NOTIF_PLAYGROUPS_MEMBER_REMOVED: u16 = 53;
pub const NOTIF_PLAYGROUPS_ATTRIBUTES_SET: u16 = 54;
pub const NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET: u16 = 75;
pub const NOTIF_PLAYGROUPS_LEADER_CHANGE: u16 = 79;
pub const NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE: u16 = 80;
pub const NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE: u16 = 85;
pub const NOTIF_PLAYGROUPS_XBOX_SESSION_INFO: u16 = 86;
pub const NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE: u16 = 87;

/// All 11 Blaze 3.15 `Playgroups` (`0x0006`) async notification IDs.
pub const ALL_PG_NOTIFICATIONS: [u16; 11] = [
    NOTIF_PLAYGROUPS_DESTROY,
    NOTIF_PLAYGROUPS_JOIN,
    NOTIF_PLAYGROUPS_MEMBER_JOINED,
    NOTIF_PLAYGROUPS_MEMBER_REMOVED,
    NOTIF_PLAYGROUPS_ATTRIBUTES_SET,
    NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET,
    NOTIF_PLAYGROUPS_LEADER_CHANGE,
    NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE,
    NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE,
    NOTIF_PLAYGROUPS_XBOX_SESSION_INFO,
    NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE,
];

pub fn pg_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_PLAYGROUPS_DESTROY => "NotifyDestroyPlaygroup",
        NOTIF_PLAYGROUPS_JOIN => "NotifyJoinPlaygroup",
        NOTIF_PLAYGROUPS_MEMBER_JOINED => "NotifyMemberJoinedPlaygroup",
        NOTIF_PLAYGROUPS_MEMBER_REMOVED => "NotifyMemberRemovedFromPlaygroup",
        NOTIF_PLAYGROUPS_ATTRIBUTES_SET => "NotifyPlaygroupAttributesSet",
        NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET => "NotifyMemberAttributesSet",
        NOTIF_PLAYGROUPS_LEADER_CHANGE => "NotifyLeaderChange",
        NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE => "NotifyMemberPermissionsChange",
        NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE => "NotifyJoinControlsChange",
        NOTIF_PLAYGROUPS_XBOX_SESSION_INFO => "NotifyXboxSessionInfo",
        NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE => "NotifyXboxSessionChange",
        _ => "UnknownPlaygroupsNotification",
    }
}

/// Exact decoded TDF class name for each `Playgroups` (`0x0006`) notification ID
/// (note `86` and `87` both decode `Blaze::Playgroups::NotifyXboxSessionInfo`).
pub fn pg_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_PLAYGROUPS_DESTROY => "Blaze::Playgroups::NotifyDestroyPlaygroup",
        NOTIF_PLAYGROUPS_JOIN => "Blaze::Playgroups::NotifyJoinPlaygroup",
        NOTIF_PLAYGROUPS_MEMBER_JOINED => "Blaze::Playgroups::NotifyMemberJoinedPlaygroup",
        NOTIF_PLAYGROUPS_MEMBER_REMOVED => "Blaze::Playgroups::NotifyMemberRemoveFromPlaygroup",
        NOTIF_PLAYGROUPS_ATTRIBUTES_SET => "Blaze::Playgroups::NotifyPlaygroupAttributesSet",
        NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET => "Blaze::Playgroups::NotifyMemberAttributesSet",
        NOTIF_PLAYGROUPS_LEADER_CHANGE => "Blaze::Playgroups::NotifyLeaderChange",
        NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE => {
            "Blaze::Playgroups::NotifyMemberPermissionsChange"
        }
        NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE => "Blaze::Playgroups::NotifyJoinControlsChange",
        NOTIF_PLAYGROUPS_XBOX_SESSION_INFO | NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE => {
            "Blaze::Playgroups::NotifyXboxSessionInfo"
        }
        _ => "UnknownPlaygroupsNotificationTdf",
    }
}

pub const PLAYGROUP_OPEN: i64 = 0;
pub const PLAYGROUP_CLOSED: i64 = 1;

pub const PLAYGROUP_VOIP_DISABLED: i64 = 0;
pub const PLAYGROUP_TOPOLOGY_PEER_HOSTED: i64 = 0;

pub const PLAYGROUP_DESTROY_REASON_DEFAULT: i64 = 0;
pub const PLAYGROUP_DESTROY_REASON_DISCONNECTED: i64 = 1;

pub const PLAYGROUP_MEMBER_REMOVE_REASON_DEFAULT: i64 = 0;
pub const PLAYGROUP_MEMBER_REMOVE_REASON_DISCONNECTED: i64 = 1;
pub const PLAYGROUP_MEMBER_REMOVE_REASON_KICKED: i64 = 2;

pub const ERR_PLAYGROUPS_NOT_IN_GROUP: u16 = 1;
pub const ERR_PLAYGROUPS_NOT_AUTHORIZED: u16 = 2;
pub const ERR_PLAYGROUPS_GROUP_FULL: u16 = 3;
pub const ERR_PLAYGROUPS_INVALID_ENTITY: u16 = 4;
pub const ERR_PLAYGROUPS_GROUP_NOT_FOUND: u16 = 5;
pub const ERR_PLAYGROUPS_GROUP_CLOSED: u16 = 6;
pub const ERR_PLAYGROUPS_USER_NOT_IN_ANY_GROUP: u16 = 7;
pub const ERR_PLAYGROUPS_GROUP_ALREADY_EXISTS: u16 = 8;
pub const ERR_PLAYGROUPS_ALREADY_IN_GROUP: u16 = 9;

/// All 9 Blaze 3.15 `Playgroups` (`0x0006`) component error codes.
pub const ALL_PG_ERRORS: [u16; 9] = [
    ERR_PLAYGROUPS_NOT_IN_GROUP,
    ERR_PLAYGROUPS_NOT_AUTHORIZED,
    ERR_PLAYGROUPS_GROUP_FULL,
    ERR_PLAYGROUPS_INVALID_ENTITY,
    ERR_PLAYGROUPS_GROUP_NOT_FOUND,
    ERR_PLAYGROUPS_GROUP_CLOSED,
    ERR_PLAYGROUPS_USER_NOT_IN_ANY_GROUP,
    ERR_PLAYGROUPS_GROUP_ALREADY_EXISTS,
    ERR_PLAYGROUPS_ALREADY_IN_GROUP,
];

pub fn pg_error_name(err: u16) -> &'static str {
    match err {
        ERR_PLAYGROUPS_NOT_IN_GROUP => "PLAYGROUPS_ERR_NOT_IN_GROUP",
        ERR_PLAYGROUPS_NOT_AUTHORIZED => "PLAYGROUPS_ERR_NOT_AUTHORIZED",
        ERR_PLAYGROUPS_GROUP_FULL => "PLAYGROUPS_ERR_GROUP_FULL",
        ERR_PLAYGROUPS_INVALID_ENTITY => "PLAYGROUPS_ERR_INVALID_ENTITY",
        ERR_PLAYGROUPS_GROUP_NOT_FOUND => "PLAYGROUPS_ERR_GROUP_NOT_FOUND",
        ERR_PLAYGROUPS_GROUP_CLOSED => "PLAYGROUPS_ERR_GROUP_CLOSED",
        ERR_PLAYGROUPS_USER_NOT_IN_ANY_GROUP => "PLAYGROUPS_ERR_USER_NOT_IN_ANY_GROUP",
        ERR_PLAYGROUPS_GROUP_ALREADY_EXISTS => "PLAYGROUPS_ERR_GROUP_ALREADY_EXISTS",
        ERR_PLAYGROUPS_ALREADY_IN_GROUP => "PLAYGROUPS_ERR_ALREADY_IN_GROUP",
        _ => "PLAYGROUPS_ERR_UNKNOWN",
    }
}

/// Blaze 3.15 `Playgroups::PlaygroupInfo` (17 fields).
#[derive(Debug, Clone)]
pub struct PlaygroupInfo {
    pub pgid: u32,
    pub name: String,
    pub unique_key: String,
    pub uuid: String,
    pub owner_id: i64,
    pub host_slot_id: u8,
    pub max_members: u16,
    pub joinability: i64,
    pub network_topology: i64,
    pub voip_topology: i64,
    pub presence_mode: i64,
    pub enable_voip: bool,
    pub upro_present: bool,
    pub host_network_addr: TdfValue,
    pub xnnc: Vec<u8>,
    pub xses: Vec<u8>,
    pub attributes: BTreeMap<String, String>,
}

impl Default for PlaygroupInfo {
    fn default() -> Self {
        Self {
            pgid: 0,
            name: String::new(),
            unique_key: String::new(),
            uuid: String::new(),
            owner_id: 0,
            host_slot_id: 0,
            max_members: 0,
            joinability: PLAYGROUP_OPEN,
            network_topology: PLAYGROUP_TOPOLOGY_PEER_HOSTED,
            voip_topology: PLAYGROUP_VOIP_DISABLED,
            presence_mode: 0,
            enable_voip: false,
            upro_present: false,
            host_network_addr: TdfValue::unset_union(),
            xnnc: Vec::new(),
            xses: Vec::new(),
            attributes: BTreeMap::new(),
        }
    }
}

impl PlaygroupInfo {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            pgid: fields.get_u32("PGID").unwrap_or(0),
            name: fields.get_str("NAME").unwrap_or("").to_owned(),
            unique_key: fields.get_str("UKEY").unwrap_or("").to_owned(),
            uuid: fields.get_str("UUID").unwrap_or("").to_owned(),
            owner_id: fields.get_i64("OWNR").unwrap_or(0),
            host_slot_id: fields.get_u8("HSID").unwrap_or(0),
            max_members: fields.get_u16("MLIM").unwrap_or(0),
            joinability: fields.get_i64("JOIN").unwrap_or(PLAYGROUP_OPEN),
            network_topology: fields
                .get_i64("NTOP")
                .unwrap_or(PLAYGROUP_TOPOLOGY_PEER_HOSTED),
            voip_topology: fields.get_i64("VOIP").unwrap_or(PLAYGROUP_VOIP_DISABLED),
            presence_mode: fields.get_i64("PRES").unwrap_or(0),
            enable_voip: fields.get_bool("ENBV").unwrap_or(false),
            upro_present: fields.get_bool("UPRS").unwrap_or(false),
            host_network_addr: fields
                .get("HNET")
                .cloned()
                .unwrap_or_else(TdfValue::unset_union),
            xnnc: fields.get_blob("XNNC").unwrap_or(&[]).to_vec(),
            xses: fields.get_blob("XSES").unwrap_or(&[]).to_vec(),
            attributes: fields.get_str_map("ATTR"),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_btree("ATTR", &self.attributes)
            .with_bool("ENBV", self.enable_voip)
            .with("HNET", self.host_network_addr.clone())
            .with_u8("HSID", self.host_slot_id)
            .with_i64("JOIN", self.joinability)
            .with_u16("MLIM", self.max_members)
            .with_str_capped("NAME", &self.name, 64)
            .with_i64("NTOP", self.network_topology)
            .with_i64("OWNR", self.owner_id)
            .with_u32("PGID", self.pgid)
            .with_i64("PRES", self.presence_mode)
            .with_str_capped("UKEY", &self.unique_key, 32)
            .with_bool("UPRS", self.upro_present)
            .with_str_capped("UUID", &self.uuid, 36)
            .with_i64("VOIP", self.voip_topology)
            .with_blob("XNNC", self.xnnc.clone())
            .with_blob("XSES", self.xses.clone())
    }
}

/// Blaze 3.15 `Playgroups::PlaygroupMemberInfo` (6 fields).
#[derive(Debug, Clone)]
pub struct PlaygroupMemberInfo {
    pub attributes: BTreeMap<String, String>,
    pub join_time: u32,
    pub permissions: u32,
    pub network_addr: TdfValue,
    pub slot_id: u8,
    pub user: TdfStruct,
}

impl PlaygroupMemberInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_btree("ATTR", &self.attributes)
            .with_u32("JTIM", self.join_time)
            .with_u32("PERM", self.permissions)
            .with("PNET", self.network_addr.clone())
            .with_u8("SID", self.slot_id)
            .with_struct("USER", self.user.clone())
    }
}

/// `Blaze::Playgroups::CreatePlaygroupRequest` (`JOIN: bool`, `PGRP: PlaygroupInfo`).
#[derive(Debug, Clone, Default)]
pub struct CreatePlaygroupRequest {
    pub join_if_exists: bool,
    pub playgroup_info: PlaygroupInfo,
}

impl CreatePlaygroupRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            join_if_exists: fields.get_bool("JOIN").unwrap_or(false),
            playgroup_info: fields
                .get_struct("PGRP")
                .map(PlaygroupInfo::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_bool("JOIN", self.join_if_exists)
            .with_struct("PGRP", self.playgroup_info.encode_tdf())
    }
}

/// `Blaze::Playgroups::JoinPlaygroupRequest` (`PGID: u32`, `PNET: union`, `UKEY[32]`, `USER: UserIdentification`).
#[derive(Debug, Clone)]
pub struct JoinPlaygroupRequest {
    pub pgid: u32,
    pub network_addr: TdfValue,
    pub unique_key: String,
    pub user: UserIdentification,
}

impl Default for JoinPlaygroupRequest {
    fn default() -> Self {
        Self {
            pgid: 0,
            network_addr: TdfValue::unset_union(),
            unique_key: String::new(),
            user: UserIdentification::default(),
        }
    }
}

impl JoinPlaygroupRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            pgid: fields.get_u32("PGID").unwrap_or(0),
            network_addr: fields
                .get("PNET")
                .cloned()
                .unwrap_or_else(TdfValue::unset_union),
            unique_key: fields.get_str("UKEY").unwrap_or("").to_owned(),
            user: fields
                .get_struct("USER")
                .map(UserIdentification::parse)
                .unwrap_or_default(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("PGID", self.pgid)
            .with("PNET", self.network_addr.clone())
            .with_str_capped("UKEY", &self.unique_key, 32)
            .with_struct("USER", self.user.encode_tdf())
    }
}

/// Build `Blaze::Playgroups::JoinPlaygroupResponse` (`INFO: PlaygroupInfo`).
pub fn build_join_playgroup_response(info: &PlaygroupInfo) -> TdfStruct {
    TdfStruct::new().with_struct("INFO", info.encode_tdf())
}

/// `Blaze::Playgroups::LeavePlaygroupRequest` (`PGID: u32`).
pub fn parse_leave_playgroup_request(fields: &TdfStruct) -> u32 {
    fields.get_u32("PGID").unwrap_or(0)
}

/// `Blaze::Playgroups::KickPlaygroupMemberRequest` (`EID: i64`, `PGID: u32`, `REAS: i32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KickPlaygroupMemberRequest {
    pub blaze_id: i64,
    pub pgid: u32,
    pub reason: i32,
}

impl KickPlaygroupMemberRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            blaze_id: fields.get_i64("EID").unwrap_or(0),
            pgid: fields.get_u32("PGID").unwrap_or(0),
            reason: fields.get_i32("REAS").unwrap_or(0),
        }
    }

    pub fn encode_tdf(self) -> TdfStruct {
        TdfStruct::new()
            .with_i64("EID", self.blaze_id)
            .with_u32("PGID", self.pgid)
            .with_i32("REAS", self.reason)
    }
}

/// `Blaze::Playgroups::SetPlaygroupAttributesRequest` (`ATTR`, `PGID`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetPlaygroupAttributesRequest {
    pub attributes: BTreeMap<String, String>,
    pub pgid: u32,
}

impl SetPlaygroupAttributesRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            attributes: fields.get_str_map("ATTR"),
            pgid: fields.get_u32("PGID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_btree("ATTR", &self.attributes)
            .with_u32("PGID", self.pgid)
    }
}

/// `Blaze::Playgroups::SetMemberAttributesRequest` (`ATTR`, `EID`, `PGID`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetMemberAttributesRequest {
    pub attributes: BTreeMap<String, String>,
    pub blaze_id: i64,
    pub pgid: u32,
}

impl SetMemberAttributesRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            attributes: fields.get_str_map("ATTR"),
            blaze_id: fields.get_i64("EID").unwrap_or(0),
            pgid: fields.get_u32("PGID").unwrap_or(0),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_btree("ATTR", &self.attributes)
            .with_i64("EID", self.blaze_id)
            .with_u32("PGID", self.pgid)
    }
}

/// `Blaze::Playgroups::UpdatePlaygroupSessionRequest` (`PGID`, `XNNC`, `XSES`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdatePlaygroupSessionRequest {
    pub pgid: u32,
    pub xnnc: Vec<u8>,
    pub xses: Vec<u8>,
}

impl UpdatePlaygroupSessionRequest {
    pub fn parse(fields: &TdfStruct) -> Self {
        Self {
            pgid: fields.get_u32("PGID").unwrap_or(0),
            xnnc: fields.get_blob("XNNC").unwrap_or(&[]).to_vec(),
            xses: fields.get_blob("XSES").unwrap_or(&[]).to_vec(),
        }
    }

    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u32("PGID", self.pgid)
            .with_blob("XNNC", self.xnnc.clone())
            .with_blob("XSES", self.xses.clone())
    }
}

/// Build `Blaze::Playgroups::PlaygroupCensusData` (`PGN: u32`, `PIPN: u32`).
pub fn build_playgroup_census_data(
    num_playgroups: u32,
    num_players_in_playgroups: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_u32("PGN", num_playgroups)
        .with_u32("PIPN", num_players_in_playgroups)
}

/// `6:51` `NotifyJoinPlaygroup`.
pub fn build_notify_join_playgroup(
    info: &PlaygroupInfo,
    members: &[PlaygroupMemberInfo],
    joining_user_id: i64,
) -> TdfStruct {
    let mlst: Vec<TdfValue> = members
        .iter()
        .map(|m| TdfValue::Struct(m.encode_tdf()))
        .collect();
    TdfStruct::new()
        .with_struct("INFO", info.encode_tdf())
        .with_list("MLST", WireType::Struct, mlst)
        .with_i64("USER", joining_user_id)
}

/// `6:52` `NotifyMemberJoinedPlaygroup`.
pub fn build_notify_member_joined(pgid: u32, member: &PlaygroupMemberInfo) -> TdfStruct {
    TdfStruct::new()
        .with_struct("MEMB", member.encode_tdf())
        .with_u32("PGID", pgid)
}

/// `6:53` `NotifyMemberRemoveFromPlaygroup` (`MLST` is a single BlazeId).
pub fn build_notify_member_removed(pgid: u32, removed_id: i64, reason: i64) -> TdfStruct {
    TdfStruct::new()
        .with_i64("MLST", removed_id)
        .with_u32("PGID", pgid)
        .with_i64("REAS", reason)
}

/// `6:50` `NotifyDestroyPlaygroup`.
pub fn build_notify_destroy_playgroup(pgid: u32, reason: i64) -> TdfStruct {
    TdfStruct::new()
        .with_u32("PGID", pgid)
        .with_i64("REAS", reason)
}

/// `6:54` `NotifyPlaygroupAttributesSet`.
pub fn build_notify_attributes_set(pgid: u32, attrs: &BTreeMap<String, String>) -> TdfStruct {
    TdfStruct::new()
        .with_str_btree("ATTR", attrs)
        .with_u32("PGID", pgid)
}

/// `6:75` `NotifyMemberAttributesSet`.
pub fn build_notify_member_attributes_set(
    pgid: u32,
    eid: i64,
    attrs: &BTreeMap<String, String>,
) -> TdfStruct {
    TdfStruct::new()
        .with_str_btree("ATTR", attrs)
        .with_i64("EID", eid)
        .with_u32("PGID", pgid)
}

/// `6:79` `NotifyLeaderChange`.
pub fn build_notify_leader_change(pgid: u32, leader_id: i64, host_slot_id: u8) -> TdfStruct {
    TdfStruct::new()
        .with_u8("HSID", host_slot_id)
        .with_i64("LID", leader_id)
        .with_u32("PGID", pgid)
}

/// `6:80` `NotifyMemberPermissionsChange` (member ID tag is `LID`, verified in Blaze 3.15).
pub fn build_notify_member_permissions_change(
    pgid: u32,
    leader_id: i64,
    permissions: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_i64("LID", leader_id)
        .with_u32("PERM", permissions)
        .with_u32("PGID", pgid)
}

/// `6:85` `NotifyJoinControlsChange`.
pub fn build_notify_join_controls_change(pgid: u32, open: i64) -> TdfStruct {
    TdfStruct::new()
        .with_i64("OPEN", open)
        .with_u32("PGID", pgid)
}

/// `6:86` `NotifyXboxSessionInfo` and `6:87` `NotifyXboxSessionChange`
/// (both decode `Blaze::Playgroups::NotifyXboxSessionInfo`: `PGID`, `PRES`, `XNNC`, `XSES`).
pub fn build_notify_xbox_session_info(
    pgid: u32,
    present: bool,
    xnnc: &[u8],
    xses: &[u8],
) -> TdfStruct {
    TdfStruct::new()
        .with_u32("PGID", pgid)
        .with_bool("PRES", present)
        .with_blob("XNNC", xnnc.to_vec())
        .with_blob("XSES", xses.to_vec())
}
