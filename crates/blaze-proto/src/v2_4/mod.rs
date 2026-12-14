//! Blaze SDK 2.4 (`Fire1` framing + fixed-width big-endian Heat2 TLV) protocol constants,
//! request parsers, and TDF serializers.
//!
//! All definitions in this module are title-neutral EA Blaze 2.4 primitives. Identical wire
//! framing ([`crate::Fire1Dialect`]), fixed-width big-endian TLV codecs ([`crate::heat2_v2`]),
//! and unchanged Blaze 2.x schemas (`Redirector`, `Stats`, `GameReporting`, and most `Util`
//! types) are shared directly with [`crate::v2_11`], while layering the exact Blaze 2.4 schema
//! deltas observed before Blaze 2.11 (`1`-field `Ps3LoginRequest`, `3`-field
//! `ConsoleLoginResponse`, `5`-field `SessionInfo`, `8`-field `TelemetryServer`, `6`-field
//! `UserIdentification`, and `8`-field `UserSessionExtendedData`).

pub mod auth;
pub mod user_sessions;
pub mod util;

#[cfg(test)]
mod tests;

use bytes::Bytes;

pub use crate::heat2::Tag;
pub use crate::heat2_v2::{
    Heat2Reader, Heat2Struct, Heat2V2Error, Heat2Value, MAX_HEAT2_COLLECTION_LEN, MAX_HEAT2_DEPTH,
    TdfMessage, UNION_ACTIVE_NONE, WireType, decode_tdf_root, encode_tdf_root, write_varint,
};
pub use crate::v2_11::{error, gamereporting, redirector, stats};

/// Framing dialect used by Blaze SDK 2.4 (`Fire1` 12-byte base header + jumbo options).
pub type Blaze24 = crate::Fire1Dialect;

/// Standard EA Blaze 2.4 component IDs.
pub mod component {
    pub use crate::v2_11::component::{
        AUTHENTICATION, GAME_REPORTING, REDIRECTOR, STATS, USER_SESSIONS, UTIL,
    };
    pub use crate::v3_common::component::{CLUBS, GAME_MANAGER, LOCKER, MESSAGING, PLAYGROUPS};

    /// Blaze 2.4 `CensusDataComponent` (`0x000A`).
    pub const CENSUS_DATA: u16 = 0x000A;
    /// Blaze 2.4 `LeagueComponent` (`0x000D`).
    pub const LEAGUE: u16 = 0x000D;
    /// Blaze 2.4 `MailComponent` (`0x000E`).
    pub const MAIL: u16 = 0x000E;
    /// Blaze 2.4 `RoomsComponent` (`0x0015`).
    pub const ROOMS: u16 = 0x0015;
    /// Blaze 2.4 `RegistrationComponent` (`0x0016`).
    pub const REGISTRATION: u16 = 0x0016;
    /// Blaze 2.4 `TournamentsComponent` (`0x0017`).
    pub const TOURNAMENTS: u16 = 0x0017;
}

/// Standard Blaze 2.4 packed 24-bit TDF member tags (re-exporting [`crate::v2_11::tags`] plus
/// Blaze 2.4-specific authentication tags).
pub mod tags {
    use crate::heat2::Tag;

    pub use crate::v2_11::tags::*;

    pub const AUTH: Tag = Tag::from_str_const("AUTH");
}

/// Encode a Blaze 2.4 root [`Heat2Struct`], returning empty [`Bytes`] if encoding exceeds limits.
pub fn encode_tdf(body: &Heat2Struct) -> Bytes {
    encode_tdf_root(body).unwrap_or_default()
}

/// Decode a Blaze 2.4 top-level fixed-width Heat2 TDF payload directly into a [`Heat2Struct`].
///
/// An empty payload returns an empty [`Heat2Struct`].
pub fn decode_tdf(bytes: &[u8]) -> Result<Heat2Struct, Heat2V2Error> {
    if bytes.is_empty() {
        return Ok(Heat2Struct::new());
    }
    decode_tdf_root(bytes)
}
