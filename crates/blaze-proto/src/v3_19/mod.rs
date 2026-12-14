//! Blaze SDK 3.19 (`Fire1`) protocol constants, request parsers, and TDF builders.
//!
//! All definitions in this module are title-neutral EA Blaze 3.19 primitives covering all 12
//! standard Blaze SDK components (including `GpsContentController` `0x001B`) and all 58
//! client-handled async notifications.

pub mod association;
pub mod auth;
pub mod gamemanager;
pub mod gamereporting;
pub mod gps_content;
pub mod locker;
pub mod messaging;
pub mod playgroups;
pub mod redirector;
pub mod stats;
pub mod user_sessions;
pub mod util;

use bytes::Bytes;

use crate::heat2::{Heat2EncodeOptions, TdfStruct, encode_tdf_root_with_options};

/// Framing dialect used by Blaze SDK 3.19 (`Fire1` 12-byte base header + jumbo options).
pub type Blaze319 = crate::Fire1Dialect;

/// Standard EA Blaze 3.19 component IDs.
pub mod component {
    pub const AUTHENTICATION: u16 = 0x0001;
    /// Short alias for [`AUTHENTICATION`].
    pub const AUTH: u16 = AUTHENTICATION;
    pub const GAME_MANAGER: u16 = 0x0004;
    /// Short alias for [`GAME_MANAGER`].
    pub const GAMEMANAGER: u16 = GAME_MANAGER;
    pub const REDIRECTOR: u16 = 0x0005;
    pub const PLAYGROUPS: u16 = 0x0006;
    pub const STATS: u16 = 0x0007;
    pub const UTIL: u16 = 0x0009;
    pub const CLUBS: u16 = 0x000B;
    pub const MESSAGING: u16 = 0x000F;
    pub const LOCKER: u16 = 0x0014;
    pub const ASSOC_LISTS: u16 = 0x0019;
    /// Alias for [`ASSOC_LISTS`].
    pub const ASSOCIATION_LISTS: u16 = ASSOC_LISTS;
    pub const GPS_CONTENT_CONTROLLER: u16 = 0x001B;
    pub const GAME_REPORTING: u16 = 0x001C;
    /// Short alias for [`GAME_REPORTING`].
    pub const GAMEREPORTING: u16 = GAME_REPORTING;
    pub const USER_SESSIONS: u16 = 0x7802;
}

/// Blaze 3.19 `Blaze::ClientPlatformType` enum (`CPLT`, `CPFT`, `PLAT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(i32)]
pub enum ClientPlatformType {
    #[default]
    Invalid = 0,
    Xbl2 = 1,
    Ps3 = 2,
    Wii = 3,
    Pc = 4,
    Android = 5,
    Ios = 6,
    Qnx = 7,
    Common = 8,
    Mobile = 9,
    Native = 0xFFFF,
}

impl ClientPlatformType {
    pub const fn as_i32(self) -> i32 {
        self as i32
    }
}

impl TryFrom<i32> for ClientPlatformType {
    type Error = i32;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Invalid),
            1 => Ok(Self::Xbl2),
            2 => Ok(Self::Ps3),
            3 => Ok(Self::Wii),
            4 => Ok(Self::Pc),
            5 => Ok(Self::Android),
            6 => Ok(Self::Ios),
            7 => Ok(Self::Qnx),
            8 => Ok(Self::Common),
            9 => Ok(Self::Mobile),
            0xFFFF => Ok(Self::Native),
            other => Err(other),
        }
    }
}

/// Standard EA Blaze 3.19 16-bit Fire1 error codes and 32-bit SDK expansion helper.
pub mod error {
    pub const BLAZE_ERR_OK: u16 = 0x0000;
    pub const BLAZE_ERR_SYSTEM: u16 = 0x4001;
    pub const BLAZE_ERR_COMPONENT_NOT_FOUND: u16 = 0x4002;
    pub const BLAZE_ERR_COMMAND_NOT_FOUND: u16 = 0x4003;
    pub const BLAZE_ERR_AUTHENTICATION_REQUIRED: u16 = 0x4004;
    pub const BLAZE_ERR_TIMEOUT: u16 = 0x4005;
    pub const BLAZE_ERR_DISCONNECTED: u16 = 0x4006;
    pub const BLAZE_ERR_DUPLICATE_LOGIN: u16 = 0x4007;
    pub const ERR_UTIL_USS_RECORD_NOT_FOUND: u16 = 0x00C8;
    /// `GAMEMANAGER_ERR_NO_DEDICATED_SERVER_FOUND` (`0x012D`, expands to `0x012D_0004` for comp `4`).
    pub const ERR_GAMEMANAGER_NO_DEDICATED_SERVER_FOUND: u16 = 0x012D;

