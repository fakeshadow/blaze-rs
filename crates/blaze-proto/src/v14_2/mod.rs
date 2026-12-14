//! Blaze SDK 14.2 / Spring14 (`Fire2`) protocol constants, wire types, and TDF builders.
//!
//! All definitions in this module are title-neutral EA Blaze 14.2 primitives;
//! title-specific custom components (`0x0801..`) live in downstream server crates.

pub mod association;
pub mod auth2;
pub mod gamemanager;
pub mod gamereporting;
pub mod gps_content;
pub mod messaging;
pub mod playgroups;
pub mod redirector;
pub mod stats;
pub mod user_sessions;
pub mod util;

use bytes::Bytes;

use crate::heat2::{Heat2EncodeOptions, TdfStruct, encode_tdf_root_with_options};

/// Framing dialect used by Blaze SDK 14.2 (`Fire2` v2 16-byte header + metadata).
pub type Blaze142 = crate::Fire2Dialect;

/// Standard EA Blaze 14.2 component IDs.
pub mod component {
    pub const AUTHENTICATION: u16 = 0x0001;
    pub const EXAMPLE: u16 = 0x0003;
    pub const GAME_MANAGER: u16 = 0x0004;
    pub const REDIRECTOR: u16 = 0x0005;
    pub const PLAYGROUPS: u16 = 0x0006;
    pub const STATS: u16 = 0x0007;
    pub const UTIL: u16 = 0x0009;
    pub const CENSUS_DATA: u16 = 0x000a;
    pub const CLUBS: u16 = 0x000b;
    pub const MAIL: u16 = 0x000e;
    pub const MESSAGING: u16 = 0x000f;
    pub const LOCKER: u16 = 0x0014;
    pub const ROOMS: u16 = 0x0015;
    pub const COMMERCE_INFO: u16 = 0x0018;
    pub const ASSOC_LISTS: u16 = 0x0019;
    /// Alias for [`ASSOC_LISTS`].
    pub const ASSOCIATION_LISTS: u16 = ASSOC_LISTS;
    pub const GPS_CONTENT_CONTROLLER: u16 = 0x001b;
    pub const GAME_REPORTING: u16 = 0x001c;
    pub const BYTE_VAULT: u16 = 0x001f;
    pub const AUTHENTICATION2: u16 = 0x0023;
    pub const NUCLEUS_IDENTITY: u16 = 0x03ea;
    pub const XBL_SYSTEM_CONFIGS: u16 = 0x0401;
    pub const DYNAMIC_INET_FILTER: u16 = 0x07d0;
    pub const USER_SESSIONS: u16 = 0x7802;

    /// All 23 standard EA Blaze 14.2 SDK component IDs (excluding title-specific `0x0800+` IDs).
    pub const ALL_STANDARD: [u16; 23] = [
        AUTHENTICATION,
        EXAMPLE,
        GAME_MANAGER,
        REDIRECTOR,
        PLAYGROUPS,
        STATS,
        UTIL,
        CENSUS_DATA,
        CLUBS,
        MAIL,
        MESSAGING,
        LOCKER,
        ROOMS,
        COMMERCE_INFO,
        ASSOC_LISTS,
        GPS_CONTENT_CONTROLLER,
        GAME_REPORTING,
        BYTE_VAULT,
        AUTHENTICATION2,
        NUCLEUS_IDENTITY,
        XBL_SYSTEM_CONFIGS,
        DYNAMIC_INET_FILTER,
        USER_SESSIONS,
    ];

