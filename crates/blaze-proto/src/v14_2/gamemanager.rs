//! Blaze 14.2 `GameManager` (`0x0004`) command IDs, notification IDs, enums, and TDF builders.

use std::iter::empty;
use std::net::Ipv4Addr;

use crate::heat2::{TdfStruct, TdfValue, WireType};
use crate::v14_2::component;
use crate::v14_2::user_sessions::build_network_address_ip_pair;

pub const ENTITY_TYPE_GAME: u16 = 1;

// Blaze 14.2 GameManager command IDs.
// Core GameBrowser commands 100..=105 and admin/team/dynamic-DS commands 106..=112, 150..=151
// preserve the standard EA Blaze numbering (100=getGameListSnapshot, 105=getGameDataFromId).
pub const CMD_CREATE_GAME: u16 = 1;
pub const CMD_DESTROY_GAME: u16 = 2;
pub const CMD_ADVANCE_GAME_STATE: u16 = 3;
pub const CMD_SET_GAME_SETTINGS: u16 = 4;
pub const CMD_SET_PLAYER_CAPACITY: u16 = 5;
pub const CMD_SET_PRESENCE_MODE: u16 = 6;
pub const CMD_SET_GAME_ATTRIBUTES: u16 = 7;
pub const CMD_SET_PLAYER_ATTRIBUTES: u16 = 8;
pub const CMD_JOIN_GAME: u16 = 9;
pub const CMD_REMOVE_PLAYER: u16 = 11;
pub const CMD_START_MATCHMAKING: u16 = 13;
pub const CMD_CANCEL_MATCHMAKING: u16 = 14;
pub const CMD_FINALIZE_GAME_CREATION: u16 = 15;
pub const CMD_LIST_GAMES: u16 = 17;
pub const CMD_SET_PLAYER_CUSTOM_DATA: u16 = 18;
pub const CMD_REPLAY_GAME: u16 = 19;
pub const CMD_RETURN_DEDICATED_SERVER_TO_POOL: u16 = 20;
pub const CMD_JOIN_GAME_BY_GROUP: u16 = 21;
pub const CMD_LEAVE_GAME_BY_GROUP: u16 = 22;
pub const CMD_MIGRATE_GAME: u16 = 23;
pub const CMD_UPDATE_GAME_HOST_MIGRATION_STATUS: u16 = 24;
pub const CMD_RESET_DEDICATED_SERVER: u16 = 25;
pub const CMD_UPDATE_GAME_SESSION: u16 = 26;
pub const CMD_BAN_PLAYER: u16 = 27;
pub const CMD_UPDATE_MESH_CONNECTION: u16 = 29;
pub const CMD_JOIN_GAME_BY_USER_LIST: u16 = 30;
pub const CMD_REMOVE_PLAYER_FROM_BANNED_LIST: u16 = 31;
pub const CMD_CLEAR_BANNED_LIST: u16 = 32;
pub const CMD_GET_BANNED_LIST: u16 = 33;
pub const CMD_ADD_QUEUED_PLAYER_TO_GAME: u16 = 38;
pub const CMD_UPDATE_GAME_NAME: u16 = 39;
pub const CMD_EJECT_HOST: u16 = 40;
pub const CMD_SET_GAME_MOD_REGISTER: u16 = 41;
pub const CMD_SET_GAME_ENTRY_CRITERIA: u16 = 42;
pub const CMD_PREFERRED_JOIN_OPT_OUT: u16 = 43;
pub const CMD_CREATE_OR_JOIN_GAME: u16 = 45;
pub const CMD_REQUEST_PLATFORM_HOST: u16 = 46;
pub const CMD_UPDATE_PRESENCE_SESSION_STATUS: u16 = 47;
pub const CMD_GET_GAME_LIST_SNAPSHOT: u16 = 100;
pub const CMD_GET_GAME_LIST_SUBSCRIPTION: u16 = 101;
pub const CMD_DESTROY_GAME_LIST: u16 = 102;
pub const CMD_GET_FULL_GAME_DATA: u16 = 103;
pub const CMD_GET_MATCHMAKING_CONFIG: u16 = 104;
pub const CMD_GET_GAME_DATA_FROM_ID: u16 = 105;
pub const CMD_ADD_ADMIN_PLAYER: u16 = 106;
pub const CMD_REMOVE_ADMIN_PLAYER: u16 = 107;
pub const CMD_SET_PLAYER_TEAM: u16 = 108;
pub const CMD_CHANGE_GAME_TEAM_ID: u16 = 109;
pub const CMD_MIGRATE_ADMIN_PLAYER: u16 = 110;
pub const CMD_GET_USER_SET_GAME_LIST_SUBSCRIPTION: u16 = 111;
pub const CMD_SWAP_PLAYERS_TEAM: u16 = 112;
pub const CMD_GET_GAME_DATA_BY_USER: u16 = 113;
pub const CMD_REGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR: u16 = 150;
pub const CMD_UNREGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR: u16 = 151;
pub const CMD_GET_GAME_LIST_SNAPSHOT_SYNC: u16 = 152;
pub const CMD_REPORT_TELEMETRY: u16 = 171;