    /// Client-side Blaze 3.x SDK connection failure error (`0x800D_0000`).
    pub const BLAZE_SDK_ERR_CONNECT_FAILED: u32 = 0x800D_0000;
    /// Client-side Blaze 3.x SDK disconnected error (`0x8021_0000`).
    pub const BLAZE_SDK_ERR_DISCONNECTED: u32 = 0x8021_0000;

    /// Expand a 16-bit Fire1 wire error code + component ID into the 32-bit `BlazeRpcError`
    /// produced by Blaze 3.19 clients:
    /// - `local_code == 0` -> `0` (`ERR_OK`)
    /// - `(local_code & 0x4000) == 0` (component error) -> `((local_code as u32) << 16) | (component_id as u32)`
    /// - `(local_code & 0x4000) != 0` (system error) -> `((local_code as u32) | 0x4000) << 16`
    pub const fn expand_sdk_error(component_id: u16, local_code: u16) -> u32 {
        if local_code == 0 {
            0
        } else if (local_code & 0x4000) == 0 {
            ((local_code as u32) << 16) | (component_id as u32)
        } else {
            ((local_code as u32) | 0x4000) << 16
        }
    }
}

/// Complete registry of all 58 standard Blaze 3.19 async server notifications across all 7
/// notification-dispatching components: `(component_id, notification_id, decoded_tdf_class)`.
pub const ALL_NOTIFICATIONS: [(u16, u16, &str); 58] = [
    // AssociationLists (0x0019) — 1 notification
    (
        component::ASSOC_LISTS,
        association::NOTIF_UPDATE_LIST_MEMBERSHIP,
        "Blaze::Association::UpdateListWithMembersRequest",
    ),
    // GameReporting (0x001C) — 1 notification
    (
        component::GAME_REPORTING,
        gamereporting::NOTIF_RESULT_NOTIFICATION,
        "Blaze::GameReporting::ResultNotification",
    ),
    // Messaging (0x000F) — 1 notification
    (
        component::MESSAGING,
        messaging::NOTIF_MESSAGE,
        "Blaze::Messaging::ServerMessage",
    ),
    // Stats (0x0007) — 2 notifications
    (
        component::STATS,
        stats::NOTIF_GET_STATS_ASYNC,
        "Blaze::Stats::KeyScopedStatValues",
    ),
    (
        component::STATS,
        stats::NOTIF_GET_LEADERBOARD_TREE,
        "Blaze::Stats::LeaderboardTreeNode",
    ),
    // UserSessions (0x7802) — 7 notifications
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_EXTENDED_DATA_UPDATE,
        "Blaze::UserSessionExtendedDataUpdate",
    ),
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_USER_ADDED,
        "Blaze::NotifyUserAdded",
    ),
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_USER_REMOVED,
        "Blaze::NotifyUserRemoved",
    ),
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_DISCONNECTED,
        "Blaze::UserSessionDisconnectReason",
    ),
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_USER_UPDATED,
        "Blaze::UserStatus",
    ),
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_USER_AUTHENTICATED,
        "Blaze::UserSessionLoginInfo",
    ),
    (
        component::USER_SESSIONS,
        user_sessions::NOTIF_USER_UNAUTHENTICATED,
        "Blaze::UserSessionLogoutInfo",
    ),
    // Playgroups (0x0006) — 11 notifications (86 & 87 share NotifyXboxSessionInfo)
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_DESTROY,
        "Blaze::Playgroups::NotifyDestroyPlaygroup",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_JOIN,
        "Blaze::Playgroups::NotifyJoinPlaygroup",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_MEMBER_JOINED,
        "Blaze::Playgroups::NotifyMemberJoinedPlaygroup",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_MEMBER_REMOVED,
        "Blaze::Playgroups::NotifyMemberRemoveFromPlaygroup",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_ATTRIBUTES_SET,
        "Blaze::Playgroups::NotifyPlaygroupAttributesSet",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET,
        "Blaze::Playgroups::NotifyMemberAttributesSet",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_LEADER_CHANGE,
        "Blaze::Playgroups::NotifyLeaderChange",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE,
        "Blaze::Playgroups::NotifyMemberPermissionsChange",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE,
        "Blaze::Playgroups::NotifyJoinControlsChange",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_XBOX_SESSION_INFO,
        "Blaze::Playgroups::NotifyXboxSessionInfo",
    ),
    (
        component::PLAYGROUPS,
        playgroups::NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE,
        "Blaze::Playgroups::NotifyXboxSessionInfo",
    ),
    // GameManager (0x0004) — 35 notifications
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_MATCHMAKING_FAILED,
        "Blaze::GameManager::NotifyMatchmakingFailed",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_MATCHMAKING_ASYNC_STATUS,
        "Blaze::GameManager::NotifyMatchmakingAsyncStatus",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_CREATED,
        "Blaze::GameManager::NotifyGameCreated",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_REMOVED,
        "Blaze::GameManager::NotifyGameRemoved",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_SETUP,
        "Blaze::GameManager::NotifyGameSetup",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_JOINING,
        "Blaze::GameManager::NotifyPlayerJoining",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_JOINING_PLAYER_INIT_CONN,
        "Blaze::GameManager::NotifyGameSetup",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_JOINING_QUEUE,
        "Blaze::GameManager::NotifyPlayerJoining",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_PROMOTED_FROM_QUEUE,
        "Blaze::GameManager::NotifyPlayerJoining",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_CLAIMING_RESERVATION,
        "Blaze::GameManager::NotifyPlayerJoining",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_JOIN_COMPLETED,
        "Blaze::GameManager::NotifyPlayerJoinCompleted",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_REMOVED,
        "Blaze::GameManager::NotifyPlayerRemoved",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_HOST_MIGRATION_FINISHED,
        "Blaze::GameManager::NotifyHostMigrationFinished",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_HOST_MIGRATION_START,
        "Blaze::GameManager::NotifyHostMigrationStart",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLATFORM_HOST_INITIALIZED,
        "Blaze::GameManager::NotifyPlatformHostInitialized",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_ATTRIB_CHANGE,
        "Blaze::GameManager::NotifyGameAttribChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_ATTRIB_CHANGE,
        "Blaze::GameManager::NotifyPlayerAttribChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PLAYER_CUSTOM_DATA_CHANGE,
        "Blaze::GameManager::NotifyPlayerCustomDataChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_STATE_CHANGE,
        "Blaze::GameManager::NotifyGameStateChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_SETTINGS_CHANGE,
        "Blaze::GameManager::NotifyGameSettingsChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_CAPACITY_CHANGE,
        "Blaze::GameManager::NotifyGameCapacityChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_RESET,
        "Blaze::GameManager::NotifyGameReset",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_REPORTING_ID_CHANGE,
        "Blaze::GameManager::NotifyGameReportingIdChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_SESSION_UPDATED,
        "Blaze::GameManager::GameSessionUpdatedNotification",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_PLAYER_STATE_CHANGE,
        "Blaze::GameManager::NotifyGamePlayerStateChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_PLAYER_TEAM_CHANGE,
        "Blaze::GameManager::NotifyGamePlayerTeamChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_TEAM_ID_CHANGE,
        "Blaze::GameManager::NotifyGameTeamIdChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PROCESS_QUEUE,
        "Blaze::GameManager::NotifyProcessQueue",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_PRESENCE_MODE_CHANGED,
        "Blaze::GameManager::NotifyPresenceModeChanged",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_QUEUE_CHANGED,
        "Blaze::GameManager::NotifyQueueChanged",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_RECREATE_REQUESTED,
        "Blaze::GameManager::NotifyGameRecreateRequested",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_LIST_UPDATE,
        "Blaze::GameManager::NotifyGameListUpdate",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_ADMIN_LIST_CHANGE,
        "Blaze::GameManager::NotifyAdminListChange",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_CREATE_DYNAMIC_DEDICATED_SERVER_GAME,
        "Blaze::GameManager::NotifyCreateDynamicDedicatedServerGame",
    ),
    (
        component::GAME_MANAGER,
        gamemanager::NOTIF_GM_GAME_NAME_CHANGE,
        "Blaze::GameManager::NotifyGameNameChange",
    ),
];

