//! Blaze 3.15 `GameManager` (`0x0004`) ID catalogs, enum constants, and bitfields.

pub const ENTITY_TYPE_GAME: u16 = 1;
pub const MATCH_ANY_PROTOCOL: &str = "match_any_protocol";
pub const DEFAULT_MATCHMAKING_DURATION_MS: u32 = 30_000;
pub const DEFAULT_LIST_CONFIG_NAME: &str = "default";
pub const DEDICATED_HOST_SLOT_ID: u8 = 0;
pub const DEFAULT_INVALID_USER_SESSION_ID: u32 = u32::MAX;
pub const DEFAULT_INVALID_SLOT_ID: u8 = 0xFF;
pub const DEFAULT_ANY_TEAM_ID: u16 = 0xFFFF;

macro_rules! define_id_catalog {
    (
        type = $ty:ty,
        all = $all_const:ident,
        name_fn = $name_fn:ident,
        fallback = $fallback:literal,
        entries = [
            $($const_name:ident = $val:expr => $label:literal),* $(,)?
        ]
    ) => {
        pub const $all_const: [$ty; [$($const_name),*].len()] = [$($const_name),*];
        define_id_catalog! {
            type = $ty,
            name_fn = $name_fn,
            fallback = $fallback,
            entries = [ $($const_name = $val => $label),* ]
        }
    };
    (
        type = $ty:ty,
        name_fn = $name_fn:ident,
        fallback = $fallback:literal,
        entries = [
            $($const_name:ident = $val:expr => $label:literal),* $(,)?
        ]
    ) => {
        $(pub const $const_name: $ty = $val;)*

        pub fn $name_fn(id: $ty) -> &'static str {
            match id {
                $($const_name => $label,)*
                _ => $fallback,
            }
        }
    };
}

// All 46 Blaze 3.15 GameManager (0x0004) RPC command IDs.
define_id_catalog! {
    type = u16,
    all = ALL_GM_COMMANDS,
    name_fn = gm_command_name,
    fallback = "unknownGameManagerCommand",
    entries = [
        CMD_GM_CREATE_GAME = 1 => "createGame",
        CMD_GM_DESTROY_GAME = 2 => "destroyGame",
        CMD_GM_ADVANCE_GAME_STATE = 3 => "advanceGameState",
        CMD_GM_SET_GAME_SETTINGS = 4 => "setGameSettings",
        CMD_GM_SET_PLAYER_CAPACITY = 5 => "setPlayerCapacity",
        CMD_GM_SET_PRESENCE_MODE = 6 => "setPresenceMode",
        CMD_GM_SET_GAME_ATTRIBUTES = 7 => "setGameAttributes",
        CMD_GM_SET_PLAYER_ATTRIBUTES = 8 => "setPlayerAttributes",
        CMD_GM_JOIN_GAME = 9 => "joinGame",
        CMD_GM_REMOVE_PLAYER = 11 => "removePlayer",
        CMD_GM_START_MATCHMAKING = 13 => "startMatchmaking",
        CMD_GM_CANCEL_MATCHMAKING = 14 => "cancelMatchmaking",
        CMD_GM_FINALIZE_GAME_CREATION = 15 => "finalizeGameCreation",
        CMD_GM_LIST_GAMES = 17 => "listGames",
        CMD_GM_SET_PLAYER_CUSTOM_DATA = 18 => "setPlayerCustomData",
        CMD_GM_REPLAY_GAME = 19 => "replayGame",
        CMD_GM_RETURN_DEDICATED_SERVER_TO_POOL = 20 => "returnDedicatedServerToPool",
        CMD_GM_JOIN_GAME_BY_GROUP = 21 => "joinGameByGroup",
        CMD_GM_LEAVE_GAME_BY_GROUP = 22 => "leaveGameByGroup",
        CMD_GM_MIGRATE_GAME = 23 => "migrateGame",
        CMD_GM_UPDATE_GAME_HOST_MIGRATION_STATUS = 24 => "updateGameHostMigrationStatus",
        CMD_GM_RESET_DEDICATED_SERVER = 25 => "resetDedicatedServer",
        CMD_GM_UPDATE_GAME_SESSION = 26 => "updateGameSession",
        CMD_GM_BAN_PLAYER = 27 => "banPlayer",
        CMD_GM_UPDATE_MESH_CONNECTION = 29 => "updateMeshConnection",
        CMD_GM_REMOVE_PLAYER_FROM_BANNED_LIST = 31 => "removePlayerFromBannedList",
        CMD_GM_CLEAR_BANNED_LIST = 32 => "clearBannedList",
        CMD_GM_GET_BANNED_LIST = 33 => "getBannedList",
        CMD_GM_ADD_QUEUED_PLAYER_TO_GAME = 38 => "addQueuedPlayerToGame",
        CMD_GM_UPDATE_GAME_NAME = 39 => "updateGameName",
        CMD_GM_EJECT_HOST = 40 => "ejectHost",
        CMD_GM_GET_GAME_LIST_SNAPSHOT = 100 => "getGameListSnapshot",
        CMD_GM_GET_GAME_LIST_SUBSCRIPTION = 101 => "getGameListSubscription",
        CMD_GM_DESTROY_GAME_LIST = 102 => "destroyGameList",
        CMD_GM_GET_FULL_GAME_DATA = 103 => "getFullGameData",
        CMD_GM_GET_MATCHMAKING_CONFIG = 104 => "getMatchmakingConfig",
        CMD_GM_GET_GAME_DATA_FROM_ID = 105 => "getGameDataFromId",
        CMD_GM_ADD_ADMIN_PLAYER = 106 => "addAdminPlayer",
        CMD_GM_REMOVE_ADMIN_PLAYER = 107 => "removeAdminPlayer",
        CMD_GM_SET_PLAYER_TEAM = 108 => "setPlayerTeam",
        CMD_GM_CHANGE_GAME_TEAM_ID = 109 => "changeGameTeamId",
        CMD_GM_MIGRATE_ADMIN_PLAYER = 110 => "migrateAdminPlayer",
        CMD_GM_GET_USER_SET_GAME_LIST_SUBSCRIPTION = 111 => "getUserSetGameListSubscription",
        CMD_GM_SWAP_PLAYERS_TEAM = 112 => "swapPlayersTeam",
        CMD_GM_REGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR = 150 => "registerDynamicDedicatedServerCreator",
        CMD_GM_UNREGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR = 151 => "unregisterDynamicDedicatedServerCreator",
    ]
}