/// Resolve a Blaze 14.2 `GameManager` (`0x0004`) command ID to its RPC method name.
pub fn gm_command_name(id: u16) -> Option<&'static str> {
    Some(match id {
        CMD_CREATE_GAME => "createGame",
        CMD_DESTROY_GAME => "destroyGame",
        CMD_ADVANCE_GAME_STATE => "advanceGameState",
        CMD_SET_GAME_SETTINGS => "setGameSettings",
        CMD_SET_PLAYER_CAPACITY => "setPlayerCapacity",
        CMD_SET_PRESENCE_MODE => "setPresenceMode",
        CMD_SET_GAME_ATTRIBUTES => "setGameAttributes",
        CMD_SET_PLAYER_ATTRIBUTES => "setPlayerAttributes",
        CMD_JOIN_GAME => "joinGame",
        CMD_REMOVE_PLAYER => "removePlayer",
        CMD_START_MATCHMAKING => "startMatchmaking",
        CMD_CANCEL_MATCHMAKING => "cancelMatchmaking",
        CMD_FINALIZE_GAME_CREATION => "finalizeGameCreation",
        CMD_LIST_GAMES => "listGames",
        CMD_SET_PLAYER_CUSTOM_DATA => "setPlayerCustomData",
        CMD_REPLAY_GAME => "replayGame",
        CMD_RETURN_DEDICATED_SERVER_TO_POOL => "returnDedicatedServerToPool",
        CMD_JOIN_GAME_BY_GROUP => "joinGameByGroup",
        CMD_LEAVE_GAME_BY_GROUP => "leaveGameByGroup",
        CMD_MIGRATE_GAME => "migrateGame",
        CMD_UPDATE_GAME_HOST_MIGRATION_STATUS => "updateGameHostMigrationStatus",
        CMD_RESET_DEDICATED_SERVER => "resetDedicatedServer",
        CMD_UPDATE_GAME_SESSION => "updateGameSession",
        CMD_BAN_PLAYER => "banPlayer",
        CMD_UPDATE_MESH_CONNECTION => "updateMeshConnection",
        CMD_JOIN_GAME_BY_USER_LIST => "joinGameByUserList",
        CMD_REMOVE_PLAYER_FROM_BANNED_LIST => "removePlayerFromBannedList",
        CMD_CLEAR_BANNED_LIST => "clearBannedList",
        CMD_GET_BANNED_LIST => "getBannedList",
        CMD_ADD_QUEUED_PLAYER_TO_GAME => "addQueuedPlayerToGame",
        CMD_UPDATE_GAME_NAME => "updateGameName",
        CMD_EJECT_HOST => "ejectHost",
        CMD_SET_GAME_MOD_REGISTER => "setGameModRegister",
        CMD_SET_GAME_ENTRY_CRITERIA => "setGameEntryCriteria",
        CMD_PREFERRED_JOIN_OPT_OUT => "preferredJoinOptOut",
        CMD_CREATE_OR_JOIN_GAME => "createOrJoinGame",
        CMD_REQUEST_PLATFORM_HOST => "requestPlatformHost",
        CMD_UPDATE_PRESENCE_SESSION_STATUS => "updatePresenceSessionStatus",
        CMD_GET_GAME_LIST_SNAPSHOT => "getGameListSnapshot",
        CMD_GET_GAME_LIST_SUBSCRIPTION => "getGameListSubscription",
        CMD_DESTROY_GAME_LIST => "destroyGameList",
        CMD_GET_FULL_GAME_DATA => "getFullGameData",
        CMD_GET_MATCHMAKING_CONFIG => "getMatchmakingConfig",
        CMD_GET_GAME_DATA_FROM_ID => "getGameDataFromId",
        CMD_ADD_ADMIN_PLAYER => "addAdminPlayer",
        CMD_REMOVE_ADMIN_PLAYER => "removeAdminPlayer",
        CMD_SET_PLAYER_TEAM => "setPlayerTeam",
        CMD_CHANGE_GAME_TEAM_ID => "changeGameTeamId",
        CMD_MIGRATE_ADMIN_PLAYER => "migrateAdminPlayer",
        CMD_GET_USER_SET_GAME_LIST_SUBSCRIPTION => "getUserSetGameListSubscription",
        CMD_SWAP_PLAYERS_TEAM => "swapPlayers",
        CMD_GET_GAME_DATA_BY_USER => "getGameDataByUser",
        CMD_REGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR => "registerDynamicDedicatedServerCreator",
        CMD_UNREGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR => {
            "unregisterDynamicDedicatedServerCreator"
        }
        CMD_GET_GAME_LIST_SNAPSHOT_SYNC => "getGameListSnapshotSync",
        CMD_REPORT_TELEMETRY => "reportTelemetry",
        _ => return None,
    })
}