    /// Look up the canonical EA Blaze 14.2 component name for a standard component ID.
    pub fn name(id: u16) -> Option<&'static str> {
        Some(match id {
            AUTHENTICATION => "AuthenticationComponent",
            EXAMPLE => "ExampleComponent",
            GAME_MANAGER => "GameManagerComponent",
            REDIRECTOR => "RedirectorComponent",
            PLAYGROUPS => "PlaygroupsComponent",
            STATS => "StatsComponent",
            UTIL => "UtilComponent",
            CENSUS_DATA => "CensusDataComponent",
            CLUBS => "ClubsComponent",
            MAIL => "MailComponent",
            MESSAGING => "MessagingComponent",
            LOCKER => "LockerComponent",
            ROOMS => "RoomsComponent",
            COMMERCE_INFO => "CommerceInfoComponent",
            ASSOC_LISTS => "AssociationListsComponent",
            GPS_CONTENT_CONTROLLER => "GpsContentControllerComponent",
            GAME_REPORTING => "GameReportingComponent",
            BYTE_VAULT => "ByteVaultComponent",
            AUTHENTICATION2 => "Authentication2Component",
            NUCLEUS_IDENTITY => "NucleusIdentityComponent",
            XBL_SYSTEM_CONFIGS => "XBLSystemConfigsComponent",
            DYNAMIC_INET_FILTER => "DynamicInetFilterComponent",
            USER_SESSIONS => "UserSessionsComponent",
            _ => return None,
        })
    }
}

/// Blaze 14.2 `Blaze::ClientPlatformType` enum (`CPLT`, `PLAT`).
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
    Xone = 10,
    Ps4 = 11,
    Native = 0xffff,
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
            10 => Ok(Self::Xone),
            11 => Ok(Self::Ps4),
            0xffff => Ok(Self::Native),
            other => Err(other),
        }
    }
}

/// Standard EA Blaze 14.2 32-bit `Fire2Metadata.ERRC` error codes.
pub mod blaze_err {
    pub const ERR_OK: u32 = 0x0000_0000;
    pub const ERR_SYSTEM: u32 = 0x4001_0000;
    pub const ERR_COMPONENT_NOT_FOUND: u32 = 0x4002_0000;
    pub const ERR_COMMAND_NOT_FOUND: u32 = 0x4003_0000;
    pub const ERR_AUTHENTICATION_REQUIRED: u32 = 0x4004_0000;
    pub const ERR_TIMEOUT: u32 = 0x4005_0000;
    pub const ERR_DISCONNECTED: u32 = 0x4006_0000;
    pub const ERR_DUPLICATE_LOGIN: u32 = 0x4007_0000;
    pub const ERR_AUTHORIZATION_REQUIRED: u32 = 0x4008_0000;
    pub const ERR_CANCELED: u32 = 0x4009_0000;
    pub const ERR_CUSTOM_REQUEST_HOOK_FAILED: u32 = 0x400a_0000;
    pub const ERR_CUSTOM_RESPONSE_HOOK_FAILED: u32 = 0x400b_0000;
    pub const ERR_TDF_STRING_TOO_LONG: u32 = 0x400c_0000;
    pub const ERR_INVALID_TDF_ENUM_VALUE: u32 = 0x400d_0000;
    pub const ERR_DB_SYSTEM: u32 = 0x4065_0000;
    pub const ERR_DB_NOT_CONNECTED: u32 = 0x4066_0000;
    pub const ERR_DB_NOT_SUPPORTED: u32 = 0x4067_0000;
    pub const ERR_DB_NO_CONNECTION_AVAILABLE: u32 = 0x4068_0000;
    pub const ERR_DB_DUP_ENTRY: u32 = 0x4069_0000;
    pub const ERR_DB_NO_SUCH_TABLE: u32 = 0x406a_0000;
    pub const ERR_DB_DISCONNECTED: u32 = 0x406b_0000;
    pub const ERR_DB_TIMEOUT: u32 = 0x406c_0000;
    pub const ERR_DB_INIT_FAILED: u32 = 0x406d_0000;
    pub const ERR_DB_TRANSACTION_NOT_COMPLETE: u32 = 0x406e_0000;
    pub const ERR_DB_LOCK_DEADLOCK: u32 = 0x406f_0000;
    pub const ERR_DB_DROP_PARTITION_NON_EXISTENT: u32 = 0x4070_0000;
    pub const ERR_DB_SAME_NAME_PARTITION: u32 = 0x4071_0000;
    pub const ERR_SERVER_BUSY: u32 = 0x4072_0000;
    pub const ERR_GUEST_SESSION_NOT_ALLOWED: u32 = 0x4073_0000;
    pub const ERR_DB_USER_DEFINED_EXCEPTION: u32 = 0x4074_0000;

