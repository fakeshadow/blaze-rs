//! Blaze 14.2 `Playgroups` (`0x0006`) command IDs, notification IDs, and 23-field TDF builders.
//!
//! Blaze 14 (Spring14) keeps the exact same 11 command IDs (`1..=11`) and 11 notification IDs
//! (`50..=54, 75, 79, 80, 85..=87`) as Blaze 3.15 (`50 = NotifyDestroyPlaygroup`,
//! `51 = NotifyJoinPlaygroup`).

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, WireType};
use crate::v14_2::user_sessions::build_network_address_ip_pair;

pub const ENTITY_TYPE_PLAYGROUP: u16 = 1;

pub const CMD_CREATE_PLAYGROUP: u16 = 1;
pub const CMD_DESTROY_PLAYGROUP: u16 = 2;
pub const CMD_JOIN_PLAYGROUP: u16 = 3;
pub const CMD_LEAVE_PLAYGROUP: u16 = 4;
pub const CMD_SET_ATTRIBUTES: u16 = 5;
pub const CMD_SET_MEMBER_ATTRIBUTES: u16 = 6;
pub const CMD_KICK_MEMBER: u16 = 7;
pub const CMD_SET_JOIN_CONTROLS: u16 = 8;
pub const CMD_FINALIZE_CREATION: u16 = 9;
pub const CMD_LOOKUP_INFO: u16 = 10;
pub const CMD_RESET_SESSION: u16 = 11;

/// All 11 Blaze 14.2 `Playgroups` (`0x0006`) RPC command IDs.
pub const ALL_PG_COMMANDS: [u16; 11] = [
    CMD_CREATE_PLAYGROUP,
    CMD_DESTROY_PLAYGROUP,
    CMD_JOIN_PLAYGROUP,
    CMD_LEAVE_PLAYGROUP,
    CMD_SET_ATTRIBUTES,
    CMD_SET_MEMBER_ATTRIBUTES,
    CMD_KICK_MEMBER,
    CMD_SET_JOIN_CONTROLS,
    CMD_FINALIZE_CREATION,
    CMD_LOOKUP_INFO,
    CMD_RESET_SESSION,
];

pub fn pg_command_name(id: u16) -> &'static str {
    match id {
        CMD_CREATE_PLAYGROUP => "createPlaygroup",
        CMD_DESTROY_PLAYGROUP => "destroyPlaygroup",
        CMD_JOIN_PLAYGROUP => "joinPlaygroup",
        CMD_LEAVE_PLAYGROUP => "leavePlaygroup",
        CMD_SET_ATTRIBUTES => "setPlaygroupAttributes",
        CMD_SET_MEMBER_ATTRIBUTES => "setMemberAttributes",
        CMD_KICK_MEMBER => "kickPlaygroupMember",
        CMD_SET_JOIN_CONTROLS => "setPlaygroupJoinControls",
        CMD_FINALIZE_CREATION => "finalizePlaygroupCreation",
        CMD_LOOKUP_INFO => "lookupPlaygroupInfo",
        CMD_RESET_SESSION => "resetPlaygroupSession",
        _ => "unknownPlaygroupsCommand",
    }
}

pub const NOTIF_DESTROY: u16 = 50;
pub const NOTIF_JOIN: u16 = 51;
pub const NOTIF_MEMBER_JOINED: u16 = 52;
pub const NOTIF_MEMBER_REMOVED: u16 = 53;
pub const NOTIF_ATTRIBUTES_SET: u16 = 54;
pub const NOTIF_MEMBER_ATTRIBUTES_SET: u16 = 75;
pub const NOTIF_LEADER_CHANGE: u16 = 79;
pub const NOTIF_MEMBER_PERMISSIONS_CHANGE: u16 = 80;
pub const NOTIF_JOIN_CONTROLS_CHANGE: u16 = 85;
pub const NOTIF_XBOX_SESSION_INFO: u16 = 86;
pub const NOTIF_XBOX_SESSION_CHANGE: u16 = 87;

