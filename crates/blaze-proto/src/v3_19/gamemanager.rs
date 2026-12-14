//! Title-neutral Blaze 3.19 `GameManager` (`0x0004`) protocol catalog:
//! - All 46 RPC command IDs (`CMD_GM_*`, [`ALL_GM_COMMANDS`], [`gm_command_name`])
//! - All 35 notification IDs (`NOTIF_GM_*`, [`ALL_GM_NOTIFICATIONS`], [`gm_notification_name`])
//! - All 79 component error codes (`ERR_GM_*` / `ERR_GB_*`, [`ALL_GM_ERRORS`], [`gm_error_name`])
//! - Typed enums ([`GameState`], [`GameNetworkTopology`], [`VoipTopology`], [`PlayerState`]) and
//!   constants (`GAME_STATE_PRE_GAME = 0x82`, `GAME_STATE_IN_GAME = 0x83`,
//!   `TOPOLOGY_PEER_TO_PEER_FULL_MESH = 0x82`, etc.)
//! - Typed RPC request parsers with unrecognized-tag tracking (`unknown_tags`) and generic
//!   `CRIT.CUST` / `CRIT.CVAR` preservation (strictly title-neutral)
//! - Tag-ordered TDF builders for [`ReplicatedGameData`] (35 fields, adding `GURL`),
//!   [`ReplicatedGamePlayer`] (15 fields), [`GameBrowserGameData`] (24 fields, adding `GURL`),
//!   [`MatchmakingAsyncStatusData`] (16 fields, adding `CVAR`), all 5 `NetworkAddress` variants,
//!   all 5 `GameSetupReason` variants, responses, errors, and all 35 notifications.

mod builders;
mod catalog;
mod requests;

pub use builders::*;
pub use catalog::*;
pub use requests::*;