// All 34 Blaze 3.15 GameManager (0x0004) notification IDs.
define_id_catalog! {
    type = u16,
    all = ALL_GM_NOTIFICATIONS,
    name_fn = gm_notification_name,
    fallback = "UnknownGameManagerNotification",
    entries = [
        NOTIF_GM_MATCHMAKING_FAILED = 10 => "NotifyMatchmakingFailed",
        NOTIF_GM_MATCHMAKING_ASYNC_STATUS = 12 => "NotifyMatchmakingAsyncStatus",
        NOTIF_GM_GAME_CREATED = 15 => "NotifyGameCreated",
        NOTIF_GM_GAME_REMOVED = 16 => "NotifyGameRemoved",
        NOTIF_GM_GAME_SETUP = 20 => "NotifyGameSetup",
        NOTIF_GM_PLAYER_JOINING = 21 => "NotifyPlayerJoining",
        NOTIF_GM_JOINING_PLAYER_INIT_CONN = 22 => "NotifyJoiningPlayerInitiateConnections",
        NOTIF_GM_PLAYER_JOINING_QUEUE = 23 => "NotifyPlayerJoiningQueue",
        NOTIF_GM_PLAYER_PROMOTED_FROM_QUEUE = 24 => "NotifyPlayerPromotedFromQueue",
        NOTIF_GM_PLAYER_CLAIMING_RESERVATION = 25 => "NotifyPlayerClaimingReservation",
        NOTIF_GM_PLAYER_JOIN_COMPLETED = 30 => "NotifyPlayerJoinCompleted",
        NOTIF_GM_PLAYER_REMOVED = 40 => "NotifyPlayerRemoved",
        NOTIF_GM_HOST_MIGRATION_FINISHED = 60 => "NotifyHostMigrationFinished",
        NOTIF_GM_HOST_MIGRATION_START = 70 => "NotifyHostMigrationStart",
        NOTIF_GM_PLATFORM_HOST_INITIALIZED = 71 => "NotifyPlatformHostInitialized",
        NOTIF_GM_GAME_ATTRIB_CHANGE = 80 => "NotifyGameAttribChange",
        NOTIF_GM_PLAYER_ATTRIB_CHANGE = 90 => "NotifyPlayerAttribChange",
        NOTIF_GM_PLAYER_CUSTOM_DATA_CHANGE = 95 => "NotifyPlayerCustomDataChange",
        NOTIF_GM_GAME_STATE_CHANGE = 100 => "NotifyGameStateChange",
        NOTIF_GM_GAME_SETTINGS_CHANGE = 110 => "NotifyGameSettingsChange",
        NOTIF_GM_GAME_CAPACITY_CHANGE = 111 => "NotifyGameCapacityChange",
        NOTIF_GM_GAME_RESET = 112 => "NotifyGameReset",
        NOTIF_GM_GAME_REPORTING_ID_CHANGE = 113 => "NotifyGameReportingIdChange",
        NOTIF_GM_GAME_SESSION_UPDATED = 115 => "NotifyGameSessionUpdated",
        NOTIF_GM_GAME_PLAYER_STATE_CHANGE = 116 => "NotifyGamePlayerStateChange",
        NOTIF_GM_GAME_PLAYER_TEAM_CHANGE = 117 => "NotifyGamePlayerTeamChange",
        NOTIF_GM_GAME_TEAM_ID_CHANGE = 118 => "NotifyGameTeamIdChange",
        NOTIF_GM_PROCESS_QUEUE = 119 => "NotifyProcessQueue",
        NOTIF_GM_PRESENCE_MODE_CHANGED = 120 => "NotifyPresenceModeChanged",
        NOTIF_GM_GAME_PLAYER_QUEUE_POSITION_CHANGE = 121 => "NotifyGamePlayerQueuePositionChange",
        NOTIF_GM_GAME_LIST_UPDATE = 201 => "NotifyGameListUpdate",
        NOTIF_GM_ADMIN_LIST_CHANGE = 202 => "NotifyAdminListChange",
        NOTIF_GM_CREATE_DYNAMIC_DEDICATED_SERVER_GAME = 220 => "NotifyCreateDynamicDedicatedServerGame",
        NOTIF_GM_GAME_NAME_CHANGE = 230 => "NotifyGameNameChange",
    ]
}