// Blaze 14.2 GameManager notification IDs (43 standard notifications).
pub const NOTIF_MATCHMAKING_FAILED: u16 = 10;
pub const NOTIF_MATCHMAKING_SESSION_CONNECTION_VALIDATED: u16 = 11;
pub const NOTIF_MATCHMAKING_ASYNC_STATUS: u16 = 12;
pub const NOTIF_MATCHMAKING_PSEUDO_SUCCESS: u16 = 13;
pub const NOTIF_REMOTE_MATCHMAKING_STARTED: u16 = 14;
pub const NOTIF_REMOTE_MATCHMAKING_ENDED: u16 = 15;
/// Legacy alias for notification `15` (`NotifyRemoteMatchmakingEnded` in Blaze 14.2).
pub const NOTIF_GAME_CREATED: u16 = 15;
pub const NOTIF_GAME_REMOVED: u16 = 16;
pub const NOTIF_GAME_SETUP: u16 = 20;
pub const NOTIF_PLAYER_JOINING: u16 = 21;
pub const NOTIF_JOINING_PLAYER_INIT_CONN: u16 = 22;
pub const NOTIF_PLAYER_JOINING_QUEUE: u16 = 23;
pub const NOTIF_PLAYER_PROMOTED_FROM_QUEUE: u16 = 24;
pub const NOTIF_PLAYER_CLAIMING_RESERVATION: u16 = 25;
pub const NOTIF_PLAYER_JOIN_COMPLETED: u16 = 30;
pub const NOTIF_PLAYER_REMOVED: u16 = 40;
pub const NOTIF_REMOTE_JOIN_FAILED: u16 = 41;
pub const NOTIF_HOST_MIGRATION_FINISHED: u16 = 60;
pub const NOTIF_HOST_MIGRATION_START: u16 = 70;
pub const NOTIF_PLATFORM_HOST_INITIALIZED: u16 = 71;
pub const NOTIF_GAME_ATTRIB_CHANGE: u16 = 80;
pub const NOTIF_PLAYER_ATTRIB_CHANGE: u16 = 90;
pub const NOTIF_PLAYER_CUSTOM_DATA_CHANGE: u16 = 95;
pub const NOTIF_GAME_STATE_CHANGE: u16 = 100;
pub const NOTIF_GAME_SETTINGS_CHANGE: u16 = 110;
pub const NOTIF_GAME_CAPACITY_CHANGE: u16 = 111;
pub const NOTIF_GAME_RESET: u16 = 112;
pub const NOTIF_GAME_REPORTING_ID_CHANGE: u16 = 113;
pub const NOTIF_GAME_PRESENCE_CHANGED: u16 = 114;
pub const NOTIF_GAME_SESSION_UPDATED: u16 = 115;
pub const NOTIF_GAME_PLAYER_STATE_CHANGE: u16 = 116;
pub const NOTIF_GAME_PLAYER_TEAM_CHANGE: u16 = 117;
pub const NOTIF_GAME_TEAM_ID_CHANGE: u16 = 118;
pub const NOTIF_PROCESS_QUEUE: u16 = 119;
pub const NOTIF_PRESENCE_MODE_CHANGED: u16 = 120;
pub const NOTIF_GAME_PLAYER_QUEUE_POSITION_CHANGE: u16 = 121;
pub const NOTIF_GAME_RECREATE_REQUESTED: u16 = 122;
pub const NOTIF_GAME_MOD_REGISTER_CHANGED: u16 = 123;
pub const NOTIF_GAME_ENTRY_CRITERIA_CHANGED: u16 = 124;
pub const NOTIF_MATCHMAKING_RESERVED_EXTERNAL_PLAYERS: u16 = 125;
pub const NOTIF_GAME_LIST_UPDATE: u16 = 201;
pub const NOTIF_ADMIN_LIST_CHANGE: u16 = 202;
pub const NOTIF_CREATE_DYNAMIC_DEDICATED_SERVER_GAME: u16 = 220;
pub const NOTIF_GAME_NAME_CHANGE: u16 = 230;

