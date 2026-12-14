//! Title-neutral Blaze 3.15 `GameManager` (`0x0004`) protocol catalog:
//! - All 46 RPC command IDs (`CMD_GM_*`, [`ALL_GM_COMMANDS`], [`gm_command_name`])
//! - All 34 notification IDs (`NOTIF_GM_*`, [`ALL_GM_NOTIFICATIONS`], [`gm_notification_name`])
//! - All 79 component error codes (`ERR_GM_*` / `ERR_GB_*`, [`ALL_GM_ERRORS`], [`gm_error_name`])
//! - Enum constants and bitfields (`GAME_STATE_PRE_GAME = 0x82`, `GAME_STATE_IN_GAME = 0x83`,
//!   `TOPOLOGY_PEER_TO_PEER_FULL_MESH = 0x82`, etc.)
//! - Typed RPC request parsers with unrecognized-tag tracking (`unknown_tags`)
//! - Tag-ordered TDF builders for [`ReplicatedGameData`] (34 fields),
//!   [`ReplicatedGamePlayer`] (15 fields), [`GameBrowserGameData`] (23 fields),
//!   [`MatchmakingAsyncStatusData`] (15 fields), all 5 `NetworkAddress` variants,
//!   all 5 `GameSetupReason` variants, responses, errors, and all 34 notifications.

pub(crate) mod builders;
mod catalog;
pub(crate) mod requests;

pub use builders::*;
pub use catalog::*;
pub use requests::*;