/// Exact decoded TDF class name for each `GameManager` (`0x0004`) notification ID.
///
/// Reflects Blaze 3.15 reused notification TDFs (`20`/`22` -> `NotifyGameSetup`;
/// `21`/`23`/`24`/`25` -> `NotifyPlayerJoining`; `115` -> `GameSessionUpdatedNotification`).
pub fn gm_notification_tdf_name(id: u16) -> &'static str {
    match id {
        NOTIF_GM_MATCHMAKING_FAILED => "Blaze::GameManager::NotifyMatchmakingFailed",
        NOTIF_GM_MATCHMAKING_ASYNC_STATUS => "Blaze::GameManager::NotifyMatchmakingAsyncStatus",
        NOTIF_GM_GAME_CREATED => "Blaze::GameManager::NotifyGameCreated",
        NOTIF_GM_GAME_REMOVED => "Blaze::GameManager::NotifyGameRemoved",
        NOTIF_GM_GAME_SETUP | NOTIF_GM_JOINING_PLAYER_INIT_CONN => {
            "Blaze::GameManager::NotifyGameSetup"
        }
        NOTIF_GM_PLAYER_JOINING
        | NOTIF_GM_PLAYER_JOINING_QUEUE
        | NOTIF_GM_PLAYER_PROMOTED_FROM_QUEUE
        | NOTIF_GM_PLAYER_CLAIMING_RESERVATION => "Blaze::GameManager::NotifyPlayerJoining",
        NOTIF_GM_PLAYER_JOIN_COMPLETED => "Blaze::GameManager::NotifyPlayerJoinCompleted",
        NOTIF_GM_PLAYER_REMOVED => "Blaze::GameManager::NotifyPlayerRemoved",
        NOTIF_GM_HOST_MIGRATION_FINISHED => "Blaze::GameManager::NotifyHostMigrationFinished",
        NOTIF_GM_HOST_MIGRATION_START => "Blaze::GameManager::NotifyHostMigrationStart",
        NOTIF_GM_PLATFORM_HOST_INITIALIZED => "Blaze::GameManager::NotifyPlatformHostInitialized",
        NOTIF_GM_GAME_ATTRIB_CHANGE => "Blaze::GameManager::NotifyGameAttribChange",
        NOTIF_GM_PLAYER_ATTRIB_CHANGE => "Blaze::GameManager::NotifyPlayerAttribChange",
        NOTIF_GM_PLAYER_CUSTOM_DATA_CHANGE => "Blaze::GameManager::NotifyPlayerCustomDataChange",
        NOTIF_GM_GAME_STATE_CHANGE => "Blaze::GameManager::NotifyGameStateChange",
        NOTIF_GM_GAME_SETTINGS_CHANGE => "Blaze::GameManager::NotifyGameSettingsChange",
        NOTIF_GM_GAME_CAPACITY_CHANGE => "Blaze::GameManager::NotifyGameCapacityChange",
        NOTIF_GM_GAME_RESET => "Blaze::GameManager::NotifyGameReset",
        NOTIF_GM_GAME_REPORTING_ID_CHANGE => "Blaze::GameManager::NotifyGameReportingIdChange",
        NOTIF_GM_GAME_SESSION_UPDATED => "Blaze::GameManager::GameSessionUpdatedNotification",
        NOTIF_GM_GAME_PLAYER_STATE_CHANGE => "Blaze::GameManager::NotifyGamePlayerStateChange",
        NOTIF_GM_GAME_PLAYER_TEAM_CHANGE => "Blaze::GameManager::NotifyGamePlayerTeamChange",
        NOTIF_GM_GAME_TEAM_ID_CHANGE => "Blaze::GameManager::NotifyGameTeamIdChange",
        NOTIF_GM_PROCESS_QUEUE => "Blaze::GameManager::NotifyProcessQueue",
        NOTIF_GM_PRESENCE_MODE_CHANGED => "Blaze::GameManager::NotifyPresenceModeChanged",
        NOTIF_GM_GAME_PLAYER_QUEUE_POSITION_CHANGE => {
            "Blaze::GameManager::NotifyGamePlayerQueuePositionChange"
        }
        NOTIF_GM_GAME_LIST_UPDATE => "Blaze::GameManager::NotifyGameListUpdate",
        NOTIF_GM_ADMIN_LIST_CHANGE => "Blaze::GameManager::NotifyAdminListChange",
        NOTIF_GM_CREATE_DYNAMIC_DEDICATED_SERVER_GAME => {
            "Blaze::GameManager::NotifyCreateDynamicDedicatedServerGame"
        }
        NOTIF_GM_GAME_NAME_CHANGE => "Blaze::GameManager::NotifyGameNameChange",
        _ => "UnknownGameManagerNotificationTdf",
    }
}