/// Resolve a Blaze 14.2 `GameManager` (`0x0004`) notification ID to its canonical name.
pub fn gm_notification_name(id: u16) -> Option<&'static str> {
    Some(match id {
        NOTIF_MATCHMAKING_FAILED => "NotifyMatchmakingFailed",
        NOTIF_MATCHMAKING_SESSION_CONNECTION_VALIDATED => {
            "NotifyMatchmakingSessionConnectionValidated"
        }
        NOTIF_MATCHMAKING_ASYNC_STATUS => "NotifyMatchmakingAsyncStatus",
        NOTIF_MATCHMAKING_PSEUDO_SUCCESS => "NotifyMatchmakingPseudoSuccess",
        NOTIF_REMOTE_MATCHMAKING_STARTED => "NotifyRemoteMatchmakingStarted",
        NOTIF_REMOTE_MATCHMAKING_ENDED => "NotifyRemoteMatchmakingEnded",
        NOTIF_GAME_REMOVED => "NotifyGameRemoved",
        NOTIF_GAME_SETUP => "NotifyGameSetup",
        NOTIF_PLAYER_JOINING => "NotifyPlayerJoining",
        NOTIF_JOINING_PLAYER_INIT_CONN => "NotifyJoiningPlayerInitiateConnections",
        NOTIF_PLAYER_JOINING_QUEUE => "NotifyPlayerJoiningQueue",
        NOTIF_PLAYER_PROMOTED_FROM_QUEUE => "NotifyPlayerPromotedFromQueue",
        NOTIF_PLAYER_CLAIMING_RESERVATION => "NotifyPlayerClaimingReservation",
        NOTIF_PLAYER_JOIN_COMPLETED => "NotifyPlayerJoinCompleted",
        NOTIF_PLAYER_REMOVED => "NotifyPlayerRemoved",
        NOTIF_REMOTE_JOIN_FAILED => "NotifyRemoteJoinFailed",
        NOTIF_HOST_MIGRATION_FINISHED => "NotifyHostMigrationFinished",
        NOTIF_HOST_MIGRATION_START => "NotifyHostMigrationStart",
        NOTIF_PLATFORM_HOST_INITIALIZED => "NotifyPlatformHostInitialized",
        NOTIF_GAME_ATTRIB_CHANGE => "NotifyGameAttribChange",
        NOTIF_PLAYER_ATTRIB_CHANGE => "NotifyPlayerAttribChange",
        NOTIF_PLAYER_CUSTOM_DATA_CHANGE => "NotifyPlayerCustomDataChange",
        NOTIF_GAME_STATE_CHANGE => "NotifyGameStateChange",
        NOTIF_GAME_SETTINGS_CHANGE => "NotifyGameSettingsChange",
        NOTIF_GAME_CAPACITY_CHANGE => "NotifyGameCapacityChange",
        NOTIF_GAME_RESET => "NotifyGameReset",
        NOTIF_GAME_REPORTING_ID_CHANGE => "NotifyGameReportingIdChange",
        NOTIF_GAME_PRESENCE_CHANGED => "NotifyGamePresenceChanged",
        NOTIF_GAME_SESSION_UPDATED => "NotifyGameSessionUpdated",
        NOTIF_GAME_PLAYER_STATE_CHANGE => "NotifyGamePlayerStateChange",
        NOTIF_GAME_PLAYER_TEAM_CHANGE => "NotifyGamePlayerTeamRoleSlotChange",
        NOTIF_GAME_TEAM_ID_CHANGE => "NotifyGameTeamIdChange",
        NOTIF_PROCESS_QUEUE => "NotifyProcessQueue",
        NOTIF_PRESENCE_MODE_CHANGED => "NotifyPresenceModeChanged",
        NOTIF_GAME_PLAYER_QUEUE_POSITION_CHANGE => "NotifyQueueChanged",
        NOTIF_GAME_RECREATE_REQUESTED => "NotifyGameRecreateRequested",
        NOTIF_GAME_MOD_REGISTER_CHANGED => "NotifyGameModRegisterChanged",
        NOTIF_GAME_ENTRY_CRITERIA_CHANGED => "NotifyGameEntryCriteriaChanged",
        NOTIF_MATCHMAKING_RESERVED_EXTERNAL_PLAYERS => "NotifyMatchmakingReservedExternalPlayers",
        NOTIF_GAME_LIST_UPDATE => "NotifyGameListUpdate",
        NOTIF_ADMIN_LIST_CHANGE => "NotifyAdminListChange",
        NOTIF_CREATE_DYNAMIC_DEDICATED_SERVER_GAME => "NotifyCreateDynamicDedicatedServerGame",
        NOTIF_GAME_NAME_CHANGE => "NotifyGameNameChange",
        _ => return None,
    })
}