    // Client-side BlazeSDK 14 transport errors
    pub const SDK_ERR_ENCODE_FAILED: u32 = 0x8002_0000;
    pub const SDK_ERR_SOCKET_IO: u32 = 0x800e_0000;
    pub const SDK_ERR_BUFFER_OVERFLOW: u32 = 0x800f_0000;
    pub const SDK_ERR_PING_ERROR: u32 = 0x802b_0000;

    pub const AUTH2_ERR_INVALID_TOKEN: u32 = 0x0001_0023;
    pub const AUTH2_ERR_UNKNOWN_BLAZE_ID: u32 = 0x0002_0023;

    pub const USER_ERR_USER_NOT_FOUND: u32 = 0x0001_7802;
    pub const USER_ERR_SESSION_NOT_FOUND: u32 = 0x0002_7802;

    pub const GAMEMANAGER_ERR_INVALID_GAME_ID: u32 = 0x0002_0004;
    pub const GAMEMANAGER_ERR_GAME_FULL: u32 = 0x0004_0004;
    pub const GAMEMANAGER_ERR_PLAYER_NOT_FOUND: u32 = 0x000d_0004;
    pub const GAMEMANAGER_ERR_UNKNOWN_MATCHMAKING_SESSION_ID: u32 = 0x0065_0004;

    pub const PLAYGROUP_ERR_INVALID_PLAYGROUP_ID: u32 = 0x0002_0006;
    pub const PLAYGROUP_ERR_PLAYGROUP_FULL: u32 = 0x0004_0006;
    pub const PLAYGROUP_ERR_NOT_LEADER: u32 = 0x0007_0006;

    /// Look up the canonical name of a global Blaze 14 SDK error code (`0x4001_0000..=0x4074_0000`
    /// and client transport codes `0x8002_0000..=0x802b_0000`).
    pub fn name(code: u32) -> Option<&'static str> {
        Some(match code {
            ERR_SYSTEM => "ERR_SYSTEM",
            ERR_COMPONENT_NOT_FOUND => "ERR_COMPONENT_NOT_FOUND",
            ERR_COMMAND_NOT_FOUND => "ERR_COMMAND_NOT_FOUND",
            ERR_AUTHENTICATION_REQUIRED => "ERR_AUTHENTICATION_REQUIRED",
            ERR_TIMEOUT => "ERR_TIMEOUT",
            ERR_DISCONNECTED => "ERR_DISCONNECTED",
            ERR_DUPLICATE_LOGIN => "ERR_DUPLICATE_LOGIN",
            ERR_AUTHORIZATION_REQUIRED => "ERR_AUTHORIZATION_REQUIRED",
            ERR_CANCELED => "ERR_CANCELED",
            ERR_CUSTOM_REQUEST_HOOK_FAILED => "ERR_CUSTOM_REQUEST_HOOK_FAILED",
            ERR_CUSTOM_RESPONSE_HOOK_FAILED => "ERR_CUSTOM_RESPONSE_HOOK_FAILED",
            ERR_TDF_STRING_TOO_LONG => "ERR_TDF_STRING_TOO_LONG",
            ERR_INVALID_TDF_ENUM_VALUE => "ERR_INVALID_TDF_ENUM_VALUE",
            ERR_DB_SYSTEM => "ERR_DB_SYSTEM",
            ERR_DB_NOT_CONNECTED => "ERR_DB_NOT_CONNECTED",
            ERR_DB_NOT_SUPPORTED => "ERR_DB_NOT_SUPPORTED",
            ERR_DB_NO_CONNECTION_AVAILABLE => "ERR_DB_NO_CONNECTION_AVAILABLE",
            ERR_DB_DUP_ENTRY => "ERR_DB_DUP_ENTRY",
            ERR_DB_NO_SUCH_TABLE => "ERR_DB_NO_SUCH_TABLE",
            ERR_DB_DISCONNECTED => "ERR_DB_DISCONNECTED",
            ERR_DB_TIMEOUT => "ERR_DB_TIMEOUT",
            ERR_DB_INIT_FAILED => "ERR_DB_INIT_FAILED",
            ERR_DB_TRANSACTION_NOT_COMPLETE => "ERR_DB_TRANSACTION_NOT_COMPLETE",
            ERR_DB_LOCK_DEADLOCK => "ERR_DB_LOCK_DEADLOCK",
            ERR_DB_DROP_PARTITION_NON_EXISTENT => "ERR_DB_DROP_PARTITION_NON_EXISTENT",
            ERR_DB_SAME_NAME_PARTITION => "ERR_DB_SAME_NAME_PARTITION",
            ERR_SERVER_BUSY => "ERR_SERVER_BUSY",
            ERR_GUEST_SESSION_NOT_ALLOWED => "ERR_GUEST_SESSION_NOT_ALLOWED",
            ERR_DB_USER_DEFINED_EXCEPTION => "ERR_DB_USER_DEFINED_EXCEPTION",
            SDK_ERR_ENCODE_FAILED => "SDK_ERR_ENCODE_FAILED",
            SDK_ERR_SOCKET_IO => "SDK_ERR_SOCKET_IO",
            SDK_ERR_BUFFER_OVERFLOW => "SDK_ERR_BUFFER_OVERFLOW",
            SDK_ERR_PING_ERROR => "SDK_ERR_PING_ERROR",
            _ => return None,
        })
    }
}