// All 79 Blaze 3.15 GameManager / GameBrowser component error codes.
define_id_catalog! {
    type = u16,
    all = ALL_GM_ERRORS,
    name_fn = gm_error_name,
    fallback = "GAMEMANAGER_ERR_UNKNOWN",
    entries = [
        ERR_GM_INVALID_GAME_SETTINGS = 0x0001 => "GAMEMANAGER_ERR_INVALID_GAME_SETTINGS",
        ERR_GM_INVALID_GAME_ID = 0x0002 => "GAMEMANAGER_ERR_INVALID_GAME_ID",
        ERR_GM_JOIN_METHOD_NOT_SUPPORTED = 0x0003 => "GAMEMANAGER_ERR_JOIN_METHOD_NOT_SUPPORTED",
        ERR_GM_GAME_FULL = 0x0004 => "GAMEMANAGER_ERR_GAME_FULL",
        ERR_GM_INVALID_GAME_STATE_TRANSITION = 0x0005 => "GAMEMANAGER_ERR_INVALID_GAME_STATE_TRANSITION",
        ERR_GM_INVALID_GAME_STATE_ACTION = 0x0006 => "GAMEMANAGER_ERR_INVALID_GAME_STATE_ACTION",
        ERR_GM_FAILED_IN_GAME_DESTROY = 0x0007 => "GAMEMANAGER_ERR_FAILED_IN_GAME_DESTROY",
        ERR_GM_QUEUE_FULL = 0x0008 => "GAMEMANAGER_ERR_QUEUE_FULL",
        ERR_GM_INVALID_GAME_ENTRY_CRITERIA = 0x0009 => "GAMEMANAGER_ERR_INVALID_GAME_ENTRY_CRITERIA",
        ERR_GM_GAME_PROTOCOL_VERSION_MISMATCH = 0x000A => "GAMEMANAGER_ERR_GAME_PROTOCOL_VERSION_MISMATCH",
        ERR_GM_GAME_IN_PROGRESS = 0x000B => "GAMEMANAGER_ERR_GAME_IN_PROGRESS",
        ERR_GM_RESERVED_GAME_ID_INVALID = 0x000C => "GAMEMANAGER_ERR_RESERVED_GAME_ID_INVALID",
        ERR_GM_INVALID_JOIN_METHOD = 0x000D => "GAMEMANAGER_ERR_INVALID_JOIN_METHOD",
        ERR_GM_SLOT_OCCUPIED = 0x000E => "GAMEMANAGER_ERR_SLOT_OCCUPIED",
        ERR_GM_NOT_VIRTUAL_GAME = 0x000F => "GAMEMANAGER_ERR_NOT_VIRTUAL_GAME",
        ERR_GM_NOT_TOPOLOGY_HOST = 0x0010 => "GAMEMANAGER_ERR_NOT_TOPOLOGY_HOST",
        ERR_GM_PERMISSION_DENIED = 0x001E => "GAMEMANAGER_ERR_PERMISSION_DENIED",
        ERR_GM_ALREADY_ADMIN = 0x001F => "GAMEMANAGER_ERR_ALREADY_ADMIN",
        ERR_GM_NOT_IN_ADMIN_LIST = 0x0020 => "GAMEMANAGER_ERR_NOT_IN_ADMIN_LIST",
        ERR_GM_DEDICATED_SERVER_HOST = 0x0021 => "GAMEMANAGER_ERR_DEDICATED_SERVER_HOST",
        ERR_GM_INVALID_QUEUE_METHOD = 0x0032 => "GAMEMANAGER_ERR_INVALID_QUEUE_METHOD",
        ERR_GM_PLAYER_NOT_IN_QUEUE = 0x0033 => "GAMEMANAGER_ERR_PLAYER_NOT_IN_QUEUE",
        ERR_GM_DEQUEUE_WHILE_MIGRATING = 0x0034 => "GAMEMANAGER_ERR_DEQUEUE_WHILE_MIGRATING",
        ERR_GM_DEQUEUE_WHILE_IN_PROGRESS = 0x0035 => "GAMEMANAGER_ERR_DEQUEUE_WHILE_IN_PROGRESS",
        ERR_GM_PLAYER_NOT_FOUND = 0x0065 => "GAMEMANAGER_ERR_PLAYER_NOT_FOUND",
        ERR_GM_ALREADY_GAME_MEMBER = 0x0067 => "GAMEMANAGER_ERR_ALREADY_GAME_MEMBER",
        ERR_GM_REMOVE_PLAYER_FAILED = 0x0068 => "GAMEMANAGER_ERR_REMOVE_PLAYER_FAILED",
        ERR_GM_INVALID_PLAYER_PASSEDIN = 0x006B => "GAMEMANAGER_ERR_INVALID_PLAYER_PASSEDIN",
        ERR_GM_JOIN_PLAYER_FAILED = 0x006C => "GAMEMANAGER_ERR_JOIN_PLAYER_FAILED",
        ERR_GM_PLAYER_BANNED = 0x006E => "GAMEMANAGER_ERR_PLAYER_BANNED",
        ERR_GM_GAME_ENTRY_CRITERIA_FAILED = 0x006F => "GAMEMANAGER_ERR_GAME_ENTRY_CRITERIA_FAILED",
        ERR_GM_ALREADY_IN_QUEUE = 0x0070 => "GAMEMANAGER_ERR_ALREADY_IN_QUEUE",
        ERR_GM_ENFORCING_SINGLE_GROUP_JOINS = 0x0071 => "GAMEMANAGER_ERR_ENFORCING_SINGLE_GROUP_JOINS",
        ERR_GM_BANNED_PLAYER_NOT_FOUND = 0x0072 => "GAMEMANAGER_ERR_BANNED_PLAYER_NOT_FOUND",
        ERR_GM_BANNED_LIST_MAX = 0x0073 => "GAMEMANAGER_ERR_BANNED_LIST_MAX",
        ERR_GM_RESERVATION_ALREADY_EXISTS = 0x0078 => "GAMEMANAGER_ERR_RESERVATION_ALREADY_EXISTS",
        ERR_GM_NO_RESERVATION_FOUND = 0x0079 => "GAMEMANAGER_ERR_NO_RESERVATION_FOUND",
        ERR_GM_INVALID_GAME_ENTRY_TYPE = 0x007A => "GAMEMANAGER_ERR_INVALID_GAME_ENTRY_TYPE",
        ERR_GM_INVALID_GROUP_ID = 0x0097 => "GAMEMANAGER_ERR_INVALID_GROUP_ID",
        ERR_GM_PLAYER_NOT_IN_GROUP = 0x0098 => "GAMEMANAGER_ERR_PLAYER_NOT_IN_GROUP",
        ERR_GM_INVALID_MATCHMAKING_CRITERIA = 0x00C8 => "GAMEMANAGER_ERR_INVALID_MATCHMAKING_CRITERIA",
        ERR_GM_UNKNOWN_MATCHMAKING_SESSION_ID = 0x00C9 => "GAMEMANAGER_ERR_UNKNOWN_MATCHMAKING_SESSION_ID",
        ERR_GM_NOT_MATCHMAKING_SESSION_OWNER = 0x00CA => "GAMEMANAGER_ERR_NOT_MATCHMAKING_SESSION_OWNER",
        ERR_GM_MATCHMAKING_NO_JOINABLE_GAMES = 0x00CB => "GAMEMANAGER_ERR_MATCHMAKING_NO_JOINABLE_GAMES",
        ERR_GM_MATCHMAKING_USERSESSION_NOT_FOUND = 0x00CD => "GAMEMANAGER_ERR_MATCHMAKING_USERSESSION_NOT_FOUND",
        ERR_GM_MATCHMAKING_EXCEEDED_MAX_REQUESTS = 0x00CE => "GAMEMANAGER_ERR_MATCHMAKING_EXCEEDED_MAX_REQUESTS",
        ERR_GM_PLAYER_CAPACITY_TOO_SMALL = 0x00E6 => "GAMEMANAGER_ERR_PLAYER_CAPACITY_TOO_SMALL",
        ERR_GM_PLAYER_CAPACITY_TOO_LARGE = 0x00E7 => "GAMEMANAGER_ERR_PLAYER_CAPACITY_TOO_LARGE",
        ERR_GM_PLAYER_CAPACITY_IS_ZERO = 0x00E8 => "GAMEMANAGER_ERR_PLAYER_CAPACITY_IS_ZERO",
        ERR_GM_MAX_PLAYER_CAPACITY_TOO_LARGE = 0x00E9 => "GAMEMANAGER_ERR_MAX_PLAYER_CAPACITY_TOO_LARGE",
        ERR_GM_INVALID_TEAM_CAPACITIES_VECTOR_SIZE = 0x00FA => "GAMEMANAGER_ERR_INVALID_TEAM_CAPACITIES_VECTOR_SIZE",
        ERR_GM_DUPLICATE_TEAM_CAPACITY = 0x00FB => "GAMEMANAGER_ERR_DUPLICATE_TEAM_CAPACITY",
        ERR_GM_INVALID_TEAM_ID_IN_TEAM_CAPACITIES_VECTOR = 0x00FC => "GAMEMANAGER_ERR_INVALID_TEAM_ID_IN_TEAM_CAPACITIES_VECTOR",
        ERR_GM_TEAM_NOT_ALLOWED = 0x00FD => "GAMEMANAGER_ERR_TEAM_NOT_ALLOWED",
        ERR_GM_TOTAL_TEAM_CAPACITY_INVALID = 0x00FE => "GAMEMANAGER_ERR_TOTAL_TEAM_CAPACITY_INVALID",
        ERR_GM_TEAM_FULL = 0x00FF => "GAMEMANAGER_ERR_TEAM_FULL",
        ERR_GM_TEAMS_DISABLED = 0x0100 => "GAMEMANAGER_ERR_TEAMS_DISABLED",
        ERR_GM_INVALID_TEAM_CAPACITY = 0x0101 => "GAMEMANAGER_ERR_INVALID_TEAM_CAPACITY",
        ERR_GM_NO_DEDICATED_SERVER_FOUND = 0x012D => "GAMEMANAGER_ERR_NO_DEDICATED_SERVER_FOUND",
        ERR_GM_DEDICATED_SERVER_ONLY_ACTION = 0x012E => "GAMEMANAGER_ERR_DEDICATED_SERVER_ONLY_ACTION",
        ERR_GM_DEDICATED_SERVER_HOST_CANNOT_JOIN = 0x012F => "GAMEMANAGER_ERR_DEDICATED_SERVER_HOST_CANNOT_JOIN",
        ERR_GM_MACHINE_ID_LIST_EMPTY = 0x0130 => "GAMEMANAGER_ERR_MACHINE_ID_LIST_EMPTY",
        ERR_GM_DYNAMIC_GAME_CREATION_TIMED_OUT = 0x0131 => "GAMEMANAGER_ERR_DYNAMIC_GAME_CREATION_TIMED_OUT",
        ERR_GM_DYNAMIC_GAME_CREATION_FAILED_NO_CAPACITY = 0x0132 => "GAMEMANAGER_ERR_DYNAMIC_GAME_CREATION_FAILED_NO_CAPACITY",
        ERR_GM_DYNAMIC_DEDICATED_SERVER_MODE_CONFLICT = 0x0133 => "GAMEMANAGER_ERR_DYNAMIC_DEDICATED_SERVER_MODE_CONFLICT",
        ERR_GB_INVALID_CRITERIA = 0x0191 => "GAMEBROWSER_ERR_INVALID_CRITERIA",
        ERR_GB_INVALID_CAPACITY = 0x0192 => "GAMEBROWSER_ERR_INVALID_CAPACITY",
        ERR_GB_INVALID_LIST_ID = 0x0193 => "GAMEBROWSER_ERR_INVALID_LIST_ID",
        ERR_GB_NOT_LIST_OWNER = 0x0194 => "GAMEBROWSER_ERR_NOT_LIST_OWNER",
        ERR_GB_INVALID_LIST_CONFIG_NAME = 0x0195 => "GAMEBROWSER_ERR_INVALID_LIST_CONFIG_NAME",
        ERR_GB_CANNOT_GET_USERSET = 0x0196 => "GAMEBROWSER_ERR_CANNOT_GET_USERSET",
        ERR_GM_GAME_CAPACITY_TOO_SMALL = 0x01F6 => "GAMEMANAGER_ERR_GAME_CAPACITY_TOO_SMALL",
        ERR_GM_INVALID_ACTION_FOR_GROUP = 0x01F7 => "GAMEMANAGER_ERR_INVALID_ACTION_FOR_GROUP",
        ERR_GM_NOT_PLATFORM_HOST = 0x01F8 => "GAMEMANAGER_ERR_NOT_PLATFORM_HOST",
        ERR_GM_MIGRATION_NOT_SUPPORTED = 0x01F9 => "GAMEMANAGER_ERR_MIGRATION_NOT_SUPPORTED",
        ERR_GM_INVALID_NEWHOST = 0x01FA => "GAMEMANAGER_ERR_INVALID_NEWHOST",
        ERR_GM_USER_NOT_IN_ANY_GAME = 0x01FB => "GAMEMANAGER_ERR_USER_NOT_IN_ANY_GAME",
        ERR_GM_INVALID_PERSISTED_GAME_ID_OR_SECRET = 0x01FC => "GAMEMANAGER_ERR_INVALID_PERSISTED_GAME_ID_OR_SECRET",
        ERR_GM_PERSISTED_GAME_ID_IN_USE = 0x01FD => "GAMEMANAGER_ERR_PERSISTED_GAME_ID_IN_USE",
    ]
}