/// All 11 Blaze 14.2 `Playgroups` (`0x0006`) async notification IDs.
pub const ALL_PG_NOTIFICATIONS: [u16; 11] = [
    NOTIF_DESTROY,
    NOTIF_JOIN,
    NOTIF_MEMBER_JOINED,
    NOTIF_MEMBER_REMOVED,
    NOTIF_ATTRIBUTES_SET,
    NOTIF_MEMBER_ATTRIBUTES_SET,
    NOTIF_LEADER_CHANGE,
    NOTIF_MEMBER_PERMISSIONS_CHANGE,
    NOTIF_JOIN_CONTROLS_CHANGE,
    NOTIF_XBOX_SESSION_INFO,
    NOTIF_XBOX_SESSION_CHANGE,
];

pub fn pg_notification_name(id: u16) -> &'static str {
    match id {
        NOTIF_DESTROY => "NotifyDestroyPlaygroup",
        NOTIF_JOIN => "NotifyJoinPlaygroup",
        NOTIF_MEMBER_JOINED => "NotifyMemberJoinedPlaygroup",
        NOTIF_MEMBER_REMOVED => "NotifyMemberRemovedFromPlaygroup",
        NOTIF_ATTRIBUTES_SET => "NotifyPlaygroupAttributesSet",
        NOTIF_MEMBER_ATTRIBUTES_SET => "NotifyMemberAttributesSet",
        NOTIF_LEADER_CHANGE => "NotifyLeaderChange",
        NOTIF_MEMBER_PERMISSIONS_CHANGE => "NotifyMemberPermissionsChange",
        NOTIF_JOIN_CONTROLS_CHANGE => "NotifyJoinControlsChange",
        NOTIF_XBOX_SESSION_INFO => "NotifyXboxSessionInfo",
        NOTIF_XBOX_SESSION_CHANGE => "NotifyXboxSessionChange",
        _ => "UnknownPlaygroupsNotification",
    }
}

/// Blaze 14.2 `Playgroups::PlaygroupInfo` (23 fields).
#[derive(Debug, Clone)]
pub struct PlaygroupInfo {
    pub id: u64,
    pub name: String,
    pub correlation_id: String,
    pub unique_key: String,
    pub uuid: String,
    pub owner_blaze_id: i64,
    pub owner_session_id: u64,
    pub host_ip: Ipv4Addr,
    pub host_port: u16,
    pub max_members: u16,
    pub joinability: i32,
    pub presence_mode: i32,
    pub network_topology: i64,
    pub enable_voip: bool,
    pub voip_topology: i64,
    pub attributes: Vec<(String, String)>,
}

impl PlaygroupInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_map("ATTR", self.attributes.clone())
            .with_str("COID", &self.correlation_id)
            .with_bool("ENBV", self.enable_voip)
            .with_str("ESNM", "")
            .with_u64("HCID", self.owner_session_id)
            .with_i64("HCSD", 0)
            .with(
                "HNET",
                build_network_address_ip_pair(
                    self.host_ip,
                    self.host_port,
                    self.host_ip,
                    self.host_port,
                    0,
                ),
            )
            .with_i64("HSID", 0)
            .with_i64("JOIN", i64::from(self.joinability))
            .with_u16("MLIM", self.max_members)
            .with_str("NAME", &self.name)
            .with_i64("NTOP", self.network_topology)
            .with_i64("OWNR", self.owner_blaze_id)
            .with_u64("PGID", self.id)
            .with_i64("PRES", i64::from(self.presence_mode))
            .with_str("SCID", "")
            .with_str("STMN", "")
            .with_str("UKEY", &self.unique_key)
            .with_bool("UPRS", true)
            .with_str("UUID", &self.uuid)
            .with_i64("VOIP", self.voip_topology)
            .with_blob("XNNC", Vec::new())
            .with_blob("XSES", Vec::new())
    }
}