/// Blaze 14.2 `GameManager::GameState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum GameState {
    NewState = 0,
    Initializing = 1,
    Virtual = 2,
    ConnectionVerification = 3,
    PostGame = 4,
    Migrating = 5,
    Destruction = 6,
    Resetable = 7,
    ReplaySetup = 8,
    Unresponsive = 9,
    GameGroupInitialized = 10,
    PreGame = 0x82,
    InGame = 0x83,
}

/// Blaze 14.2 `GameNetworkTopology`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum NetworkTopology {
    ClientServerPeerHosted = 0,
    ClientServerDedicated = 1,
    PeerToPeerFullMesh = 0x82,
    PeerToPeerPartialMesh = 0x83,
    NetworkDisabled = 0xff,
}

/// Blaze 14.2 `GameManager::PlayerState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum PlayerState {
    Reserved = 0,
    Queued = 1,
    ActiveConnecting = 2,
    ActiveMigrating = 3,
    ActiveConnected = 4,
    ActiveKickPending = 5,
}

/// Blaze 14.2 `HostInfo` (`CONG`, `CSID`, `HPID`, `HSLT`).
#[derive(Debug, Clone, Copy)]
pub struct HostInfo {
    pub connection_group_id: u64,
    pub slot_id: i64,
    pub player_id: i64,
    pub host_slot: i64,
}