// `Blaze::GameManager::GameState`.
define_id_catalog! {
    type = i64,
    name_fn = game_state_name,
    fallback = "UNKNOWN_GAME_STATE",
    entries = [
        GAME_STATE_NEW = 0 => "NEW_STATE",
        GAME_STATE_INITIALIZING = 1 => "INITIALIZING",
        GAME_STATE_VIRTUAL = 2 => "VIRTUAL",
        GAME_STATE_PRE_GAME = 0x82 => "PRE_GAME",
        GAME_STATE_IN_GAME = 0x83 => "IN_GAME",
        GAME_STATE_POST_GAME = 4 => "POST_GAME",
        GAME_STATE_MIGRATING = 5 => "MIGRATING",
        GAME_STATE_DESTRUCTING = 6 => "DESTRUCTING",
        GAME_STATE_RESETABLE = 7 => "RESETABLE",
        GAME_STATE_REPLAY_SETUP = 8 => "REPLAY_SETUP",
    ]
}

// `Blaze::GameManager::PlayerState`.
define_id_catalog! {
    type = i64,
    name_fn = player_state_name,
    fallback = "UNKNOWN_PLAYER_STATE",
    entries = [
        PLAYER_STATE_RESERVED = 0 => "RESERVED",
        PLAYER_STATE_QUEUED = 1 => "QUEUED",
        PLAYER_STATE_ACTIVE_CONNECTING = 2 => "ACTIVE_CONNECTING",
        PLAYER_STATE_ACTIVE_MIGRATING = 3 => "ACTIVE_MIGRATING",
        PLAYER_STATE_ACTIVE_CONNECTED = 4 => "ACTIVE_CONNECTED",
        PLAYER_STATE_ACTIVE_KICK_PENDING = 5 => "ACTIVE_KICK_PENDING",
    ]
}