/// Resolve a standard Blaze 14.2 RPC command name across all standard components.
pub fn command_name(component_id: u16, command_id: u16) -> Option<&'static str> {
    match component_id {
        component::AUTHENTICATION => auth2::auth_command_name(command_id),
        component::GAME_MANAGER => gamemanager::gm_command_name(command_id),
        component::REDIRECTOR => {
            let n = redirector::redirector_command_name(command_id);
            (n != "unknownRedirectorCommand").then_some(n)
        }
        component::PLAYGROUPS => {
            let n = playgroups::pg_command_name(command_id);
            (n != "unknownPlaygroupsCommand").then_some(n)
        }
        component::STATS => {
            let n = stats::stats_command_name(command_id);
            (n != "unknownStatsCommand").then_some(n)
        }
        component::UTIL => {
            let n = util::util_command_name(command_id);
            (n != "unknownUtilCommand").then_some(n)
        }
        component::MESSAGING => {
            let n = messaging::msg_command_name(command_id);
            (n != "unknownMessagingCommand").then_some(n)
        }
        component::ASSOC_LISTS => {
            let n = association::assoc_command_name(command_id);
            (n != "unknownAssociationListsCommand").then_some(n)
        }
        component::GPS_CONTENT_CONTROLLER => {
            let n = gps_content::gps_command_name(command_id);
            (n != "unknownGpsContentControllerCommand").then_some(n)
        }
        component::GAME_REPORTING => {
            let n = gamereporting::gr_command_name(command_id);
            (n != "unknownGameReportingCommand").then_some(n)
        }
        component::AUTHENTICATION2 => {
            let n = auth2::auth2_command_name(command_id);
            (n != "unknownAuthentication2Command").then_some(n)
        }
        component::USER_SESSIONS => {
            let n = user_sessions::us_command_name(command_id);
            (n != "unknownUserSessionsCommand").then_some(n)
        }
        component::CENSUS_DATA => Some(match command_id {
            1 => "subscribeToCensusData",
            2 => "unsubscribeFromCensusData",
            3 => "getRegionCounts",
            4 => "getLatestCensusData",
            _ => return None,
        }),
        component::CLUBS => Some(match command_id {
            1100 => "createClub",
            1200 => "getClubs",
            1300 => "findClubs",
            1310 => "findClubs2",
            1400 => "removeMember",
            1500 => "sendInvitation",
            1600 => "getInvitations",
            1700 => "revokeInvitation",
            1800 => "acceptInvitation",
            1900 => "declineInvitation",
            2000 => "getMembers",
            2100 => "promoteToGM",
            2150 => "demoteToMember",
            2200 => "updateClubSettings",
            2300 => "postNews",
            2400 => "getNews",
            2450 => "setNewsItemHidden",
            2500 => "setMetadata",
            2510 => "setMetadata2",
            2600 => "getClubsComponentSettings",
            2650 => "transferOwnership",
            2700 => "getClubMembershipForUsers",
            2800 => "sendPetition",
            2900 => "getPetitions",
            3000 => "acceptPetition",
            3100 => "declinePetition",
            3200 => "revokePetition",
            3300 => "joinClub",
            3310 => "joinOrPetitionClub",
            3400 => "getClubRecordbook",
            3410 => "resetClubRecords",
            3500 => "updateMemberOnlineStatus",
            3600 => "getClubAwards",
            3700 => "updateMemberMetadata",
            3800 => "findClubsAsync",
            3810 => "findClubs2Async",
            3900 => "listRivals",
            4000 => "getClubTickerMessages",
            4100 => "setClubTickerMessagesSubscription",
            4200 => "changeClubStrings",
            4300 => "countMessages",
            4400 => "getMembersAsync",
            4500 => "getClubBans",
            4600 => "getUserBans",
            4700 => "banMember",
            4800 => "unbanMember",
            4900 => "GetClubsComponentInfo",
            5000 => "disbandClub",
            5100 => "getNewsForClubs",
            5200 => "getPetitionsForClubs",
            5300 => "getClubTickerMessagesForClubs",
            5400 => "countMessagesForClubs",
            5500 => "getMemberOnlineStatus",
            5600 => "getMemberStatusInClub",
            5800 => "wipeStats",
            _ => return None,
        }),
        component::MAIL => Some(match command_id {
            1 => "updateMailSettings",
            2 => "sendMailToSelf",
            3 => "setMailOptInFlags",
            4 => "setMailPref",
            5 => "getMailSettings",
            _ => return None,
        }),
        component::LOCKER => Some(match command_id {
            1 => "createContent",
            2 => "createSubContent",
            3 => "confirmUpload",
            4 => "updateContentInfo",
            5 => "deleteContent",
            6 => "copyContentReference",
            7 => "bookmarkContentReference",
            8 => "getContentInfo",
            9 => "ListContent",
            10 => "getTopN",
            11 => "getLeaderboardView",
            12 => "updateRating",
            13 => "incrementUseCount",
            14 => "setOwnerGroup",
            15 => "removeOwnerGroup",
            16 => "listContentForUsers",
            17 => "WipeContent",
            18 => "getCategoryList",
            19 => "getLeaderboardList",
            20 => "ListContentForTag",
            _ => return None,
        }),
        component::ROOMS => Some(match command_id {
            10 => "selectViewUpdates",
            11 => "selectCategoryUpdates",
            20 => "joinRoom",
            21 => "leaveRoom",
            31 => "kickUser",
            40 => "transferRoomHost",
            100 => "createRoomCategory",
            101 => "removeRoomCategory",
            102 => "createRoom",
            103 => "removeRoom",
            104 => "clearBannedUsers",
            105 => "unbanUser",
            109 => "getViews",
            110 => "createScheduledCategory",
            111 => "deleteScheduledCategory",
            112 => "getScheduledCategories",
            120 => "lookupRoomData",
            122 => "listBannedUsers",
            130 => "setRoomAttributes",
            140 => "checkEntryCriteria",
            150 => "toggleJoinedRoomNotifications",
            160 => "selectPseudoRoomUpdates",
            170 => "setMemberAttributes",
            180 => "getCategoryClientMetaData",
            _ => return None,
        }),
        component::COMMERCE_INFO => Some(match command_id {
            1 => "getCatalogMap",
            2 => "getCategoryMap",
            3 => "getProductList",
            5 => "getProductAssociation",
            6 => "getWalletBalance",
            7 => "checkoutProducts",
            _ => return None,
        }),
        component::BYTE_VAULT => Some(match command_id {
            2 => "getAdmin",
            4 => "getContexts",
            7 => "getCategories",
            9 => "upsertRecord",
            10 => "getRecord",
            11 => "headRecord",
            12 => "getRecordsInfo",
            14 => "deleteRecord",
            104 => "getContext",
            107 => "getCategory",
            _ => return None,
        }),
        component::NUCLEUS_IDENTITY => Some(match command_id {
            2 => "updatePersona",
            3 => "getPersonaList",
            4 => "getPersonaInfo",
            5 => "getPersonaInfoByExtId",
            6 => "deletePersona",
            7 => "getOptin",
            8 => "postOptin",
            9 => "deleteOptin",
            10 => "getAccount",
            11 => "getAccountEntitlements",
            12 => "getPersonaEntitlements",
            13 => "getEntitlement",
            14 => "postEntitlement",
            15 => "searchOrPostEntitlement",
            16 => "postEntitlementPersonaLink",
            17 => "postProfileInfo",
            18 => "getProfileInfo",
            20 => "getPid",
            _ => return None,
        }),
        component::DYNAMIC_INET_FILTER => Some(match command_id {
            1 => "add",
            2 => "update",
            3 => "remove",
            4 => "listInfo",
            _ => return None,
        }),
        _ => None,
    }
}

