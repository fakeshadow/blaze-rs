//! Blaze SDK 3.9–3.14 (`Fire1`) protocol constants, request parsers, and TDF builders.
//!
//! Layers Blaze 3.9.x wire deltas over the shared Blaze 3.x codecs (6-field
//! [`stats::LeaderboardStatValuesRow`] without raw-stat tags, `"<secs>s"` `pingPeriod`
//! formatting for `TimeValue::parseTimeInterval` in [`util::build_pre_auth_response`], and
//! optional empty-`QOSS` presets).

pub mod stats;
pub mod util;

pub use crate::v3_common::{
    association, auth, component, decode_tdf, dirty_net_hash, error, gamemanager, gamereporting,
    locker, messaging, playgroups, redirector, user_sessions,
};

use bytes::Bytes;

use crate::heat2::{Heat2EncodeOptions, TdfStruct, encode_tdf_root_with_options};

/// Framing dialect used by Blaze SDK 3.9–3.14 (`Fire1` 12-byte base header + jumbo options).
pub type Blaze39 = crate::Fire1Dialect;

/// Complete registry of all 55 standard Blaze 3.9–3.14 async server notifications across all 7
/// notification-dispatching components: `(component_id, notification_id, decoded_tdf_class)`.
pub const ALL_NOTIFICATIONS: [(u16, u16, &str); 55] = crate::v3_common::ALL_NOTIFICATIONS_3X;

/// Look up the exact Blaze 3.9 decoded TDF class name for `(component_id, notif_id)`.
pub fn notification_tdf_name(component_id: u16, notif_id: u16) -> Option<&'static str> {
    crate::v3_common::notification_tdf_name_3x(component_id, notif_id)
}

/// Encode a Blaze 3.9 root [`TdfStruct`] using [`Heat2EncodeOptions::blaze_3_9()`],
/// returning empty [`Bytes`] if encoding exceeds codec limits.
pub fn encode_tdf(body: &TdfStruct) -> Bytes {
    encode_tdf_root_with_options(body, Heat2EncodeOptions::blaze_3_9()).unwrap_or_default()
}