/// `Blaze::GameNetworkTopology`.
pub const TOPOLOGY_CLIENT_SERVER_PEER_HOSTED: i64 = 0;
pub const TOPOLOGY_CLIENT_SERVER_DEDICATED: i64 = 1;
pub const TOPOLOGY_PEER_TO_PEER_FULL_MESH: i64 = 0x82;
pub const TOPOLOGY_PEER_TO_PEER_PARTIAL_MESH: i64 = 0x83;
pub const TOPOLOGY_PEER_TO_PEER_DIRTYCAST_FAILOVER: i64 = 0x84;

pub const VOIP_DISABLED: i64 = 0;
pub const VOIP_DEDICATED_SERVER: i64 = 1;
pub const VOIP_PEER_TO_PEER: i64 = 2;

pub const PRESENCE_MODE_NONE: i64 = 0;
pub const PRESENCE_MODE_STANDARD: i64 = 1;
pub const PRESENCE_MODE_PRIVATE: i64 = 2;

pub const NAT_TYPE_OPEN: i64 = 0;
pub const NAT_TYPE_MODERATE: i64 = 1;
pub const NAT_TYPE_STRICT_SEQUENTIAL: i64 = 2;
pub const NAT_TYPE_STRICT: i64 = 3;
pub const NAT_TYPE_UNKNOWN: i64 = 4;

pub const UPNP_UNKNOWN: i64 = 0;
pub const UPNP_FOUND: i64 = 1;
pub const UPNP_ENABLED: i64 = 2;