impl HostInfo {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_u64("CONG", self.connection_group_id)
            .with_i64("CSID", self.slot_id)
            .with_i64("HPID", self.player_id)
            .with_i64("HSLT", self.host_slot)
    }
}

/// Complete 25-field Blaze 14.2 `GameManager::ReplicatedGamePlayer`.
#[derive(Debug, Clone)]
pub struct ReplicatedGamePlayer {
    pub game_id: u64,
    pub blaze_id: i64,
    pub session_id: u64,
    pub external_id: u64,
    pub external_blob: Vec<u8>,
    pub persona_name: String,
    pub nasp: String,
    pub locale: u32,
    pub slot_id: u8,
    pub team_index: u16,
    pub role_name: String,
    pub state: PlayerState,
    pub client_ip: Ipv4Addr,
    pub client_port: u16,
    pub joined_via_matchmaking: bool,
    pub joined_at_secs: i64,
    pub attributes: Vec<(String, String)>,
    pub playgroup_id: Option<u64>,
    pub custom_data: Vec<u8>,
    pub uuid: String,
}

impl ReplicatedGamePlayer {
    pub fn encode_tdf(&self) -> TdfStruct {
        let (ug_c, ug_t, ug_id) = self
            .playgroup_id
            .map_or((0, 0, 0), |pgid| (component::PLAYGROUPS, 1, pgid as i64));
        let pnet = build_network_address_ip_pair(
            self.client_ip,
            self.client_port,
            self.client_ip,
            self.client_port,
            0,
        );
        TdfStruct::new()
            .with_blob("BLOB", self.custom_data.clone())
            .with_u64("CONG", self.session_id)
            .with_u8("CSID", self.slot_id)
            .with_blob("EXBL", self.external_blob.clone())
            .with_u64("EXID", self.external_id)
            .with_u64("GID", self.game_id)
            .with_bool("JFPS", true)
            .with_bool("JVMM", self.joined_via_matchmaking)
            .with_u32("LOC", self.locale)
            .with_str("NAME", &self.persona_name)
            .with_str("NASP", &self.nasp)
            .with_str_map("PATT", self.attributes.iter().cloned())
            .with_i64("PID", self.blaze_id)
            .with("PNET", pnet)
            .with_i64("PSET", 0)
            .with_i64("RCRE", self.joined_at_secs)
            .with_str("ROLE", &self.role_name)
            .with_u8("SID", self.slot_id)
            .with_i64("SLOT", 0)
            .with_i64("STAT", self.state as i64)
            .with_u16("TIDX", self.team_index)
            .with_i64("TIME", self.joined_at_secs)
            .with_object_id("UGID", ug_c, ug_t, ug_id)
            .with_u64("UID", self.session_id)
            .with_str("UUID", &self.uuid)
    }
}

/// Complete 45-field Blaze 14.2 `GameManager::ReplicatedGameData`.
#[derive(Debug, Clone)]
pub struct ReplicatedGameData {
    pub admin_ids: Vec<i64>,
    pub attributes: Vec<(String, String)>,
    pub slot_capacities: [u16; 4],
    pub correlation_id: String,
    pub game_id: u64,
    pub mod_register: u32,
    pub name: String,
    pub protocol_version_hash: u64,
    pub game_settings: u32,
    pub game_reporting_id: u64,
    pub state: GameState,
    pub game_type: String,
    pub host_ip: Ipv4Addr,
    pub host_port: u16,
    pub host_session_id: u64,
    pub max_players: u16,
    pub min_players: u16,
    pub topology: NetworkTopology,
    pub creator_blaze_id: i64,
    pub persisted_game_id: String,
    pub platform_host: HostInfo,
    pub presence_mode: i64,
    pub ping_site_alias: String,
    pub queue_capacity: u16,
    pub default_role_name: String,
    pub seed: u64,
    pub topology_host: HostInfo,
    pub team_ids: Vec<u16>,
    pub uuid: String,
    pub voip_topology: i64,
    pub protocol_version_string: String,
}