/// Resolve a standard Blaze 14.2 async notification name across standard components.
pub fn notification_name(component_id: u16, notif_id: u16) -> Option<&'static str> {
    match component_id {
        component::GAME_MANAGER => gamemanager::gm_notification_name(notif_id),
        component::PLAYGROUPS => {
            let n = playgroups::pg_notification_name(notif_id);
            (n != "UnknownPlaygroupsNotification").then_some(n)
        }
        component::STATS => {
            let n = stats::stats_notification_name(notif_id);
            (n != "UnknownStatsNotification").then_some(n)
        }
        component::MESSAGING => {
            let n = messaging::msg_notification_name(notif_id);
            (n != "UnknownMessagingNotification").then_some(n)
        }
        component::ASSOC_LISTS => {
            let n = association::assoc_notification_name(notif_id);
            (n != "UnknownAssociationListsNotification").then_some(n)
        }
        component::GAME_REPORTING => {
            let n = gamereporting::gr_notification_name(notif_id);
            (n != "UnknownGameReportingNotification").then_some(n)
        }
        component::USER_SESSIONS => {
            let n = user_sessions::us_notification_name(notif_id);
            (n != "UnknownUserSessionsNotification").then_some(n)
        }
        component::CLUBS => Some(match notif_id {
            0 => "FindClubsAsyncNotification",
            1 => "NewClubTickerMessageNotification",
            2 => "GetMembersAsyncNotification",
            5 => "PublishClubTickerMessageNotification",
            _ => return None,
        }),
        component::ROOMS => Some(match notif_id {
            10 => "RoomViewUpdatedNotification",
            11 => "RoomViewAddedNotification",
            12 => "RoomViewRemovedNotification",
            20 => "RoomCategoryUpdatedNotification",
            21 => "RoomCategoryAddedNotification",
            22 => "RoomCategoryRemovedNotification",
            30 => "RoomUpdatedNotification",
            31 => "RoomAddedNotification",
            32 => "RoomRemovedNotification",
            40 => "RoomPopulationUpdated",
            50 => "RoomMemberJoined",
            51 => "RoomMemberLeft",
            52 => "RoomMemberUpdated",
            53 => "RoomMemberJoinedByGroup",
            60 => "RoomKick",
            70 => "RoomHostTransfer",
            80 => "RoomAttributesSet",
            90 => "MemberAttributesSet",
            _ => return None,
        }),
        _ => None,
    }
}

/// Encode a Blaze 14.2 root [`TdfStruct`] using [`Heat2EncodeOptions::blaze_14_2()`],
/// returning empty [`Bytes`] if encoding exceeds codec limits.
pub fn encode_tdf(body: &TdfStruct) -> Bytes {
    encode_tdf_root_with_options(body, Heat2EncodeOptions::blaze_14_2()).unwrap_or_default()
}