pub const CLIENT_TYPE_GAMEPLAY_USER: i64 = 0;
pub const CLIENT_TYPE_HTTP_USER: i64 = 1;
pub const CLIENT_TYPE_DEDICATED_SERVER: i64 = 2;
pub const CLIENT_TYPE_TOOLS: i64 = 3;

pub const SLOT_PUBLIC: i64 = 0;
pub const SLOT_PRIVATE: i64 = 1;
pub const MAX_SLOT_TYPE: i64 = 2;

pub const GAME_ENTRY_TYPE_DIRECT: i64 = 0;
pub const GAME_ENTRY_TYPE_MAKE_RESERVATION: i64 = 1;
pub const GAME_ENTRY_TYPE_CLAIM_RESERVATION: i64 = 2;

pub const JOIN_BY_BROWSING: i64 = 1;
pub const JOIN_BY_MATCHMAKING: i64 = 2;
pub const JOIN_BY_INVITES: i64 = 4;
pub const JOIN_BY_PLAYER: i64 = 8;
pub const SYS_JOIN_BY_BROWSING: i64 = 15;
pub const SYS_JOIN_BY_MATCHMAKING: i64 = 16;
pub const SYS_JOIN_BY_INVITES: i64 = 32;
pub const SYS_JOIN_BY_PLAYER: i64 = 64;

pub const JOIN_STATE_JOINED_GAME: i64 = 0;
pub const JOIN_STATE_IN_QUEUE: i64 = 1;
pub const JOIN_STATE_GROUP_PARTIALLY_JOINED: i64 = 2;

pub const CONN_STATUS_DISCONNECTED: i64 = 0;
pub const CONN_STATUS_ESTABLISHING: i64 = 1;
pub const CONN_STATUS_CONNECTED: i64 = 2;

pub const MM_RESULT_SUCCESS_CREATED_GAME: i64 = 0;
pub const MM_RESULT_SUCCESS_JOINED_NEW_GAME: i64 = 1;
pub const MM_RESULT_SUCCESS_JOINED_EXISTING_GAME: i64 = 2;
pub const MM_RESULT_SESSION_TIMED_OUT: i64 = 3;
pub const MM_RESULT_SESSION_CANCELED: i64 = 4;
pub const MM_RESULT_SESSION_TERMINATED: i64 = 5;
pub const MM_RESULT_SESSION_ERROR_GAME_SETUP_FAILED: i64 = 6;

pub const PLAYER_REMOVED_JOIN_TIMEOUT: i64 = 0;
pub const PLAYER_REMOVED_CONN_LOST: i64 = 1;
pub const PLAYER_REMOVED_BLAZESERVER_CONN_LOST: i64 = 2;
pub const PLAYER_REMOVED_MIGRATION_FAILED: i64 = 3;
pub const PLAYER_REMOVED_GAME_DESTROYED: i64 = 4;
pub const PLAYER_REMOVED_GAME_ENDED: i64 = 5;
pub const PLAYER_REMOVED_PLAYER_LEFT: i64 = 6;
pub const PLAYER_REMOVED_GROUP_LEFT: i64 = 7;
pub const PLAYER_REMOVED_KICKED: i64 = 8;
pub const PLAYER_REMOVED_KICKED_WITH_BAN: i64 = 9;
pub const PLAYER_REMOVED_JOIN_FROM_QUEUE_FAILED: i64 = 10;
pub const PLAYER_REMOVED_RESERVATION_TIMEOUT: i64 = 11;
pub const PLAYER_REMOVED_HOST_EJECTED: i64 = 12;

pub const GAME_DESTROY_SYS_GAME_ENDING: i64 = 0;
pub const GAME_DESTROY_SYS_CREATION_FAILED: i64 = 1;
pub const GAME_DESTROY_HOST_LEAVING: i64 = 2;
pub const GAME_DESTROY_HOST_INJECTION: i64 = 3;
pub const GAME_DESTROY_HOST_EJECTION: i64 = 4;
pub const GAME_DESTROY_LOCAL_PLAYER_LEAVING: i64 = 5;
pub const GAME_DESTROY_TITLE_REASON_BASE: i64 = 6;

pub const HOST_MIGRATION_TOPOLOGY: i64 = 0;
pub const HOST_MIGRATION_PLATFORM: i64 = 1;
pub const HOST_MIGRATION_TOPOLOGY_AND_PLATFORM: i64 = 2;

pub const DATALESS_CREATE_GAME: i64 = 0;
pub const DATALESS_JOIN_GAME: i64 = 1;
pub const DATALESS_INDIRECT_JOIN_FROM_QUEUE: i64 = 2;
pub const DATALESS_INDIRECT_JOIN_FROM_RESERVATION: i64 = 3;
pub const DATALESS_HOST_INJECTION: i64 = 4;

pub const GM_ADMIN_ADDED: i64 = 0;
pub const GM_ADMIN_REMOVED: i64 = 1;
pub const GM_ADMIN_MIGRATED: i64 = 2;

pub const RANKED_PREF_UNRANKED: i64 = 1;
pub const RANKED_PREF_RANKED: i64 = 2;
pub const RANKED_PREF_RANDOM: i64 = 4;
pub const RANKED_PREF_ABSTAIN: i64 = 8;

pub const VIRTUAL_PREF_STANDARD: i64 = 1;
pub const VIRTUAL_PREF_VIRTUALIZED: i64 = 2;
pub const VIRTUAL_PREF_ABSTAIN: i64 = 8;

