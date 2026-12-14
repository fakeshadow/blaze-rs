//! Blaze 2.x fixed-width big-endian Heat2 TDF binary wire codec.
//!
//! Used by Blaze SDK 2.x titles (such as Blaze 2.11.5.2) before Blaze 3.x introduced
//! sign-magnitude varint integer encoding. Shares [`Tag`] (24-bit 4×6-bit packed ASCII) and
//! [`UNION_UNSET`] with [`crate::heat2`].
//!
//! Wire invariants:
//! - Member header: 3-byte big-endian [`Tag`] + 1 byte `(wire_type << 4) | size_nibble`.
//!   When `size_nibble == 0x0F`, an unsigned big-endian base-128 varint follows.
//! - Fixed-width big-endian integers (`Int8`/`UInt8` = 1B, `Int16`/`UInt16` = 2B,
//!   `Int32`/`UInt32` = 4B, `Int64`/`UInt64` = 8B).
//! - NUL-terminated UTF-8 strings (`size = len + 1`).
//! - Empty lists and empty maps are omitted on the wire.
//! - Container elements write a single `(wire_type << 4) | size_nibble` descriptor before element 0
//!   (forcing `0x1F` for strings and `0xBF` for blobs so every element carries its own varint
//!   length), and omit the descriptor for elements `1..N`.

use std::collections::BTreeMap;

use bytes::Bytes;
use thiserror::Error;

use crate::heat2::{TAG_VALU, Tag, UNION_UNSET};

/// Maximum nesting depth allowed when decoding untrusted Blaze 2.x Heat2 payloads.
pub const MAX_HEAT2_DEPTH: usize = 32;
/// Maximum list or map element count allowed when decoding untrusted Blaze 2.x Heat2 payloads.
pub const MAX_HEAT2_COLLECTION_LEN: usize = 16_384;
/// Union active member sentinel indicating no active member (`VALU_NONE = 0x7F`).
pub const UNION_ACTIVE_NONE: u8 = UNION_UNSET;

/// Errors returned by the Blaze 2.x fixed-width Heat2 codec and TDF serializers.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Heat2V2Error {
    #[error("unexpected end of buffer while reading {context}")]
    Truncated { context: &'static str },

    #[error("invalid Blaze 2.x Heat2 wire type nibble {0:#x}")]
    InvalidWireType(u8),

    #[error("Blaze 2.x Heat2 varint exceeds supported 28-bit range")]
    VarintOverflow,

    #[error("Blaze 2.x Heat2 nesting depth exceeded maximum ({max})")]
    MaxDepthExceeded { max: usize },

    #[error("Blaze 2.x Heat2 collection length {actual} exceeds maximum ({max})")]
    MaxCollectionExceeded { actual: usize, max: usize },

    #[error("Blaze 2.x Heat2 string payload is missing trailing NUL byte")]
    MissingStringNul,

    #[error("Blaze 2.x Heat2 string payload is not valid UTF-8")]
    InvalidUtf8,

    #[error(
        "Blaze 2.x Heat2 integer field width mismatch: expected {expected} bytes, got {actual}"
    )]
    InvalidIntegerWidth { expected: usize, actual: usize },

    #[error(
        "Blaze 2.x Heat2 tag {tag} has unexpected wire type: expected {expected}, got {actual}"
    )]
    TypeMismatch {
        tag: String,
        expected: &'static str,
        actual: &'static str,
    },

    #[error("Blaze 2.x Heat2 list contains heterogeneous element wire types")]
    HeterogeneousList,

    #[error("Blaze 2.x Heat2 map contains heterogeneous key or value wire types")]
    HeterogeneousMap,

    #[error("Blaze 2.x Heat2 struct contains invalid tag byte 0x00 in non-terminator position")]
    InvalidTag,

    #[error("invalid field value for {field}: {reason}")]
    InvalidFieldValue {
        field: &'static str,
        reason: &'static str,
    },
}

/// Blaze 2.x Heat2 wire type nibble (`byte3 >> 4`, values `0x00..=0x0D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WireType {
    Struct = 0x00,
    String = 0x01,
    Int8 = 0x02,
    UInt8 = 0x03,
    Int16 = 0x04,
    UInt16 = 0x05,
    Int32 = 0x06,
    UInt32 = 0x07,
    Int64 = 0x08,
    UInt64 = 0x09,
    List = 0x0A,
    Blob = 0x0B,
    Map = 0x0C,
    Union = 0x0D,
}

