//! Pure sans-IO EA Blaze wire codecs and versioned SDK protocol modules.
//!
//! - [`heat2`]: Blaze 3.x/14.x Heat2 TDF binary encoder/decoder with `BTreeMap`-backed [`heat2::TdfStruct`].
//! - [`heat2_v2`]: Blaze 2.x fixed-width big-endian Heat2 TLV codec sharing [`heat2::Tag`].
//! - [`fire1`]: Blaze 2.x/3.x Fire1 framing (12-byte base header + jumbo payload/context).
//! - [`fire2`]: Blaze 14.x / Spring14 Fire2 v2 framing (16-byte header + [`Fire2Metadata`]).
//! - [`dialect`]: Uniform [`BlazeFrame`] and [`BlazeDialect`] traits spanning Fire1 and Fire2.
//! - [`redirector_http`]: XML2, JSON, and Heat2 HTTP Redirector request/response codecs.
//! - [`v2_4`]: Blaze 2.4 SDK protocol constants, request parsers, and fixed-width Heat2 TDF codecs.
//! - [`v2_11`]: Blaze 2.11 SDK protocol constants, request parsers, and fixed-width Heat2 TDF codecs.
//! - [`v3_9`]: Blaze 3.9–3.14 SDK protocol constants, request parsers, and TDF builders.
//! - [`v3_15`]: Blaze 3.15 SDK protocol constants, request parsers, and TDF builders.
//! - [`v3_19`]: Blaze 3.19 SDK protocol constants, request parsers, and TDF builders.
//! - [`v14_2`]: Blaze 14.2 (Spring14) SDK protocol constants, wire types, and TDF builders.
//!
//! # Using Multiple SDK Versions Side by Side
//!
//! SDK versions are exposed as separate modules rather than mutually exclusive Cargo features, so
//! a single binary can encode and decode both Blaze 3.15 (`Fire1`) and Blaze 14.2 (`Fire2`)
//! messages concurrently:
//!
//! ```rust
//! use std::net::Ipv4Addr;
//! use bytes::BytesMut;
//! use blaze_proto::{
//!     BlazeDialect, BlazeFrame, Fire1Dialect, Fire1Frame, Fire2Dialect, Fire2Frame,
//!     decode_tdf_root, v3_15, v14_2,
//! };
//!
//! // Blaze 3.15 (Fire1 + Heat2 omitting empty collections)
//! let info_315 = v3_15::redirector::build_server_instance_info(
//!     "blaze3.example.invalid",
//!     Ipv4Addr::new(192, 0, 2, 10),
//!     10041,
//!     true,
//! );
//! let frame_315 = Fire1Frame::notification(
//!     v3_15::component::REDIRECTOR,
//!     v3_15::redirector::CMD_GET_SERVER_INSTANCE,
//!     v3_15::encode_tdf(&info_315),
//! );
//! let mut wire_315 = BytesMut::new();
//! Fire1Dialect::encode_frame(&frame_315, &mut wire_315, 65_536).unwrap();
//! let decoded_315 = Fire1Dialect::decode_frame(&mut wire_315, 65_536).unwrap().unwrap();
//! assert_eq!(decode_tdf_root(decoded_315.payload()).unwrap().len(), 3);
//!
//! // Blaze 14.2 (Fire2 + Heat2 preserving empty collections)
//! let info_142 = v14_2::redirector::build_server_instance_info(
//!     "blaze14.example.invalid",
//!     Ipv4Addr::new(192, 0, 2, 20),
//!     10071,
//!     false,
//! );
//! let frame_142 = Fire2Frame::notification(
//!     v14_2::component::REDIRECTOR,
//!     v14_2::redirector::CMD_GET_SERVER_INSTANCE,
//!     v14_2::encode_tdf(&info_142),
//! );
//! let mut wire_142 = BytesMut::new();
//! Fire2Dialect::encode_frame(&frame_142, &mut wire_142, 65_536).unwrap();
//! let decoded_142 = Fire2Dialect::decode_frame(&mut wire_142, 65_536).unwrap().unwrap();
//! assert_eq!(decode_tdf_root(decoded_142.payload()).unwrap().len(), 7);
//! ```

pub mod dialect;
pub mod error;
pub mod fire1;
pub mod fire2;
pub mod heat2;
pub mod heat2_v2;
pub mod http;
pub mod redirector_http;
pub mod rest;
pub mod v14_2;
pub mod v2_11;
pub mod v2_4;
pub mod v3_15;
pub mod v3_19;
pub mod v3_9;
pub(crate) mod v3_common;

pub use dialect::{BlazeDialect, BlazeFrame, Fire1Dialect, Fire2Dialect, MsgType};
pub use error::WireError;
pub use fire1::Fire1Frame;
pub use fire2::{Fire2Frame, Fire2Header, Fire2Metadata, Fire2StreamDecoder};
pub use heat2::{
    Heat2EncodeOptions, Tag, TdfStruct, TdfValue, UNION_UNSET, WireType, decode_tdf_root,
    encode_tdf_root, encode_tdf_root_with_options,
};
pub use rest::{
    BlazeContentType, JsonEncoder, RestEnvelope, RestError, Xml2Decoder, Xml2Encoder, XmlNode,
};
