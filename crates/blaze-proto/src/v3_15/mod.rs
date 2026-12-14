//! Blaze SDK 3.15 (`Fire1`) protocol constants, request parsers, and TDF builders.
//!
//! All definitions in this module are title-neutral EA Blaze 3.15 primitives covering all
//! standard Blaze SDK components and all 55 client-handled async notifications.

pub mod stats;

pub use crate::v3_common::{
    association, auth, component, decode_tdf, dirty_net_hash, error, gamemanager, gamereporting,
    locker, messaging, playgroups, redirector, user_sessions, util,
};

use bytes::Bytes;

use crate::heat2::{Heat2EncodeOptions, TdfStruct, encode_tdf_root_with_options};

/// Framing dialect used by Blaze SDK 3.15 (`Fire1` 12-byte base header + jumbo options).
pub type Blaze315 = crate::Fire1Dialect;

/// Complete registry of all 55 standard Blaze 3.15 async server notifications across all 7
/// notification-dispatching components: `(component_id, notification_id, decoded_tdf_class)`.
pub const ALL_NOTIFICATIONS: [(u16, u16, &str); 55] = crate::v3_common::ALL_NOTIFICATIONS_3X;

/// Look up the exact Blaze 3.15 decoded TDF class name for `(component_id, notif_id)`.
pub fn notification_tdf_name(component_id: u16, notif_id: u16) -> Option<&'static str> {
    crate::v3_common::notification_tdf_name_3x(component_id, notif_id)
}

/// Encode a Blaze 3.15 root [`TdfStruct`] using [`Heat2EncodeOptions::blaze_3_15()`],
/// returning empty [`Bytes`] if encoding exceeds codec limits.
pub fn encode_tdf(body: &TdfStruct) -> Bytes {
    encode_tdf_root_with_options(body, Heat2EncodeOptions::blaze_3_15()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
