//! Blaze 3.19 `Playgroups` (`0x0006`) command IDs, notification IDs, enums, errors, and TDF codecs.

use std::collections::BTreeMap;

use crate::heat2::{TdfStruct, TdfValue, WireType};

use super::user_sessions::UserIdentification;

pub use crate::v3_common::playgroups::{
    ALL_PG_COMMANDS, ALL_PG_ERRORS, ALL_PG_NOTIFICATIONS, CMD_PLAYGROUPS_CREATE,
    CMD_PLAYGROUPS_DESTROY, CMD_PLAYGROUPS_FINALIZE_CREATION, CMD_PLAYGROUPS_JOIN,
    CMD_PLAYGROUPS_KICK_MEMBER, CMD_PLAYGROUPS_LEAVE, CMD_PLAYGROUPS_LOOKUP_INFO,
    CMD_PLAYGROUPS_RESET_SESSION, CMD_PLAYGROUPS_SET_ATTRIBUTES, CMD_PLAYGROUPS_SET_JOIN_CONTROLS,
    CMD_PLAYGROUPS_SET_MEMBER_ATTRIBUTES, CreatePlaygroupRequest, ENTITY_TYPE_PLAYGROUP,
    ERR_PLAYGROUPS_ALREADY_IN_GROUP, ERR_PLAYGROUPS_GROUP_ALREADY_EXISTS,
    ERR_PLAYGROUPS_GROUP_CLOSED, ERR_PLAYGROUPS_GROUP_FULL, ERR_PLAYGROUPS_GROUP_NOT_FOUND,
    ERR_PLAYGROUPS_INVALID_ENTITY, ERR_PLAYGROUPS_NOT_AUTHORIZED, ERR_PLAYGROUPS_NOT_IN_GROUP,
    ERR_PLAYGROUPS_USER_NOT_IN_ANY_GROUP, KickPlaygroupMemberRequest,
    NOTIF_PLAYGROUPS_ATTRIBUTES_SET, NOTIF_PLAYGROUPS_DESTROY, NOTIF_PLAYGROUPS_JOIN,
    NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE, NOTIF_PLAYGROUPS_LEADER_CHANGE,
    NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET, NOTIF_PLAYGROUPS_MEMBER_JOINED,
    NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE, NOTIF_PLAYGROUPS_MEMBER_REMOVED,
    NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE, NOTIF_PLAYGROUPS_XBOX_SESSION_INFO, PLAYGROUP_CLOSED,
    PLAYGROUP_DESTROY_REASON_DEFAULT, PLAYGROUP_DESTROY_REASON_DISCONNECTED,
    PLAYGROUP_MEMBER_REMOVE_REASON_DEFAULT, PLAYGROUP_MEMBER_REMOVE_REASON_DISCONNECTED,
    PLAYGROUP_MEMBER_REMOVE_REASON_KICKED, PLAYGROUP_OPEN, PLAYGROUP_TOPOLOGY_PEER_HOSTED,
    PLAYGROUP_VOIP_DISABLED, PlaygroupInfo, PlaygroupMemberInfo, SetMemberAttributesRequest,
    SetPlaygroupAttributesRequest, UpdatePlaygroupSessionRequest, build_join_playgroup_response,
    build_notify_attributes_set, build_notify_destroy_playgroup, build_notify_join_controls_change,
    build_notify_join_playgroup, build_notify_leader_change, build_notify_member_attributes_set,
    build_notify_member_joined, build_notify_member_permissions_change,
    build_notify_member_removed, build_notify_xbox_session_info, build_playgroup_census_data,
    parse_leave_playgroup_request, pg_command_name, pg_error_name, pg_notification_name,
    pg_notification_tdf_name,
};

/// Blaze 3.19 `Blaze::Playgroups::JoinPlaygroupRequest`
/// (`PGID: u32`, `PNET: union`, `UKEY[32]`, `USER: v3_19::user_sessions::UserIdentification`).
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

/// Build `Blaze::Playgroups::NotifyJoinPlaygroup` (`6:51`) using a pre-encoded member map helper.
pub fn build_playgroup_attributes_map(
    entries: impl IntoIterator<Item = (String, String)>,
) -> BTreeMap<String, String> {
    entries.into_iter().collect()
}

/// Helper to build a `Blaze::Playgroups::NotifyJoinPlaygroup` `MLST` list value.
pub fn encode_playgroup_member_list(members: &[PlaygroupMemberInfo]) -> TdfValue {
    TdfValue::list(
        WireType::Struct,
        members
            .iter()
            .map(|m| TdfValue::Struct(m.encode_tdf()))
            .collect(),
    )
}