impl WireType {
    /// Human-readable wire type label for diagnostics and error messages.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Struct => "struct",
            Self::String => "string",
            Self::Int8 => "int8/bool",
            Self::UInt8 => "uint8",
            Self::Int16 => "int16",
            Self::UInt16 => "uint16",
            Self::Int32 => "int32",
            Self::UInt32 => "uint32",
            Self::Int64 => "int64",
            Self::UInt64 => "uint64",
            Self::List => "list",
            Self::Blob => "blob",
            Self::Map => "map",
            Self::Union => "union",
        }
    }
}

impl TryFrom<u8> for WireType {
    type Error = Heat2V2Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Struct),
            0x01 => Ok(Self::String),
            0x02 => Ok(Self::Int8),
            0x03 => Ok(Self::UInt8),
            0x04 => Ok(Self::Int16),
            0x05 => Ok(Self::UInt16),
            0x06 => Ok(Self::Int32),
            0x07 => Ok(Self::UInt32),
            0x08 => Ok(Self::Int64),
            0x09 => Ok(Self::UInt64),
            0x0A => Ok(Self::List),
            0x0B => Ok(Self::Blob),
            0x0C => Ok(Self::Map),
            0x0D => Ok(Self::Union),
            other => Err(Heat2V2Error::InvalidWireType(other)),
        }
    }
}

/// Ordered Blaze 2.x TDF struct map guaranteed to serialize members in strictly ascending [`Tag`] order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Heat2Struct {
    pub fields: BTreeMap<Tag, Heat2Value>,
}