/// Look up the exact Blaze 3.19 decoded TDF class name for `(component_id, notif_id)`.
pub fn notification_tdf_name(component_id: u16, notif_id: u16) -> Option<&'static str> {
    ALL_NOTIFICATIONS
        .iter()
        .find(|&&(cid, nid, _)| cid == component_id && nid == notif_id)
        .map(|&(_, _, name)| name)
}

/// DirtySDK `ConnApiClientInfo.iId` / Blaze `GPVH` protocol-version hash.
pub fn dirty_net_hash(s: &str) -> u32 {
    crate::v3_common::dirty_net_hash(s)
}

/// Encode a Blaze 3.19 root [`TdfStruct`] using [`Heat2EncodeOptions::blaze_3_19()`],
/// returning empty [`Bytes`] if encoding exceeds codec limits.
pub fn encode_tdf(body: &TdfStruct) -> Bytes {
    encode_tdf_root_with_options(body, Heat2EncodeOptions::blaze_3_19()).unwrap_or_default()
}

/// Decode a Blaze 3.19 top-level Heat2 TDF payload directly into a [`TdfStruct`].
///
/// An empty payload returns an empty [`TdfStruct`].
pub fn decode_tdf(bytes: &[u8]) -> Result<TdfStruct, crate::error::WireError> {
    crate::v3_common::decode_tdf(bytes)
}