impl ReplicatedGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        let role_entry = TdfStruct::new()
            .with_str_map("CRIT", empty::<(&str, &str)>())
            .with_u16("RCAP", self.max_players);
        let role_crit = TdfStruct::new()
            .with_str_struct_map("CRIT", [(self.default_role_name.clone(), role_entry)])
            .with_str_map("RCRT", empty::<(&str, &str)>());
        let nqos = TdfStruct::new()
            .with_i64("DBPS", 1000)
            .with_i64("NATT", 1)
            .with_i64("UBPS", 1000);
        let host_net = build_network_address_ip_pair(
            self.host_ip,
            self.host_port,
            self.host_ip,
            self.host_port,
            0,
        );

        TdfStruct::new()
            .with_i64_list("ADMN", self.admin_ids.iter().copied())
            .with_bool("APRS", false)
            .with_str_map("ATTR", self.attributes.iter().cloned())
            .with_i64_list("CAP", self.slot_capacities.iter().map(|&c| i64::from(c)))
            .with_str("COID", &self.correlation_id)
            .with_str_map("CRIT", empty::<(&str, &str)>())
            .with_str("ESNM", "")
            .with_i64("GGTY", 0)
            .with_u64("GID", self.game_id)
            .with_u32("GMRG", self.mod_register)
            .with_str("GNAM", &self.name)
            .with_u64("GPVH", self.protocol_version_hash)
            .with_u32("GSET", self.game_settings)
            .with_u64("GSID", self.game_reporting_id)
            .with_i64("GSTA", self.state as i64)
            .with_str("GTYP", &self.game_type)
            .with_str("GURL", "")
            .with_list("HNET", WireType::Struct, vec![host_net])
            .with_u64("HSES", self.host_session_id)
            .with_bool("IGNO", false)
            .with_str_map("MATR", empty::<(&str, &str)>())
            .with_u16("MCAP", self.max_players)
            .with_u16("MNCP", self.min_players)
            .with_str("NPSI", "")
            .with_struct("NQOS", nqos)
            .with_bool("NRES", true)
            .with_i64("NTOP", self.topology as i64)
            .with_i64("OGHI", self.creator_blaze_id)
            .with_str("PGID", &self.persisted_game_id)
            .with_blob("PGSR", Vec::new())
            .with_struct("PHST", self.platform_host.encode_tdf())
            .with_i64("PRES", self.presence_mode)
            .with_str("PSAS", &self.ping_site_alias)
            .with_u16("QCAP", self.queue_capacity)
            .with_struct("RNFO", role_crit)
            .with_str("SCID", "")
            .with_u64("SEED", self.seed)
            .with_str("STMN", "")
            .with_struct("THST", self.topology_host.encode_tdf())
            .with_i64_list("TIDS", self.team_ids.iter().map(|&t| i64::from(t)))
            .with_str("UUID", &self.uuid)
            .with_i64("VOIP", self.voip_topology)
            .with_str("VSTR", &self.protocol_version_string)
            .with_blob("XNNC", Vec::new())
            .with_blob("XSES", Vec::new())
    }
}

/// Build `Blaze::GameManager::QosSettings` (`DURA`, `INTV`, `SIZE`).
pub fn build_game_qos_settings() -> TdfStruct {
    TdfStruct::new()
        .with_u64("DURA", 0)
        .with_u64("INTV", 0)
        .with_u64("SIZE", 0)
}

/// Build `Blaze::GameManager::GameSetupReason` union (member 3: `MatchmakingSetupContext`).
pub fn build_game_setup_reason_matchmaking(
    mm_session_id: u64,
    user_session_id: u64,
    fit_score: u32,
) -> TdfValue {
    TdfValue::union_struct(
        3,
        TdfStruct::new()
            .with_u32("FIT", fit_score)
            .with_u32("MAXF", fit_score)
            .with_u64("MSID", mm_session_id)
            .with_i64("RSLT", 1) // SUCCESS_JOINED_NEW_GAME
            .with_time_us("TTM", 1_000_000)
            .with_u64("USID", user_session_id),
    )
}