impl Heat2Struct {
    #[must_use]
    pub fn new() -> Self {
        Self {
            fields: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, tag: Tag, value: Heat2Value) {
        self.fields.insert(tag, value);
    }

    pub fn insert_bool(&mut self, tag: Tag, value: bool) {
        self.fields.insert(tag, Heat2Value::Int8(i8::from(value)));
    }

    pub fn insert_i8(&mut self, tag: Tag, value: i8) {
        self.fields.insert(tag, Heat2Value::Int8(value));
    }

    pub fn insert_u8(&mut self, tag: Tag, value: u8) {
        self.fields.insert(tag, Heat2Value::UInt8(value));
    }

    pub fn insert_i16(&mut self, tag: Tag, value: i16) {
        self.fields.insert(tag, Heat2Value::Int16(value));
    }

    pub fn insert_u16(&mut self, tag: Tag, value: u16) {
        self.fields.insert(tag, Heat2Value::UInt16(value));
    }

    pub fn insert_i32(&mut self, tag: Tag, value: i32) {
        self.fields.insert(tag, Heat2Value::Int32(value));
    }

    pub fn insert_u32(&mut self, tag: Tag, value: u32) {
        self.fields.insert(tag, Heat2Value::UInt32(value));
    }

    pub fn insert_i64(&mut self, tag: Tag, value: i64) {
        self.fields.insert(tag, Heat2Value::Int64(value));
    }

    pub fn insert_u64(&mut self, tag: Tag, value: u64) {
        self.fields.insert(tag, Heat2Value::UInt64(value));
    }

    pub fn insert_string(&mut self, tag: Tag, value: impl Into<String>) {
        self.fields.insert(tag, Heat2Value::String(value.into()));
    }

    pub fn insert_blob(&mut self, tag: Tag, value: Vec<u8>) {
        self.fields.insert(tag, Heat2Value::Blob(value));
    }

    pub fn insert_struct(&mut self, tag: Tag, value: Self) {
        self.fields.insert(tag, Heat2Value::Struct(value));
    }

    pub fn insert_list(&mut self, tag: Tag, value: Vec<Heat2Value>) {
        if !value.is_empty() {
            self.fields.insert(tag, Heat2Value::List(value));
        }
    }

    pub fn insert_map(&mut self, tag: Tag, value: Vec<(Heat2Value, Heat2Value)>) {
        if !value.is_empty() {
            self.fields.insert(tag, Heat2Value::Map(value));
        }
    }

    pub fn insert_union(&mut self, tag: Tag, active_member: u8, value: Option<Heat2Value>) {
        self.fields.insert(
            tag,
            Heat2Value::Union {
                active_member,
                value: value.map(Box::new),
            },
        );
    }

    #[must_use]
    pub fn get(&self, tag: Tag) -> Option<&Heat2Value> {
        self.fields.get(&tag)
    }

    pub fn get_string(&self, tag: Tag) -> Result<Option<&str>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::String(s)) => Ok(Some(s.as_str())),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "string",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_blob(&self, tag: Tag) -> Result<Option<&[u8]>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Blob(b)) => Ok(Some(b.as_slice())),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "blob",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_bool(&self, tag: Tag) -> Result<Option<bool>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Int8(v)) => Ok(Some(*v != 0)),
            Some(Heat2Value::UInt8(v)) => Ok(Some(*v != 0)),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "int8/bool",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_u16(&self, tag: Tag) -> Result<Option<u16>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::UInt16(v)) => Ok(Some(*v)),
            Some(Heat2Value::Int16(v)) => Ok(Some(*v as u16)),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "uint16",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_i32(&self, tag: Tag) -> Result<Option<i32>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Int32(v)) => Ok(Some(*v)),
            Some(Heat2Value::UInt32(v)) => Ok(Some(*v as i32)),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "int32",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_u32(&self, tag: Tag) -> Result<Option<u32>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::UInt32(v)) => Ok(Some(*v)),
            Some(Heat2Value::Int32(v)) => Ok(Some(*v as u32)),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "uint32",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_i64(&self, tag: Tag) -> Result<Option<i64>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Int64(v)) => Ok(Some(*v)),
            Some(Heat2Value::UInt64(v)) => Ok(Some(*v as i64)),
            Some(Heat2Value::Int32(v)) => Ok(Some(i64::from(*v))),
            Some(Heat2Value::UInt32(v)) => Ok(Some(i64::from(*v))),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "int64",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_u64(&self, tag: Tag) -> Result<Option<u64>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::UInt64(v)) => Ok(Some(*v)),
            Some(Heat2Value::Int64(v)) => Ok(Some(*v as u64)),
            Some(Heat2Value::UInt32(v)) => Ok(Some(u64::from(*v))),
            Some(Heat2Value::Int32(v)) => Ok(Some(*v as u64)),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "uint64",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_struct(&self, tag: Tag) -> Result<Option<&Self>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Struct(s)) => Ok(Some(s)),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "struct",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_list(&self, tag: Tag) -> Result<Option<&[Heat2Value]>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::List(items)) => Ok(Some(items.as_slice())),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "list",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_map(&self, tag: Tag) -> Result<Option<&[(Heat2Value, Heat2Value)]>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Map(entries)) => Ok(Some(entries.as_slice())),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "map",
                actual: other.wire_type().name(),
            }),
        }
    }

    pub fn get_union(&self, tag: Tag) -> Result<Option<(u8, Option<&Heat2Value>)>, Heat2V2Error> {
        match self.fields.get(&tag) {
            None => Ok(None),
            Some(Heat2Value::Union {
                active_member,
                value,
            }) => Ok(Some((*active_member, value.as_deref()))),
            Some(other) => Err(Heat2V2Error::TypeMismatch {
                tag: tag.decode_ascii(),
                expected: "union",
                actual: other.wire_type().name(),
            }),
        }
    }

    /// Encodes this struct as a root Blaze 2.x Heat2 TDF payload (member TLVs without outer terminator).
    pub fn encode_root(&self) -> Result<Vec<u8>, Heat2V2Error> {
        let mut out = Vec::with_capacity(128);
        encode_struct_body(self, &mut out, 0)?;
        Ok(out)
    }

    /// Decodes a root Blaze 2.x Heat2 TDF payload into a [`Heat2Struct`].
    pub fn decode_root(bytes: &[u8]) -> Result<Self, Heat2V2Error> {
        let mut reader = Heat2Reader::new(bytes);
        reader.read_root_struct()
    }

    /// Returns a non-secret summary of top-level member tags and wire types (e.g. `"NAME:string"`),
    /// safe for diagnostics without exposing field values or credential bytes.
    #[must_use]
    pub fn field_summary(&self) -> Vec<String> {
        self.fields
            .iter()
            .map(|(tag, val)| format!("{}:{}", tag.decode_ascii(), val.wire_type().name()))
            .collect()
    }
}

/// Self-describing Blaze 2.x Heat2 value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heat2Value {
    Struct(Heat2Struct),
    String(String),
    Int8(i8),
    UInt8(u8),
    Int16(i16),
    UInt16(u16),
    Int32(i32),
    UInt32(u32),
    Int64(i64),
    UInt64(u64),
    List(Vec<Self>),
    Blob(Vec<u8>),
    Map(Vec<(Self, Self)>),
    Union {
        active_member: u8,
        value: Option<Box<Self>>,
    },
}

impl Heat2Value {
    #[must_use]
    pub const fn wire_type(&self) -> WireType {
        match self {
            Self::Struct(_) => WireType::Struct,
            Self::String(_) => WireType::String,
            Self::Int8(_) => WireType::Int8,
            Self::UInt8(_) => WireType::UInt8,
            Self::Int16(_) => WireType::Int16,
            Self::UInt16(_) => WireType::UInt16,
            Self::Int32(_) => WireType::Int32,
            Self::UInt32(_) => WireType::UInt32,
            Self::Int64(_) => WireType::Int64,
            Self::UInt64(_) => WireType::UInt64,
            Self::List(_) => WireType::List,
            Self::Blob(_) => WireType::Blob,
            Self::Map(_) => WireType::Map,
            Self::Union { .. } => WireType::Union,
        }
    }