pub const SKILL_OVERRIDE_CLIENT: i64 = 0;
pub const SKILL_OVERRIDE_NONE: i64 = 1;

pub const HOST_BALANCE_STRICTLY_BALANCED: i64 = 0;
pub const HOST_BALANCE_BALANCED: i64 = 1;
pub const HOST_BALANCE_UNBALANCED: i64 = 2;

pub const HOST_VIABILITY_ASSURED: i64 = 0;
pub const HOST_VIABILITY_LIKELY: i64 = 1;
pub const HOST_VIABILITY_FEASIBLE: i64 = 2;
pub const HOST_VIABILITY_UNLIKELY: i64 = 3;

pub const RULE_ATTR_TYPE_GAME: i64 = 0;
pub const RULE_ATTR_TYPE_PLAYER: i64 = 1;

pub const SETUP_REASON_DATALESS: u8 = 0;
pub const SETUP_REASON_RESET_DEDICATED: u8 = 1;
pub const SETUP_REASON_INDIRECT_JOIN: u8 = 2;
pub const SETUP_REASON_MATCHMAKING: u8 = 3;
pub const SETUP_REASON_INDIRECT_MATCHMAKING: u8 = 4;

pub const NET_ADDR_XBOX_CLIENT: u8 = 0;
pub const NET_ADDR_XBOX_SERVER: u8 = 1;
pub const NET_ADDR_IP_PAIR: u8 = 2;
pub const NET_ADDR_IP: u8 = 3;
pub const NET_ADDR_HOSTNAME: u8 = 4;

pub const GSET_OPEN_TO_BROWSING: u32 = 0x0001;
pub const GSET_HOST_MIGRATABLE: u32 = 0x0002;
pub const GSET_OPEN_TO_MATCHMAKING: u32 = 0x0004;
pub const GSET_OPEN_TO_INVITES: u32 = 0x0008;
pub const GSET_OPEN_TO_JOIN_BY_PLAYER: u32 = 0x0010;
pub const GSET_RANKED: u32 = 0x0020;
pub const GSET_ENFORCE_SINGLE_GROUP_JOIN: u32 = 0x0040;
pub const GSET_DISCONNECT_RESERVATION: u32 = 0x0080;
pub const GSET_JOIN_IN_PROGRESS_SUPPORTED: u32 = 0x0100;
pub const GSET_ADMIN_INVITE_ONLY_IGNORE_ENTRY_CHECKS: u32 = 0x0200;
pub const GSET_ENABLE_PERSISTED_GAME_ID: u32 = 0x0400;
pub const GSET_ALLOW_SAME_TEAM_ID: u32 = 0x0800;
pub const GSET_VIRTUALIZED: u32 = 0x1000;
pub const GSET_SEND_ORPHANED_GAME_REPORT_EVENT: u32 = 0x2000;
pub const GSET_ALLOW_ANY_REPUTATION: u32 = 0x4000;
pub const GSET_LOCKED_AS_BUSY: u32 = 0x8000;

pub const DEFAULT_GAME_SETTINGS: u32 = GSET_OPEN_TO_BROWSING
    | GSET_OPEN_TO_MATCHMAKING
    | GSET_OPEN_TO_INVITES
    | GSET_OPEN_TO_JOIN_BY_PLAYER
    | GSET_ENFORCE_SINGLE_GROUP_JOIN
    | GSET_JOIN_IN_PROGRESS_SUPPORTED;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MatchmakingMode(pub u32);

impl MatchmakingMode {
    pub const FIND_GAME: u32 = 0x01;
    pub const CREATE_GAME: u32 = 0x02;

    pub fn is_find_game(self) -> bool {
        (self.0 & Self::FIND_GAME) != 0
    }
    pub fn is_create_game(self) -> bool {
        (self.0 & Self::CREATE_GAME) != 0
    }

    pub fn describe(self) -> &'static str {
        match (self.is_find_game(), self.is_create_game()) {
            (true, true) => "FIND|CREATE",
            (true, false) => "FIND_ONLY",
            (false, true) => "CREATE_ONLY",
            (false, false) => "NONE(0)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayerConnectionFlags(pub u32);

impl PlayerConnectionFlags {
    pub const NONE: u32 = 0x00;
    pub const PACKET_LOSS: u32 = 0x01;
    pub const TIMED_OUT: u32 = 0x02;
    pub const HOST_MIGRATION: u32 = 0x04;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvaluatedStatus(pub u32);

impl EvaluatedStatus {
    pub const NONE: u32 = 0x0000;
    pub const CREATE_GAME_EVALUATED: u32 = 0x0001;
    pub const GAME_SIZE_EVALUATED: u32 = 0x0002;
    pub const SKILL_EVALUATED: u32 = 0x0004;
    pub const GENERIC_EVALUATED: u32 = 0x0008;
    pub const HOST_VIABILITY_EVALUATED: u32 = 0x0010;
    pub const HOST_BALANCE_EVALUATED: u32 = 0x0020;
    pub const RANKED_EVALUATED: u32 = 0x0040;
    pub const DNF_EVALUATED: u32 = 0x0080;
    pub const TEAM_SIZE_EVALUATED: u32 = 0x0100;
    pub const PING_SITE_EVALUATED: u32 = 0x0200;
    pub const GEO_LOCATION_EVALUATED: u32 = 0x0400;
    pub const UED_EVALUATED: u32 = 0x0800;
}