/// Blaze 14.2 `Playgroups::PlaygroupMemberInfo`.
#[derive(Debug, Clone)]
pub struct PlaygroupMemberInfo {
    pub playgroup_id: u64,
    pub permissions: u32,
    pub attributes: Vec<(String, String)>,
    pub user: TdfStruct,
}

impl PlaygroupMemberInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_map("ATTR", self.attributes.clone())
            .with_u32("PERM", self.permissions)
            .with_u64("PGID", self.playgroup_id)
            .with_struct("USER", self.user.clone())
    }
}

/// `6:51` `NotifyJoinPlaygroup` (`INFO`, `MLST`, `USER`).
pub fn build_notify_join_playgroup(
    info: TdfStruct,
    members: Vec<TdfValue>,
    joining_id: i64,
) -> TdfStruct {
    TdfStruct::new()
        .with_struct("INFO", info)
        .with_list("MLST", WireType::Struct, members)
        .with_i64("USER", joining_id)
}

/// `6:52` `NotifyMemberJoinedPlaygroup`.
pub fn build_notify_member_joined(pg_id: u64, member: TdfStruct) -> TdfStruct {
    TdfStruct::new()
        .with_struct("MEMB", member)
        .with_u64("PGID", pg_id)
}

/// `6:53` `NotifyMemberRemovedFromPlaygroup`.
pub fn build_notify_member_removed(pg_id: u64, removed_blaze_id: i64, reason: i64) -> TdfStruct {
    TdfStruct::new()
        .with_i64("MLST", removed_blaze_id)
        .with_u64("PGID", pg_id)
        .with_i64("REAS", reason)
}

/// `6:50` `NotifyDestroyPlaygroup`.
pub fn build_notify_destroy_playgroup(pg_id: u64, reason: i64) -> TdfStruct {
    TdfStruct::new()
        .with_u64("PGID", pg_id)
        .with_i64("REAS", reason)
}

/// `6:54` `NotifyPlaygroupAttributesSet`.
pub fn build_notify_attributes_set(pg_id: u64, attrs: &BTreeMap<String, String>) -> TdfStruct {
    TdfStruct::new()
        .with_str_btree("ATTR", attrs)
        .with_u64("PGID", pg_id)
}

/// `6:75` `NotifyMemberAttributesSet`.
pub fn build_notify_member_attributes_set(
    pg_id: u64,
    eid: i64,
    attrs: &BTreeMap<String, String>,
) -> TdfStruct {
    TdfStruct::new()
        .with_str_btree("ATTR", attrs)
        .with_i64("EID", eid)
        .with_u64("PGID", pg_id)
}

/// `6:79` `NotifyLeaderChange`.
pub fn build_notify_leader_change(pg_id: u64, leader_id: i64, host_slot_id: u8) -> TdfStruct {
    TdfStruct::new()
        .with_u8("HSID", host_slot_id)
        .with_i64("LID", leader_id)
        .with_u64("PGID", pg_id)
}

/// `6:80` `NotifyMemberPermissionsChange`.
pub fn build_notify_member_permissions_change(
    pg_id: u64,
    leader_id: i64,
    permissions: u32,
) -> TdfStruct {
    TdfStruct::new()
        .with_i64("LID", leader_id)
        .with_u32("PERM", permissions)
        .with_u64("PGID", pg_id)
}

/// `6:85` `NotifyJoinControlsChange`.
pub fn build_notify_join_controls_change(pg_id: u64, open: i64) -> TdfStruct {
    TdfStruct::new()
        .with_i64("OPEN", open)
        .with_u64("PGID", pg_id)
}

/// `6:86` `NotifyXboxSessionInfo` and `6:87` `NotifyXboxSessionChange`.
pub fn build_notify_xbox_session_info(
    pg_id: u64,
    present: bool,
    xnnc: &[u8],
    xses: &[u8],
) -> TdfStruct {
    TdfStruct::new()
        .with_u64("PGID", pg_id)
        .with_bool("PRES", present)
        .with_blob("XNNC", xnnc.to_vec())
        .with_blob("XSES", xses.to_vec())
}