    /// Coerces an integer or string Heat2 value into its string representation.
    #[must_use]
    pub fn to_lossy_string(&self) -> Option<String> {
        match self {
            Self::String(s) => Some(s.clone()),
            Self::Int8(v) => Some(v.to_string()),
            Self::UInt8(v) => Some(v.to_string()),
            Self::Int16(v) => Some(v.to_string()),
            Self::UInt16(v) => Some(v.to_string()),
            Self::Int32(v) => Some(v.to_string()),
            Self::UInt32(v) => Some(v.to_string()),
            Self::Int64(v) => Some(v.to_string()),
            Self::UInt64(v) => Some(v.to_string()),
            _ => None,
        }
    }

    /// Coerces any integer Heat2 value to a `u32`.
    #[must_use]
    pub const fn as_u32_lossy(&self) -> Option<u32> {
        match self {
            Self::UInt32(v) => Some(*v),
            Self::Int32(v) => Some(*v as u32),
            Self::UInt64(v) => Some(*v as u32),
            Self::Int64(v) => Some(*v as u32),
            Self::UInt16(v) => Some(*v as u32),
            Self::Int16(v) => Some(*v as u32),
            Self::UInt8(v) => Some(*v as u32),
            Self::Int8(v) => Some(*v as u32),
            _ => None,
        }
    }
}

/// Trait implemented by strongly-typed Blaze 2.x TDF request/response/notification structs.
///
/// Uses `encode_heat2` / `decode_heat2` so structs shared with Blaze 3.x (which expose an
/// inherent `encode_tdf(&self) -> heat2::TdfStruct`) never experience method-resolution shadowing.
pub trait TdfMessage: Sized {
    fn to_heat2(&self) -> Heat2Struct;
    fn from_heat2(s: &Heat2Struct) -> Result<Self, Heat2V2Error>;

    /// Serialize this message directly to Blaze 2.x fixed-width Heat2 wire bytes.
    fn encode_heat2(&self) -> Result<Vec<u8>, Heat2V2Error> {
        self.to_heat2().encode_root()
    }

    /// Deserialize this message directly from Blaze 2.x fixed-width Heat2 wire bytes.
    fn decode_heat2(bytes: &[u8]) -> Result<Self, Heat2V2Error> {
        let parsed = Heat2Struct::decode_root(bytes)?;
        Self::from_heat2(&parsed)
    }
}

/// Encode a root Blaze 2.x [`Heat2Struct`] into [`Bytes`].
pub fn encode_tdf_root(body: &Heat2Struct) -> Result<Bytes, Heat2V2Error> {
    body.encode_root().map(Bytes::from)
}

/// Decode a root Blaze 2.x Heat2 TDF payload into a [`Heat2Struct`].
pub fn decode_tdf_root(bytes: &[u8]) -> Result<Heat2Struct, Heat2V2Error> {
    Heat2Struct::decode_root(bytes)
}

/// Encodes an unsigned integer using Blaze 2.x big-endian base-128 varint format (up to 28 bits).
pub fn write_varint(out: &mut Vec<u8>, value: u32) -> Result<(), Heat2V2Error> {
    if value < 0x80 {
        out.push(value as u8);
        Ok(())
    } else if value < 0x4000 {
        out.push((((value >> 7) & 0x7F) as u8) | 0x80);
        out.push((value & 0x7F) as u8);
        Ok(())
    } else if value < 0x0020_0000 {
        out.push((((value >> 14) & 0x7F) as u8) | 0x80);
        out.push((((value >> 7) & 0x7F) as u8) | 0x80);
        out.push((value & 0x7F) as u8);
        Ok(())
    } else if value < 0x1000_0000 {
        out.push((((value >> 21) & 0x7F) as u8) | 0x80);
        out.push((((value >> 14) & 0x7F) as u8) | 0x80);
        out.push((((value >> 7) & 0x7F) as u8) | 0x80);
        out.push((value & 0x7F) as u8);
        Ok(())
    } else {
        Err(Heat2V2Error::VarintOverflow)
    }
}

fn write_type_and_size(
    out: &mut Vec<u8>,
    wire_type: WireType,
    size: u32,
    force_varint: bool,
) -> Result<(), Heat2V2Error> {
    if !force_varint && size < 15 {
        out.push(((wire_type as u8) << 4) | (size as u8));
        Ok(())
    } else {
        out.push(((wire_type as u8) << 4) | 0x0F);
        write_varint(out, size)
    }
}