/// Build `Blaze::GameManager::GameSetupReason` union (member 0: `DatalessContext`).
pub fn build_game_setup_reason_direct_join() -> TdfValue {
    TdfValue::union_struct(0, TdfStruct::new().with_i64("DCTX", 0))
}

/// Build `Blaze::GameManager::NotifyGameSetup` (9 fields).
pub fn build_notify_game_setup(
    game: TdfStruct,
    roster: Vec<TdfValue>,
    reason: TdfValue,
    mode_attr_name: &str,
    telemetry_report_us: i64,
) -> TdfStruct {
    TdfStruct::new()
        .with_struct("GAME", game)
        .with_bool("LFPJ", false)
        .with_str("MNAM", mode_attr_name)
        .with_list("PROS", WireType::Struct, roster)
        .with_struct("QOSS", build_game_qos_settings())
        .with_bool("QOSV", false)
        .with_list("QUEU", WireType::Struct, Vec::new())
        .with("REAS", reason)
        .with_time_us("TELM", telemetry_report_us)
}

/// Blaze 14.2 `GameManager::GameBrowserGameData` for snapshots and subscriptions (11 fields).
#[derive(Debug, Clone)]
pub struct GameBrowserGameData {
    pub game_id: u64,
    pub name: String,
    pub state: GameState,
    pub game_settings: u32,
    pub max_players: u16,
    pub player_count: usize,
    pub ping_site_alias: String,
    pub queue_capacity: u16,
    pub queue_count: u16,
    pub protocol_version_string: String,
    pub attributes: Vec<(String, String)>,
}

impl GameBrowserGameData {
    pub fn encode_tdf(&self) -> TdfStruct {
        TdfStruct::new()
            .with_str_map("ATTR", self.attributes.iter().cloned())
            .with_u64("GID", self.game_id)
            .with_str("GNAM", &self.name)
            .with_u32("GSET", self.game_settings)
            .with_i64("GSTA", self.state as i64)
            .with_u16("MCAP", self.max_players)
            .with_i64_list("PCNT", [self.player_count as i64])
            .with_str("PSAS", &self.ping_site_alias)
            .with_u16("QCAP", self.queue_capacity)
            .with_u16("QCNT", self.queue_count)
            .with_str("VSTR", &self.protocol_version_string)
    }
}

/// Build `Blaze::GameManager::StartMatchmakingResponse` (`COID`, `ESNM`, `MSID`, `SCID`, `STMN`).
pub fn build_start_matchmaking_response(mm_session_id: u64, correlation_id: &str) -> TdfStruct {
    TdfStruct::new()
        .with_str("COID", correlation_id)
        .with_str("ESNM", "")
        .with_u64("MSID", mm_session_id)
        .with_str("SCID", "")
        .with_str("STMN", "")
}

/// Build `Blaze::GameManager::NotifyMatchmakingFailed` (`MAXF`, `MSID`, `RSLT`, `USID`).
pub fn build_notify_matchmaking_failed(
    mm_session_id: u64,
    user_session_id: u64,
    result_code: i32,
) -> TdfStruct {
    TdfStruct::new()
        .with_i64("MAXF", 0)
        .with_u64("MSID", mm_session_id)
        .with_i64("RSLT", i64::from(result_code))
        .with_u64("USID", user_session_id)
}

/// Build `Blaze::GameManager::NotifyMatchmakingAsyncStatus` (`ASIL`, `MSID`, `USID`).
pub fn build_notify_matchmaking_status(
    mm_session_id: u64,
    user_session_id: u64,
    queued_players: u32,
    needed_players: u32,
) -> TdfStruct {
    let cgr = TdfStruct::new()
        .with_u32("NMAT", queued_players)
        .with_u32("MCNT", needed_players);
    let status_item = TdfStruct::new().with_struct("CGR", cgr);
    TdfStruct::new()
        .with_list(
            "ASIL",
            WireType::Struct,
            vec![TdfValue::Struct(status_item)],
        )
        .with_u64("MSID", mm_session_id)
        .with_u64("USID", user_session_id)
}