fn write_member_header(
    out: &mut Vec<u8>,
    tag: Tag,
    wire_type: WireType,
    size: u32,
) -> Result<(), Heat2V2Error> {
    out.extend_from_slice(&tag.to_wire_bytes());
    write_type_and_size(out, wire_type, size, false)
}

fn encode_struct_body(
    s: &Heat2Struct,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<(), Heat2V2Error> {
    if depth > MAX_HEAT2_DEPTH {
        return Err(Heat2V2Error::MaxDepthExceeded {
            max: MAX_HEAT2_DEPTH,
        });
    }
    for (&tag, value) in &s.fields {
        encode_tagged_value(tag, value, out, depth)?;
    }
    Ok(())
}

fn encode_tagged_value(
    tag: Tag,
    value: &Heat2Value,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<(), Heat2V2Error> {
    match value {
        Heat2Value::Struct(inner) => {
            write_member_header(out, tag, WireType::Struct, 0)?;
            encode_struct_body(inner, out, depth + 1)?;
            out.push(0x00);
            Ok(())
        }
        Heat2Value::String(s) => {
            let len_with_nul = u32::try_from(s.len().saturating_add(1))
                .map_err(|_| Heat2V2Error::VarintOverflow)?;
            write_member_header(out, tag, WireType::String, len_with_nul)?;
            out.extend_from_slice(s.as_bytes());
            out.push(0x00);
            Ok(())
        }
        Heat2Value::Int8(v) => {
            write_member_header(out, tag, WireType::Int8, 1)?;
            out.push(*v as u8);
            Ok(())
        }
        Heat2Value::UInt8(v) => {
            write_member_header(out, tag, WireType::UInt8, 1)?;
            out.push(*v);
            Ok(())
        }
        Heat2Value::Int16(v) => {
            write_member_header(out, tag, WireType::Int16, 2)?;
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::UInt16(v) => {
            write_member_header(out, tag, WireType::UInt16, 2)?;
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::Int32(v) => {
            write_member_header(out, tag, WireType::Int32, 4)?;
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::UInt32(v) => {
            write_member_header(out, tag, WireType::UInt32, 4)?;
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::Int64(v) => {
            write_member_header(out, tag, WireType::Int64, 8)?;
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::UInt64(v) => {
            write_member_header(out, tag, WireType::UInt64, 8)?;
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::Blob(bytes) => {
            let len = u32::try_from(bytes.len()).map_err(|_| Heat2V2Error::VarintOverflow)?;
            write_member_header(out, tag, WireType::Blob, len)?;
            out.extend_from_slice(bytes);
            Ok(())
        }
        Heat2Value::List(items) => {
            if items.is_empty() {
                return Ok(());
            }
            let first_type = items[0].wire_type();
            if items.iter().any(|item| item.wire_type() != first_type) {
                return Err(Heat2V2Error::HeterogeneousList);
            }
            let count = u32::try_from(items.len()).map_err(|_| Heat2V2Error::VarintOverflow)?;
            // 1-dimensional list: byte3 = 0xA1, followed by varint(count).
            write_member_header(out, tag, WireType::List, 1)?;
            write_varint(out, count)?;
            for (idx, item) in items.iter().enumerate() {
                encode_container_element(item, idx == 0, out, depth + 1)?;
            }
            Ok(())
        }
        Heat2Value::Map(entries) => {
            if entries.is_empty() {
                return Ok(());
            }
            let first_k = entries[0].0.wire_type();
            let first_v = entries[0].1.wire_type();
            if entries
                .iter()
                .any(|(k, v)| k.wire_type() != first_k || v.wire_type() != first_v)
            {
                return Err(Heat2V2Error::HeterogeneousMap);
            }
            let count = u32::try_from(entries.len()).map_err(|_| Heat2V2Error::VarintOverflow)?;
            write_member_header(out, tag, WireType::Map, count)?;
            for (idx, (k, v)) in entries.iter().enumerate() {
                let write_desc = idx == 0;
                encode_container_element(k, write_desc, out, depth + 1)?;
                encode_container_element(v, write_desc, out, depth + 1)?;
            }
            Ok(())
        }
        Heat2Value::Union {
            active_member,
            value: active_val,
        } => {
            if *active_member != UNION_ACTIVE_NONE && active_val.is_none() {
                return Err(Heat2V2Error::InvalidFieldValue {
                    field: "union",
                    reason: "active union member requires a VALU payload",
                });
            }
            write_member_header(out, tag, WireType::Union, 0)?;
            write_varint(out, u32::from(*active_member))?;
            if *active_member != UNION_ACTIVE_NONE
                && let Some(inner) = active_val
            {
                encode_tagged_value(TAG_VALU, inner, out, depth + 1)?;
            }
            Ok(())
        }
    }
}

fn encode_container_element(
    value: &Heat2Value,
    is_first: bool,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<(), Heat2V2Error> {
    if depth > MAX_HEAT2_DEPTH {
        return Err(Heat2V2Error::MaxDepthExceeded {
            max: MAX_HEAT2_DEPTH,
        });
    }
    match value {
        Heat2Value::Struct(inner) => {
            if is_first {
                write_type_and_size(out, WireType::Struct, 0, false)?;
            }
            encode_struct_body(inner, out, depth + 1)?;
            out.push(0x00);
            Ok(())
        }
        Heat2Value::String(s) => {
            let len_with_nul = u32::try_from(s.len().saturating_add(1))
                .map_err(|_| Heat2V2Error::VarintOverflow)?;
            if is_first {
                write_type_and_size(out, WireType::String, len_with_nul, true)?;
            } else {
                write_varint(out, len_with_nul)?;
            }
            out.extend_from_slice(s.as_bytes());
            out.push(0x00);
            Ok(())
        }
        Heat2Value::Blob(bytes) => {
            let len = u32::try_from(bytes.len()).map_err(|_| Heat2V2Error::VarintOverflow)?;
            if is_first {
                write_type_and_size(out, WireType::Blob, len, true)?;
            } else {
                write_varint(out, len)?;
            }
            out.extend_from_slice(bytes);
            Ok(())
        }
        Heat2Value::Int8(v) => {
            if is_first {
                write_type_and_size(out, WireType::Int8, 1, false)?;
            }
            out.push(*v as u8);
            Ok(())
        }
        Heat2Value::UInt8(v) => {
            if is_first {
                write_type_and_size(out, WireType::UInt8, 1, false)?;
            }
            out.push(*v);
            Ok(())
        }
        Heat2Value::Int16(v) => {
            if is_first {
                write_type_and_size(out, WireType::Int16, 2, false)?;
            }
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::UInt16(v) => {
            if is_first {
                write_type_and_size(out, WireType::UInt16, 2, false)?;
            }
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::Int32(v) => {
            if is_first {
                write_type_and_size(out, WireType::Int32, 4, false)?;
            }
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::UInt32(v) => {
            if is_first {
                write_type_and_size(out, WireType::UInt32, 4, false)?;
            }
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::Int64(v) => {
            if is_first {
                write_type_and_size(out, WireType::Int64, 8, false)?;
            }
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::UInt64(v) => {
            if is_first {
                write_type_and_size(out, WireType::UInt64, 8, false)?;
            }
            out.extend_from_slice(&v.to_be_bytes());
            Ok(())
        }
        Heat2Value::Union {
            active_member,
            value: active_val,
        } => {
            if *active_member != UNION_ACTIVE_NONE && active_val.is_none() {
                return Err(Heat2V2Error::InvalidFieldValue {
                    field: "union",
                    reason: "active union member requires a VALU payload",
                });
            }
            if is_first {
                write_type_and_size(out, WireType::Union, 0, false)?;
            }
            write_varint(out, u32::from(*active_member))?;
            if *active_member != UNION_ACTIVE_NONE
                && let Some(inner) = active_val
            {
                encode_tagged_value(TAG_VALU, inner, out, depth + 1)?;
            }
            Ok(())
        }
        Heat2Value::List(_) | Heat2Value::Map(_) => Err(Heat2V2Error::InvalidFieldValue {
            field: "container_element",
            reason: "nested anonymous lists/maps without struct wrapper are unsupported",
        }),
    }
}

/// Bounded Blaze 2.x Heat2 wire decoder.
pub struct Heat2Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Heat2Reader<'a> {
    #[must_use]
    pub const fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    fn peek_u8(&self) -> Option<u8> {
        self.buf.get(self.pos).copied()
    }

    fn read_u8(&mut self, context: &'static str) -> Result<u8, Heat2V2Error> {
        let b = *self
            .buf
            .get(self.pos)
            .ok_or(Heat2V2Error::Truncated { context })?;
        self.pos += 1;
        Ok(b)
    }

    fn read_exact(&mut self, len: usize, context: &'static str) -> Result<&'a [u8], Heat2V2Error> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or(Heat2V2Error::Truncated { context })?;
        if end > self.buf.len() {
            return Err(Heat2V2Error::Truncated { context });
        }
        let slice = &self.buf[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    /// Reads one Blaze 2.x big-endian unsigned base-128 varint (up to 4 bytes / 28 bits).
    pub fn read_varint(&mut self) -> Result<u32, Heat2V2Error> {
        let mut acc: u32 = 0;
        for _ in 0..4 {
            let b = self.read_u8("varint")?;
            acc = (acc << 7) | u32::from(b & 0x7F);
            if (b & 0x80) == 0 {
                return Ok(acc);
            }
        }
        Err(Heat2V2Error::VarintOverflow)
    }

    fn read_size_from_nibble(&mut self, nibble: u8) -> Result<usize, Heat2V2Error> {
        if nibble == 0x0F {
            Ok(self.read_varint()? as usize)
        } else {
            Ok(usize::from(nibble))
        }
    }

    /// Reads the root TDF payload until EOF (stopping cleanly if a trailing `0x00` occurs).
    pub fn read_root_struct(&mut self) -> Result<Heat2Struct, Heat2V2Error> {
        self.read_struct_members(false, 0)
    }

    fn read_struct_members(
        &mut self,
        expect_terminator: bool,
        depth: usize,
    ) -> Result<Heat2Struct, Heat2V2Error> {
        if depth > MAX_HEAT2_DEPTH {
            return Err(Heat2V2Error::MaxDepthExceeded {
                max: MAX_HEAT2_DEPTH,
            });
        }
        let mut result = Heat2Struct::new();
        loop {
            match self.peek_u8() {
                None => {
                    if expect_terminator {
                        return Err(Heat2V2Error::Truncated {
                            context: "struct terminator 0x00",
                        });
                    }
                    break;
                }
                Some(0x00) => {
                    self.pos += 1;
                    break;
                }
                Some(_) => {
                    let (tag, value) = self.read_tagged_member(depth)?;
                    result.fields.insert(tag, value);
                }
            }
        }
        Ok(result)
    }

    fn read_tagged_member(&mut self, depth: usize) -> Result<(Tag, Heat2Value), Heat2V2Error> {
        let hdr = self.read_exact(4, "member header")?;
        if hdr[0] == 0x00 {
            return Err(Heat2V2Error::InvalidTag);
        }
        let tag = Tag::from_wire_bytes([hdr[0], hdr[1], hdr[2]]);
        let wire_type = WireType::try_from(hdr[3] >> 4)?;
        let size_nibble = hdr[3] & 0x0F;
        let value = self.read_value_body(wire_type, size_nibble, depth)?;
        Ok((tag, value))
    }

    fn read_value_body(
        &mut self,
        wire_type: WireType,
        size_nibble: u8,
        depth: usize,
    ) -> Result<Heat2Value, Heat2V2Error> {
        if depth > MAX_HEAT2_DEPTH {
            return Err(Heat2V2Error::MaxDepthExceeded {
                max: MAX_HEAT2_DEPTH,
            });
        }
        match wire_type {
            WireType::Struct => {
                let _ = self.read_size_from_nibble(size_nibble)?;
                let s = self.read_struct_members(true, depth + 1)?;
                Ok(Heat2Value::Struct(s))
            }
            WireType::String => {
                let len = self.read_size_from_nibble(size_nibble)?;
                let raw = self.read_exact(len, "string")?;
                let content = match raw.last() {
                    Some(&0x00) => &raw[..raw.len() - 1],
                    None => &[],
                    Some(_) => return Err(Heat2V2Error::MissingStringNul),
                };
                let text = std::str::from_utf8(content)
                    .map_err(|_| Heat2V2Error::InvalidUtf8)?
                    .to_owned();
                Ok(Heat2Value::String(text))
            }
            WireType::Int8 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 1 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 1,
                        actual: len,
                    });
                }
                let b = self.read_u8("int8")?;
                Ok(Heat2Value::Int8(b as i8))
            }
            WireType::UInt8 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 1 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 1,
                        actual: len,
                    });
                }
                let b = self.read_u8("uint8")?;
                Ok(Heat2Value::UInt8(b))
            }
            WireType::Int16 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 2 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 2,
                        actual: len,
                    });
                }
                let b = self.read_exact(2, "int16")?;
                Ok(Heat2Value::Int16(i16::from_be_bytes([b[0], b[1]])))
            }
            WireType::UInt16 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 2 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 2,
                        actual: len,
                    });
                }
                let b = self.read_exact(2, "uint16")?;
                Ok(Heat2Value::UInt16(u16::from_be_bytes([b[0], b[1]])))
            }
            WireType::Int32 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 4 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 4,
                        actual: len,
                    });
                }
                let b = self.read_exact(4, "int32")?;
                Ok(Heat2Value::Int32(i32::from_be_bytes([
                    b[0], b[1], b[2], b[3],
                ])))
            }
            WireType::UInt32 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 4 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 4,
                        actual: len,
                    });
                }
                let b = self.read_exact(4, "uint32")?;
                Ok(Heat2Value::UInt32(u32::from_be_bytes([
                    b[0], b[1], b[2], b[3],
                ])))
            }
            WireType::Int64 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 8 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 8,
                        actual: len,
                    });
                }
                let b = self.read_exact(8, "int64")?;
                Ok(Heat2Value::Int64(i64::from_be_bytes([
                    b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
                ])))
            }
            WireType::UInt64 => {
                let len = self.read_size_from_nibble(size_nibble)?;
                if len != 8 {
                    return Err(Heat2V2Error::InvalidIntegerWidth {
                        expected: 8,
                        actual: len,
                    });
                }
                let b = self.read_exact(8, "uint64")?;
                Ok(Heat2Value::UInt64(u64::from_be_bytes([
                    b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
                ])))
            }
            WireType::Blob => {
                let len = self.read_size_from_nibble(size_nibble)?;
                let raw = self.read_exact(len, "blob")?;
                Ok(Heat2Value::Blob(raw.to_vec()))
            }
            WireType::List => {
                let dims = self.read_size_from_nibble(size_nibble)?;
                if dims == 0 {
                    return Ok(Heat2Value::List(Vec::new()));
                }
                if dims > MAX_HEAT2_DEPTH {
                    return Err(Heat2V2Error::MaxDepthExceeded {
                        max: MAX_HEAT2_DEPTH,
                    });
                }
                let mut total_count: usize = 1;
                for _ in 0..dims {
                    let dim_len = self.read_varint()? as usize;
                    total_count = total_count.checked_mul(dim_len).ok_or(
                        Heat2V2Error::MaxCollectionExceeded {
                            actual: usize::MAX,
                            max: MAX_HEAT2_COLLECTION_LEN,
                        },
                    )?;
                    if total_count > MAX_HEAT2_COLLECTION_LEN {
                        return Err(Heat2V2Error::MaxCollectionExceeded {
                            actual: total_count,
                            max: MAX_HEAT2_COLLECTION_LEN,
                        });
                    }
                }
                if total_count == 0 {
                    return Ok(Heat2Value::List(Vec::new()));
                }
                let elem_desc = self.read_u8("list element descriptor")?;
                let elem_type = WireType::try_from(elem_desc >> 4)?;
                let elem_nibble = elem_desc & 0x0F;
                let mut items = Vec::with_capacity(total_count.min(self.remaining()).min(256));
                for _ in 0..total_count {
                    items.push(self.read_value_body(elem_type, elem_nibble, depth + 1)?);
                }
                Ok(Heat2Value::List(items))
            }
            WireType::Map => {
                let count = self.read_size_from_nibble(size_nibble)?;
                if count > MAX_HEAT2_COLLECTION_LEN {
                    return Err(Heat2V2Error::MaxCollectionExceeded {
                        actual: count,
                        max: MAX_HEAT2_COLLECTION_LEN,
                    });
                }
                if count == 0 {
                    return Ok(Heat2Value::Map(Vec::new()));
                }
                // Entry 0 carries key_desc + key_0 + val_desc + val_0.
                // Entries 1..count reuse key_desc and val_desc without repeating them.
                let key_desc = self.read_u8("map key descriptor")?;
                let key_type = WireType::try_from(key_desc >> 4)?;
                let key_nibble = key_desc & 0x0F;
                let first_key = self.read_value_body(key_type, key_nibble, depth + 1)?;

                let val_desc = self.read_u8("map value descriptor")?;
                let val_type = WireType::try_from(val_desc >> 4)?;
                let val_nibble = val_desc & 0x0F;
                let first_val = self.read_value_body(val_type, val_nibble, depth + 1)?;

                let mut entries =
                    Vec::with_capacity(count.min(self.remaining().saturating_add(1)).min(256));
                entries.push((first_key, first_val));
                for _ in 1..count {
                    let k = self.read_value_body(key_type, key_nibble, depth + 1)?;
                    let v = self.read_value_body(val_type, val_nibble, depth + 1)?;
                    entries.push((k, v));
                }
                Ok(Heat2Value::Map(entries))
            }
            WireType::Union => {
                let _ = self.read_size_from_nibble(size_nibble)?;
                let active_raw = self.read_varint()?;
                let active_member =
                    u8::try_from(active_raw).map_err(|_| Heat2V2Error::InvalidFieldValue {
                        field: "union.active_member",
                        reason: "active member index exceeds u8",
                    })?;
                if active_member == UNION_ACTIVE_NONE {
                    return Ok(Heat2Value::Union {
                        active_member,
                        value: None,
                    });
                }
                let (_valu_tag, inner_val) = self.read_tagged_member(depth + 1)?;
                Ok(Heat2Value::Union {
                    active_member,
                    value: Some(Box::new(inner_val)),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests;
