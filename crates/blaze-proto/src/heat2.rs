//! Unified EA Blaze Heat2 TDF binary wire codec supporting Blaze 3.x and Blaze 14.x.
//!
//! Wire invariants:
//! - Signed-magnitude varints (`0x80` continuation, `0x40` negative sign in byte 0), safely
//!   round-tripping `i64::MIN` with `overflow-checks = true`.
//! - 24-bit packed tags (`1..=4` ASCII chars in `0x20..=0x5F`, 6 bits each in bits `31..8`),
//!   emitted in ascending packed-tag order via [`TdfStruct`]'s `BTreeMap`.
//! - `TimeValue` serializes on the wire as `WireType::Integer (0)`.
//! - `HNET` (`TdfPtrVector<TdfUnion>`) carries element type `WireType::Struct (3)` while encoding
//!   each element as an untagged union (`active: u8` + struct body + `0x00`, no `VALU`).
//! - `TdfMap<TdfString, _>` keys sort with [`cmp_tdf_string_ci`] to match EA's `eastl::vector_map`.
//! - `TdfMap<K, TdfVector<V>>` with `val_type == Struct (3)` (Blaze 14 matchmaking rules) decodes
//!   transparently.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::str::FromStr;

use bytes::{BufMut, Bytes, BytesMut};

use crate::error::WireError;

/// Default maximum TDF nesting depth.
pub const MAX_HEAT2_DEPTH: usize = 32;
/// Default maximum element count for lists, maps, and strings.
pub const MAX_HEAT2_COLLECTION: usize = 65_536;
/// Maximum byte length of a single decoded TDF blob (4 MiB).
pub const MAX_HEAT2_BLOB: usize = 4 * 1024 * 1024;
/// Maximum speculative quirk backtracks allowed while decoding a single Heat2 payload.
const MAX_HEAT2_BACKTRACKS: usize = 64;
/// Sentinel union active-member byte indicating an unset `TdfUnion`.
pub const UNION_UNSET: u8 = 0x7f;

/// Heat2 TDF field wire types (`0..=11`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WireType {
    Integer = 0,
    String = 1,
    Blob = 2,
    Struct = 3,
    List = 4,
    Map = 5,
    Union = 6,
    VariableTdf = 7,
    ObjectType = 8,
    ObjectId = 9,
    Float = 10,
    TimeValue = 11,
}

impl WireType {
    /// Normalize wire type for encoding (`TimeValue` writes as `Integer (0)`).
    const fn wire_encode_byte(self) -> u8 {
        match self {
            Self::TimeValue => Self::Integer as u8,
            other => other as u8,
        }
    }
}

impl TryFrom<u8> for WireType {
    type Error = WireError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Integer),
            1 => Ok(Self::String),
            2 => Ok(Self::Blob),
            3 => Ok(Self::Struct),
            4 => Ok(Self::List),
            5 => Ok(Self::Map),
            6 => Ok(Self::Union),
            7 => Ok(Self::VariableTdf),
            8 => Ok(Self::ObjectType),
            9 => Ok(Self::ObjectId),
            10 => Ok(Self::Float),
            11 => Ok(Self::TimeValue),
            other => Err(WireError::InvalidWireType(other)),
        }
    }
}

/// Packed 24-bit Heat2 tag stored in bits `31..8` of a big-endian `u32`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag(pub u32);

impl Tag {
    /// Pack a `1..=4` character ASCII tag at compile time (`0x20..=0x5F`).
    pub const fn from_str_const(s: &str) -> Self {
        Self::from_bytes_const(s.as_bytes())
    }

    /// Pack a `1..=4` byte ASCII tag at compile time (`0x20..=0x5F`).
    pub const fn from_bytes_const(b: &[u8]) -> Self {
        assert!(
            !b.is_empty() && b.len() <= 4,
            "Heat2 tag must be 1..=4 bytes"
        );
        let mut packed = 0u32;
        let mut i = 0;
        while i < b.len() {
            let ch = b[i];
            assert!(
                ch >= 0x20 && ch <= 0x5f,
                "Heat2 tag char out of 0x20..=0x5f"
            );
            packed |= ((ch - 0x20) as u32) << (26 - i * 6);
            i += 1;
        }
        Self(packed)
    }

    /// Fallible runtime tag parser (`1..=4` ASCII bytes in `0x20..=0x5F`).
    pub fn parse(s: &str) -> Result<Self, WireError> {
        let b = s.as_bytes();
        if b.is_empty() || b.len() > 4 || b.iter().any(|ch| !(0x20..=0x5f).contains(ch)) {
            return Err(WireError::InvalidTag(s.to_owned()));
        }
        Ok(Self::from_bytes_const(b))
    }

    pub const fn from_bytes_be(b0: u8, b1: u8, b2: u8) -> Self {
        Self(u32::from_be_bytes([b0, b1, b2, 0]))
    }

    pub const fn from_wire_bytes(b: [u8; 3]) -> Self {
        Self::from_bytes_be(b[0], b[1], b[2])
    }

    /// Construct a [`Tag`] from a pre-packed `u32` (low 8 bits masked to zero).
    pub const fn from_raw_u32(raw: u32) -> Self {
        Self(raw & 0xFFFF_FF00)
    }

    pub const fn to_bytes_be(self) -> [u8; 3] {
        let [b0, b1, b2, _] = self.0.to_be_bytes();
        [b0, b1, b2]
    }

    pub const fn to_wire_bytes(self) -> [u8; 3] {
        self.to_bytes_be()
    }

    pub const fn packed_u32(self) -> u32 {
        self.0
    }

    pub fn to_ascii_string(self) -> String {
        [26u32, 20, 14, 8]
            .into_iter()
            .map(|sh| ((self.0 >> sh) & 0x3f) as u8)
            .filter(|&c| c != 0)
            .map(|c| (c + 0x20) as char)
            .collect()
    }

    pub fn decode_ascii(self) -> String {
        self.to_ascii_string()
    }
}

impl FromStr for Tag {
    type Err = WireError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl fmt::Debug for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tag(\"{}\", 0x{:08x})", self.to_ascii_string(), self.0)
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_ascii_string())
    }
}

pub const TAG_VALU: Tag = Tag::from_str_const("VALU");
pub const TAG_HNET: Tag = Tag::from_str_const("HNET");

/// Encoding options controlling Heat2 dialect differences between Blaze SDK eras.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heat2EncodeOptions {
    /// When `true` (Blaze 3.x), empty lists and empty maps are omitted on the wire.
    pub omit_empty_collections: bool,
    /// When `true`, string and integer `TdfMap` keys are emitted in ascending Blaze order
    /// ([`cmp_tdf_string_ci`] for strings, numeric ascending for integers).
    pub sort_map_keys: bool,
}

impl Heat2EncodeOptions {
    /// Blaze 3.9 encoding (omits empty lists/maps, sorts map keys).
    pub const fn blaze_3_9() -> Self {
        Self {
            omit_empty_collections: true,
            sort_map_keys: true,
        }
    }

    /// Blaze 3.15 encoding (omits empty lists/maps, sorts map keys).
    pub const fn blaze_3_15() -> Self {
        Self {
            omit_empty_collections: true,
            sort_map_keys: true,
        }
    }

    /// Blaze 3.19 encoding (omits empty lists/maps, sorts map keys).
    pub const fn blaze_3_19() -> Self {
        Self {
            omit_empty_collections: true,
            sort_map_keys: true,
        }
    }

    /// Blaze 14.2 (Spring14) encoding (preserves empty lists/maps, sorts map keys).
    pub const fn blaze_14_2() -> Self {
        Self {
            omit_empty_collections: false,
            sort_map_keys: true,
        }
    }
}

impl Default for Heat2EncodeOptions {
    fn default() -> Self {
        Self::blaze_14_2()
    }
}

/// Build a [`TdfStruct`] concisely from `"TAG" => value` pairs.
///
/// Supports:
/// - `"TAG" => expr` (any type implementing `Into<TdfValue>`)
/// - `"TAG" => capped(str_expr, max_bytes)` (UTF-8 / NUL-safe capped string)
/// - `"TAG" =>? opt_expr` (inserts only when `Some(v)`)
#[macro_export]
macro_rules! tdf_struct {
    () => {
        $crate::heat2::TdfStruct::new()
    };
    ($($tt:tt)+) => {{
        let mut s = $crate::heat2::TdfStruct::new();
        $crate::__tdf_struct_fields!(s; $($tt)+);
        s
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tdf_struct_fields {
    ($s:ident;) => {};
    ($s:ident; $tag:expr => capped($val:expr, $max:expr) $(, $($rest:tt)*)?) => {
        $s = $s.with_str_capped($tag, $val, $max);
        $crate::__tdf_struct_fields!($s; $($($rest)*)?);
    };
    ($s:ident; $tag:expr =>? $opt:expr $(, $($rest:tt)*)?) => {
        if let ::core::option::Option::Some(v) = $opt {
            $s.set($tag, v);
        }
        $crate::__tdf_struct_fields!($s; $($($rest)*)?);
    };
    ($s:ident; $tag:expr => $val:expr $(, $($rest:tt)*)?) => {
        $s.set($tag, $val);
        $crate::__tdf_struct_fields!($s; $($($rest)*)?);
    };
}

macro_rules! impl_tdf_int_accessors {
    ($($with_fn:ident, $get_fn:ident, $ty:ty => $to_i64:expr, $from_i64:expr;)*) => {
        $(
            pub fn $with_fn(self, tag: &str, v: $ty) -> Self {
                self.with(tag, TdfValue::Int(($to_i64)(v)))
            }
            pub fn $get_fn(&self, tag: &str) -> Option<$ty> {
                self.get_int(tag).map($from_i64)
            }
        )*
    };
}

/// Heat2 struct backed by a `BTreeMap` so fields serialize in strictly ascending packed-tag order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TdfStruct {
    fields: BTreeMap<Tag, TdfValue>,
}

impl TdfStruct {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, tag: Tag, value: impl Into<TdfValue>) {
        self.fields.insert(tag, value.into());
    }

    pub fn set(&mut self, tag: &str, value: impl Into<TdfValue>) {
        self.fields.insert(Tag::from_str_const(tag), value.into());
    }

    pub fn remove(&mut self, tag: &str) -> Option<TdfValue> {
        self.fields.remove(&Tag::from_str_const(tag))
    }

    pub fn with(mut self, tag: &str, value: impl Into<TdfValue>) -> Self {
        self.set(tag, value);
        self
    }

    pub fn with_tag(mut self, tag: Tag, value: impl Into<TdfValue>) -> Self {
        self.insert(tag, value);
        self
    }

    impl_tdf_int_accessors! {
        with_i64, get_i64, i64 => |v| v, |v| v;
        with_i32, get_i32, i32 => i64::from, |v| v as i32;
        with_i16, get_i16, i16 => i64::from, |v| v as i16;
        with_i8,  get_i8,  i8  => i64::from, |v| v as i8;
        with_u64, get_u64, u64 => |v| v as i64, |v| v as u64;
        with_u32, get_u32, u32 => i64::from, |v| v as u32;
        with_u16, get_u16, u16 => i64::from, |v| v as u16;
        with_u8,  get_u8,  u8  => i64::from, |v| v as u8;
    }

    pub fn with_bool(self, tag: &str, v: bool) -> Self {
        self.with(tag, TdfValue::bool(v))
    }
    pub fn with_time_us(self, tag: &str, us: i64) -> Self {
        self.with(tag, TdfValue::TimeValue(us))
    }
    pub fn with_str(self, tag: &str, s: impl Into<String>) -> Self {
        self.with(tag, TdfValue::String(s.into()))
    }
    /// Insert a Heat2 string truncated at a valid UTF-8 boundary (and before any interior NUL)
    /// to at most `max_bytes` payload bytes (excluding the wire trailing NUL).
    pub fn with_str_capped(self, tag: &str, s: &str, max_bytes: usize) -> Self {
        self.with(
            tag,
            TdfValue::String(truncate_utf8_bytes(s, max_bytes).to_owned()),
        )
    }
    /// Validate that `s` contains no interior NUL and is at most `max_bytes` UTF-8 bytes
    /// (excluding the wire trailing NUL) before inserting it.
    pub fn try_with_str_max(
        self,
        tag: &str,
        s: impl Into<String>,
        max_bytes: usize,
    ) -> Result<Self, WireError> {
        let s = s.into();
        validate_heat2_string(&s, max_bytes)?;
        Ok(self.with(tag, TdfValue::String(s)))
    }
    pub fn with_blob(self, tag: &str, b: impl Into<Vec<u8>>) -> Self {
        self.with(tag, TdfValue::Blob(b.into()))
    }
    pub fn with_float(self, tag: &str, f: f32) -> Self {
        self.with(tag, TdfValue::Float(f))
    }
    pub fn with_struct(self, tag: &str, s: TdfStruct) -> Self {
        self.with(tag, TdfValue::Struct(s))
    }
    pub fn with_list(self, tag: &str, elem_type: WireType, items: Vec<TdfValue>) -> Self {
        self.with(tag, TdfValue::list(elem_type, items))
    }
    pub fn with_i64_list(self, tag: &str, items: impl IntoIterator<Item = i64>) -> Self {
        self.with_list(
            tag,
            WireType::Integer,
            items.into_iter().map(TdfValue::Int).collect(),
        )
    }
    pub fn with_u32_list(self, tag: &str, items: impl IntoIterator<Item = u32>) -> Self {
        self.with_i64_list(tag, items.into_iter().map(i64::from))
    }
    pub fn with_u16_list(self, tag: &str, items: impl IntoIterator<Item = u16>) -> Self {
        self.with_i64_list(tag, items.into_iter().map(i64::from))
    }
    pub fn with_str_list<S: Into<String>>(
        self,
        tag: &str,
        items: impl IntoIterator<Item = S>,
    ) -> Self {
        self.with_list(
            tag,
            WireType::String,
            items
                .into_iter()
                .map(|s| TdfValue::String(s.into()))
                .collect(),
        )
    }
    pub fn with_str_map<K: Into<String>, V: Into<String>>(
        self,
        tag: &str,
        entries: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        self.with(
            tag,
            TdfValue::Map {
                key_type: WireType::String,
                val_type: WireType::String,
                entries: entries
                    .into_iter()
                    .map(|(k, v)| (TdfValue::String(k.into()), TdfValue::String(v.into())))
                    .collect(),
            },
        )
    }
    pub fn with_str_struct_map<K: Into<String>>(
        self,
        tag: &str,
        entries: impl IntoIterator<Item = (K, TdfStruct)>,
    ) -> Self {
        self.with(
            tag,
            TdfValue::Map {
                key_type: WireType::String,
                val_type: WireType::Struct,
                entries: entries
                    .into_iter()
                    .map(|(k, v)| (TdfValue::String(k.into()), TdfValue::Struct(v)))
                    .collect(),
            },
        )
    }
    pub fn with_str_btree(self, tag: &str, map: &BTreeMap<String, String>) -> Self {
        self.with(tag, TdfValue::map_from_btree(map))
    }
    pub fn with_i64_struct_map(
        self,
        tag: &str,
        entries: impl IntoIterator<Item = (i64, TdfStruct)>,
    ) -> Self {
        self.with(
            tag,
            TdfValue::Map {
                key_type: WireType::Integer,
                val_type: WireType::Struct,
                entries: entries
                    .into_iter()
                    .map(|(k, v)| (TdfValue::Int(k), TdfValue::Struct(v)))
                    .collect(),
            },
        )
    }
    pub fn with_u32_struct_map(
        self,
        tag: &str,
        entries: impl IntoIterator<Item = (u32, TdfStruct)>,
    ) -> Self {
        self.with_i64_struct_map(tag, entries.into_iter().map(|(k, v)| (i64::from(k), v)))
    }
    pub fn with_var_tdf(self, tag: &str, tdf_id: u32, value: Option<TdfStruct>) -> Self {
        let present = value.is_some();
        self.with(
            tag,
            TdfValue::VariableTdf {
                present,
                tdf_id: if present { tdf_id } else { 0 },
                value,
            },
        )
    }
    pub fn with_object_type(self, tag: &str, component: u16, entity_type: u16) -> Self {
        self.with(
            tag,
            TdfValue::ObjectType {
                component,
                entity_type,
            },
        )
    }
    pub fn with_object_id(
        self,
        tag: &str,
        component: u16,
        entity_type: u16,
        entity_id: i64,
    ) -> Self {
        self.with(
            tag,
            TdfValue::ObjectId {
                component,
                entity_type,
                entity_id,
            },
        )
    }
    pub fn with_union(self, tag: &str, active: u8, value: Option<TdfValue>) -> Self {
        self.with(
            tag,
            TdfValue::Union {
                active,
                value: value.map(Box::new),
            },
        )
    }

    pub fn get(&self, tag: &str) -> Option<&TdfValue> {
        Tag::parse(tag).ok().and_then(|t| self.fields.get(&t))
    }
    pub fn get_tag(&self, tag: Tag) -> Option<&TdfValue> {
        self.fields.get(&tag)
    }
    pub fn contains(&self, tag: &str) -> bool {
        self.get(tag).is_some()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&Tag, &TdfValue)> {
        self.fields.iter()
    }
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
    pub fn len(&self) -> usize {
        self.fields.len()
    }
    pub fn get_int(&self, tag: &str) -> Option<i64> {
        self.get(tag)?.as_i64()
    }
    pub fn get_bool(&self, tag: &str) -> Option<bool> {
        self.get_int(tag).map(|v| v != 0)
    }
    pub fn get_str(&self, tag: &str) -> Option<&str> {
        self.get(tag)?.as_str()
    }
    pub fn get_blob(&self, tag: &str) -> Option<&[u8]> {
        self.get(tag)?.as_blob()
    }
    pub fn get_float(&self, tag: &str) -> Option<f32> {
        self.get(tag)?.as_float()
    }
    pub fn get_struct(&self, tag: &str) -> Option<&TdfStruct> {
        self.get(tag)?.as_struct()
    }
    pub fn get_list(&self, tag: &str) -> Option<&[TdfValue]> {
        self.get(tag)?.as_list()
    }
    pub fn get_map(&self, tag: &str) -> Option<&[(TdfValue, TdfValue)]> {
        self.get(tag)?.as_map()
    }
    pub fn get_union(&self, tag: &str) -> Option<(u8, Option<&TdfValue>)> {
        self.get(tag)?.as_union()
    }
    pub fn get_var_tdf(&self, tag: &str) -> Option<(u32, &TdfStruct)> {
        self.get(tag)?.as_var_tdf()
    }
    pub fn get_object_type(&self, tag: &str) -> Option<(u16, u16)> {
        self.get(tag)?.as_object_type()
    }
    pub fn get_object_id(&self, tag: &str) -> Option<(u16, u16, i64)> {
        self.get(tag)?.as_object_id()
    }
    pub fn get_str_map(&self, tag: &str) -> BTreeMap<String, String> {
        self.get(tag).map(TdfValue::as_str_map).unwrap_or_default()
    }
    pub fn get_i64_list(&self, tag: &str) -> Vec<i64> {
        self.get(tag).map(TdfValue::as_i64_list).unwrap_or_default()
    }
    pub fn get_str_list(&self, tag: &str) -> Vec<String> {
        self.get(tag).map(TdfValue::as_str_list).unwrap_or_default()
    }
}

/// Dynamic Heat2 TDF value covering all Blaze wire types.
#[derive(Debug, Clone, PartialEq)]
pub enum TdfValue {
    Int(i64),
    String(String),
    Blob(Vec<u8>),
    Struct(TdfStruct),
    List {
        elem_type: WireType,
        items: Vec<TdfValue>,
    },
    Map {
        key_type: WireType,
        val_type: WireType,
        entries: Vec<(TdfValue, TdfValue)>,
    },
    Union {
        active: u8,
        value: Option<Box<TdfValue>>,
    },
    VariableTdf {
        present: bool,
        tdf_id: u32,
        value: Option<TdfStruct>,
    },
    ObjectType {
        component: u16,
        entity_type: u16,
    },
    ObjectId {
        component: u16,
        entity_type: u16,
        entity_id: i64,
    },
    Float(f32),
    /// Microseconds since Unix epoch; encoded with `WireType::Integer (0)` on the wire.
    TimeValue(i64),
}

impl TdfValue {
    pub fn int(v: i64) -> Self {
        Self::Int(v)
    }
    pub fn uint(v: u64) -> Self {
        Self::Int(v as i64)
    }
    pub fn bool(v: bool) -> Self {
        Self::Int(i64::from(v))
    }
    pub fn string(s: impl Into<String>) -> Self {
        Self::String(s.into())
    }
    pub fn blob(b: impl Into<Vec<u8>>) -> Self {
        Self::Blob(b.into())
    }
    pub fn list(elem_type: WireType, items: Vec<TdfValue>) -> Self {
        Self::List { elem_type, items }
    }

    pub fn unset_union() -> Self {
        Self::Union {
            active: UNION_UNSET,
            value: None,
        }
    }

    pub fn union_struct(active: u8, s: TdfStruct) -> Self {
        Self::Union {
            active,
            value: Some(Box::new(Self::Struct(s))),
        }
    }

    pub fn map_str_str(entries: Vec<(String, String)>) -> Self {
        Self::Map {
            key_type: WireType::String,
            val_type: WireType::String,
            entries: entries
                .into_iter()
                .map(|(k, v)| (Self::String(k), Self::String(v)))
                .collect(),
        }
    }

    pub fn map_from_btree(map: &BTreeMap<String, String>) -> Self {
        Self::Map {
            key_type: WireType::String,
            val_type: WireType::String,
            entries: map
                .iter()
                .map(|(k, v)| (Self::String(k.clone()), Self::String(v.clone())))
                .collect(),
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(v) | Self::TimeValue(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.as_i64().map(|v| v as u64)
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_blob(&self) -> Option<&[u8]> {
        match self {
            Self::Blob(b) => Some(b),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self {
            Self::Float(f) => Some(*f),
            _ => None,
        }
    }
    pub fn as_struct(&self) -> Option<&TdfStruct> {
        match self {
            Self::Struct(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&[TdfValue]> {
        match self {
            Self::List { items, .. } => Some(items),
            _ => None,
        }
    }
    pub fn as_map(&self) -> Option<&[(TdfValue, TdfValue)]> {
        match self {
            Self::Map { entries, .. } => Some(entries),
            _ => None,
        }
    }
    pub fn as_union(&self) -> Option<(u8, Option<&TdfValue>)> {
        match self {
            Self::Union { active, value } => Some((*active, value.as_deref())),
            _ => None,
        }
    }
    pub fn as_var_tdf(&self) -> Option<(u32, &TdfStruct)> {
        match self {
            Self::VariableTdf {
                present: true,
                tdf_id,
                value: Some(s),
            } => Some((*tdf_id, s)),
            _ => None,
        }
    }
    pub fn as_object_type(&self) -> Option<(u16, u16)> {
        match self {
            Self::ObjectType {
                component,
                entity_type,
            } => Some((*component, *entity_type)),
            _ => None,
        }
    }
    pub fn as_object_id(&self) -> Option<(u16, u16, i64)> {
        match self {
            Self::ObjectId {
                component,
                entity_type,
                entity_id,
            } => Some((*component, *entity_type, *entity_id)),
            _ => None,
        }
    }

    pub fn as_str_map(&self) -> BTreeMap<String, String> {
        self.as_map()
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.as_str()?.to_owned(), v.as_str()?.to_owned())))
            .collect()
    }

    pub fn as_i64_list(&self) -> Vec<i64> {
        self.as_list()
            .into_iter()
            .flatten()
            .filter_map(Self::as_i64)
            .collect()
    }

    pub fn as_str_list(&self) -> Vec<String> {
        self.as_list()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    }

    /// Return the Heat2 wire type byte for this value (`TimeValue` maps to `WireType::Integer`).
    pub fn wire_type(&self) -> WireType {
        match self {
            Self::Int(_) | Self::TimeValue(_) => WireType::Integer,
            Self::String(_) => WireType::String,
            Self::Blob(_) => WireType::Blob,
            Self::Struct(_) => WireType::Struct,
            Self::List { .. } => WireType::List,
            Self::Map { .. } => WireType::Map,
            Self::Union { .. } => WireType::Union,
            Self::VariableTdf { .. } => WireType::VariableTdf,
            Self::ObjectType { .. } => WireType::ObjectType,
            Self::ObjectId { .. } => WireType::ObjectId,
            Self::Float(_) => WireType::Float,
        }
    }
}

macro_rules! impl_from_tdf_int {
    ($($ty:ty => $conv:expr;)*) => {
        $(impl From<$ty> for TdfValue {
            fn from(v: $ty) -> Self {
                Self::Int(($conv)(v))
            }
        })*
    };
}

impl_from_tdf_int! {
    i64 => |v| v;
    i32 => i64::from;
    i16 => i64::from;
    i8  => i64::from;
    u64 => |v| v as i64;
    u32 => i64::from;
    u16 => i64::from;
    u8  => i64::from;
    bool => i64::from;
}

impl From<f32> for TdfValue {
    fn from(v: f32) -> Self {
        Self::Float(v)
    }
}

impl From<String> for TdfValue {
    fn from(v: String) -> Self {
        Self::String(v)
    }
}

impl From<&str> for TdfValue {
    fn from(v: &str) -> Self {
        Self::String(v.to_owned())
    }
}

impl From<TdfStruct> for TdfValue {
    fn from(v: TdfStruct) -> Self {
        Self::Struct(v)
    }
}

/// Validate a Heat2 string against a per-field byte maximum (excluding the trailing NUL).
///
/// Rejects strings containing an interior NUL byte (`\0`) or exceeding `max_bytes`.
pub fn validate_heat2_string(s: &str, max_bytes: usize) -> Result<(), WireError> {
    if s.as_bytes().contains(&0) {
        return Err(WireError::InvalidString(s.len()));
    }
    if s.len() > max_bytes {
        return Err(WireError::StringTooLong {
            len: s.len(),
            max: max_bytes,
        });
    }
    Ok(())
}

/// Truncate `s` before any interior NUL byte and at the largest UTF-8 character boundary
/// `<= max_bytes` (excluding the trailing wire NUL).
pub fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
    let s = s.split('\0').next().unwrap_or("");
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Case-insensitive `TdfMap<TdfString, _>` comparator matching EA's `eastl::vector_map`
/// (`blaze_tdf_helper_00b487d0`): folds ASCII `'A'..='Z'` to `'a'..='z'` and compares
/// NUL-terminated strings byte-by-byte as signed `i8` (so the terminating `0i8` compares
/// greater than negative non-ASCII bytes `>= 0x80`).
pub fn cmp_tdf_string_ci(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let len = ab.len().max(bb.len());
    for i in 0..len {
        let ca = ab.get(i).copied().unwrap_or(0).to_ascii_lowercase() as i8;
        let cb = bb.get(i).copied().unwrap_or(0).to_ascii_lowercase() as i8;
        match ca.cmp(&cb) {
            Ordering::Equal => {
                if ca == 0 {
                    return Ordering::Equal;
                }
            }
            ord => return ord,
        }
    }
    Ordering::Equal
}

fn cmp_tdf_map_key(a: &TdfValue, b: &TdfValue) -> Ordering {
    match (a, b) {
        (TdfValue::String(sa), TdfValue::String(sb)) => cmp_tdf_string_ci(sa, sb),
        (TdfValue::Int(ia), TdfValue::Int(ib)) => ia.cmp(ib),
        _ => Ordering::Equal,
    }
}

fn write_varint_tail(dst: &mut impl BufMut, mut rem: u64) {
    while rem != 0 {
        let mut byte = rem as u8 & 0x7f;
        rem >>= 7;
        if rem != 0 {
            byte |= 0x80;
        }
        dst.put_u8(byte);
    }
}

/// Encode a signed 64-bit integer using Blaze Heat2 signed-magnitude varint.
///
/// Matches EA Blaze `Heat2Encoder`: `0` encodes as `[0x00]` and `i64::MIN`
/// encodes as the 1-byte negative-zero sentinel `[0x40]`.
pub fn write_varint(dst: &mut impl BufMut, value: i64) {
    if value == 0 {
        dst.put_u8(0);
        return;
    }
    if value == i64::MIN {
        dst.put_u8(0x40);
        return;
    }
    let mag = value.unsigned_abs();
    let rem = mag >> 6;
    let first =
        (mag as u8 & 0x3f) | if value < 0 { 0x40 } else { 0 } | if rem != 0 { 0x80 } else { 0 };
    dst.put_u8(first);
    write_varint_tail(dst, rem);
}

/// Encode an unsigned 64-bit integer using Blaze Heat2 unsigned (positive) varint (no sign bit).
pub fn write_varint_u64(dst: &mut impl BufMut, value: u64) {
    if value == 0 {
        dst.put_u8(0);
        return;
    }
    let rem = value >> 6;
    let first = (value as u8 & 0x3f) | if rem != 0 { 0x80 } else { 0 };
    dst.put_u8(first);
    write_varint_tail(dst, rem);
}

/// Encode a signed 64-bit integer into a `Vec<u8>`.
pub fn encode_varint(out: &mut Vec<u8>, value: i64) {
    write_varint(out, value);
}

/// Encode an unsigned 64-bit integer into a `Vec<u8>` without setting the sign bit.
pub fn encode_varint_u64(out: &mut Vec<u8>, value: u64) {
    write_varint_u64(out, value);
}

/// Decode a Heat2 signed-magnitude varint from `buf` starting at `*pos`.
pub fn decode_varint(buf: &[u8], pos: &mut usize) -> Result<i64, WireError> {
    let mut cur = Cursor {
        buf,
        pos: *pos,
        backtracks: 0,
    };
    let val = cur.read_varint()?;
    *pos = cur.pos;
    Ok(val)
}

/// Encode a top-level Heat2 TDF struct using default (Blaze 14.2) options.
pub fn encode_tdf_root(root: &TdfStruct) -> Result<Bytes, WireError> {
    encode_tdf_root_with_options(root, Heat2EncodeOptions::default())
}

/// Encode a top-level Heat2 TDF struct using explicit dialect options.
pub fn encode_tdf_root_with_options(
    root: &TdfStruct,
    opts: Heat2EncodeOptions,
) -> Result<Bytes, WireError> {
    let mut buf = BytesMut::with_capacity(128);
    encode_struct_body(&mut buf, root, 0, opts)?;
    Ok(buf.freeze())
}

/// Decode a top-level Heat2 TDF payload into a [`TdfStruct`].
pub fn decode_tdf_root(bytes: &[u8]) -> Result<TdfStruct, WireError> {
    decode_tdf_root_with_limits(bytes, MAX_HEAT2_DEPTH, MAX_HEAT2_COLLECTION)
}

/// Decode a top-level Heat2 TDF payload with custom depth and collection limits.
pub fn decode_tdf_root_with_limits(
    bytes: &[u8],
    max_depth: usize,
    max_collection: usize,
) -> Result<TdfStruct, WireError> {
    let mut cur = Cursor::new(bytes);
    let limits = DecodeLimits {
        max_depth,
        max_collection,
    };
    decode_struct_body(&mut cur, false, 0, limits, &mut NoTrace, &mut OwnedSink)
}

/// Zero-allocation scanner iterating top-level fields in a Heat2 TDF root buffer, invoking
/// `on_field(tag, Some(s))` for string fields and `on_field(tag, None)` for other wire types.
pub(crate) fn scan_tdf_root_strings<'a>(
    bytes: &'a [u8],
    on_field: impl FnMut(Tag, Option<&'a str>),
) -> Result<(), WireError> {
    let mut cur = Cursor::new(bytes);
    let limits = DecodeLimits {
        max_depth: MAX_HEAT2_DEPTH,
        max_collection: MAX_HEAT2_COLLECTION,
    };
    let mut sink = RootStringScanSink { on_field };
    decode_struct_body(&mut cur, false, 0, limits, &mut NoTrace, &mut sink)
}

/// Format a concise human-readable summary of a [`TdfStruct`], truncating deep nesting and large
/// collections.
pub fn format_tdf_summary(root: &TdfStruct) -> String {
    fn write_fields(out: &mut String, s: &TdfStruct, depth: usize) {
        for (i, (tag, val)) in s.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "{tag}=");
            write_val(out, val, depth);
        }
    }

    fn write_val(out: &mut String, val: &TdfValue, depth: usize) {
        if depth > 4 {
            out.push_str("...");
            return;
        }
        match val {
            TdfValue::Int(v) | TdfValue::TimeValue(v) => {
                let _ = write!(out, "{v}");
            }
            TdfValue::String(s) => {
                let _ = write!(out, "{s:?}");
            }
            TdfValue::Blob(b) => {
                let _ = write!(out, "Blob({}B)", b.len());
            }
            TdfValue::Struct(sub) => {
                out.push('{');
                write_fields(out, sub, depth + 1);
                out.push('}');
            }
            TdfValue::List { elem_type, items } => {
                let _ = write!(out, "List(t={elem_type:?})[");
                for (i, v) in items.iter().take(16).enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_val(out, v, depth + 1);
                }
                if items.len() > 16 {
                    let _ = write!(out, ", ...(+{})", items.len() - 16);
                }
                out.push(']');
            }
            TdfValue::Map {
                key_type,
                val_type,
                entries,
            } => {
                let _ = write!(out, "Map({key_type:?}=>{val_type:?}){{");
                for (i, (k, v)) in entries.iter().take(24).enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_val(out, k, depth + 1);
                    out.push_str("=>");
                    write_val(out, v, depth + 1);
                }
                if entries.len() > 24 {
                    let _ = write!(out, ", ...(+{})", entries.len() - 24);
                }
                out.push('}');
            }
            TdfValue::Union { active, value } => {
                let _ = write!(out, "Union(m={active}");
                if let Some(v) = value {
                    out.push_str(", ");
                    write_val(out, v, depth + 1);
                }
                out.push(')');
            }
            TdfValue::VariableTdf { present: false, .. } => out.push_str("VarTdf(None)"),
            TdfValue::VariableTdf {
                present: true,
                tdf_id,
                value,
            } => {
                let _ = write!(out, "VarTdf(0x{tdf_id:08x}){{");
                if let Some(s) = value {
                    write_fields(out, s, depth + 1);
                }
                out.push('}');
            }
            TdfValue::ObjectType {
                component,
                entity_type,
            } => {
                let _ = write!(out, "ObjType({component}:{entity_type})");
            }
            TdfValue::ObjectId {
                component,
                entity_type,
                entity_id,
            } => {
                let _ = write!(out, "ObjId({component}:{entity_type}:{entity_id})");
            }
            TdfValue::Float(f) => {
                let _ = write!(out, "{f}");
            }
        }
    }

    let mut out = String::new();
    write_fields(&mut out, root, 0);
    out
}

/// Re-run decoding with tag-path tracking so wire errors report the failing byte offset,
/// enclosing tag path, recent fields, and surrounding bytes.
pub fn diagnose_decode_error(bytes: &[u8]) -> String {
    let mut cur = Cursor::new(bytes);
    let mut trace = TraceBuf::default();
    let limits = DecodeLimits {
        max_depth: MAX_HEAT2_DEPTH,
        max_collection: MAX_HEAT2_COLLECTION,
    };
    match decode_struct_body(&mut cur, false, 0, limits, &mut trace, &mut OwnedSink) {
        Ok(_) => "ok".to_owned(),
        Err(err) => {
            let start = cur.pos.saturating_sub(16);
            let end = (cur.pos + 32).min(bytes.len());
            let around = bytes[start..end]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<Vec<_>>()
                .join(" ");
            let recent_start = trace.recent.len().saturating_sub(12);
            format!(
                "err={err} pos={}/{} path=[{}] recent=[{}] bytes[{}..{}]={around}",
                cur.pos,
                bytes.len(),
                trace.path.join("."),
                trace.recent[recent_start..].join(", "),
                start,
                end
            )
        }
    }
}

#[derive(Clone, Copy)]
struct DecodeLimits {
    max_depth: usize,
    max_collection: usize,
}

trait DecodeTrace {
    type Mark: Copy;
    fn mark(&self) -> Self::Mark;
    fn restore(&mut self, mark: Self::Mark);
    fn push_path(&mut self, segment: impl FnOnce() -> String);
    fn pop_path(&mut self);
    fn record(&mut self, event: impl FnOnce() -> String);
}

struct NoTrace;

impl DecodeTrace for NoTrace {
    type Mark = ();
    #[inline]
    fn mark(&self) {}
    #[inline]
    fn restore(&mut self, (): ()) {}
    #[inline]
    fn push_path(&mut self, _: impl FnOnce() -> String) {}
    #[inline]
    fn pop_path(&mut self) {}
    #[inline]
    fn record(&mut self, _: impl FnOnce() -> String) {}
}

#[derive(Default)]
struct TraceBuf {
    path: Vec<String>,
    recent: Vec<String>,
}

impl DecodeTrace for TraceBuf {
    type Mark = (usize, usize);
    fn mark(&self) -> Self::Mark {
        (self.path.len(), self.recent.len())
    }
    fn restore(&mut self, (p, r): Self::Mark) {
        self.path.truncate(p);
        self.recent.truncate(r);
    }
    fn push_path(&mut self, segment: impl FnOnce() -> String) {
        self.path.push(segment());
    }
    fn pop_path(&mut self) {
        self.path.pop();
    }
    fn record(&mut self, event: impl FnOnce() -> String) {
        self.recent.push(event());
    }
}

fn write_header(dst: &mut BytesMut, tag: Tag, wire_type: WireType) {
    dst.put_slice(&tag.to_bytes_be());
    dst.put_u8(wire_type as u8);
}

fn encode_struct_body(
    dst: &mut BytesMut,
    s: &TdfStruct,
    depth: usize,
    opts: Heat2EncodeOptions,
) -> Result<(), WireError> {
    if depth > MAX_HEAT2_DEPTH {
        return Err(WireError::NestingTooDeep(depth));
    }
    for (&tag, val) in s.iter() {
        let is_empty_collection = match val {
            TdfValue::List { items, .. } => items.is_empty(),
            TdfValue::Map { entries, .. } => entries.is_empty(),
            _ => false,
        };
        if opts.omit_empty_collections && is_empty_collection {
            continue;
        }
        write_header(dst, tag, val.wire_type());
        encode_value_body(dst, val, depth + 1, true, Some(tag), opts)?;
    }
    Ok(())
}

fn encode_value_body(
    dst: &mut BytesMut,
    val: &TdfValue,
    depth: usize,
    has_tag: bool,
    parent_tag: Option<Tag>,
    opts: Heat2EncodeOptions,
) -> Result<(), WireError> {
    if depth > MAX_HEAT2_DEPTH {
        return Err(WireError::NestingTooDeep(depth));
    }
    match val {
        TdfValue::Int(v) | TdfValue::TimeValue(v) => write_varint(dst, *v),
        TdfValue::String(s) => {
            let b = s.as_bytes();
            write_varint(dst, (b.len() + 1) as i64);
            dst.put_slice(b);
            dst.put_u8(0);
        }
        TdfValue::Blob(b) => {
            write_varint(dst, b.len() as i64);
            dst.put_slice(b);
        }
        TdfValue::Struct(s) => {
            encode_struct_body(dst, s, depth + 1, opts)?;
            dst.put_u8(0);
        }
        TdfValue::List { elem_type, items } => {
            if items.len() > MAX_HEAT2_COLLECTION {
                return Err(WireError::CollectionTooLarge {
                    len: items.len(),
                    max: MAX_HEAT2_COLLECTION,
                });
            }
            dst.put_u8(elem_type.wire_encode_byte());
            write_varint(dst, items.len() as i64);
            for item in items {
                encode_value_body(dst, item, depth + 1, false, None, opts)?;
            }
        }
        TdfValue::Map {
            key_type,
            val_type,
            entries,
        } => {
            if entries.len() > MAX_HEAT2_COLLECTION {
                return Err(WireError::CollectionTooLarge {
                    len: entries.len(),
                    max: MAX_HEAT2_COLLECTION,
                });
            }
            dst.put_u8(key_type.wire_encode_byte());
            dst.put_u8(val_type.wire_encode_byte());
            write_varint(dst, entries.len() as i64);
            if opts.sort_map_keys {
                let mut order: Vec<usize> = (0..entries.len()).collect();
                order.sort_by(|&a, &b| cmp_tdf_map_key(&entries[a].0, &entries[b].0));
                for idx in order {
                    let (k, v) = &entries[idx];
                    encode_value_body(dst, k, depth + 1, false, None, opts)?;
                    encode_value_body(dst, v, depth + 1, false, None, opts)?;
                }
            } else {
                for (k, v) in entries {
                    encode_value_body(dst, k, depth + 1, false, None, opts)?;
                    encode_value_body(dst, v, depth + 1, false, None, opts)?;
                }
            }
        }
        TdfValue::Union { active, value } => {
            dst.put_u8(*active);
            if *active != UNION_UNSET
                && let Some(inner) = value
            {
                if has_tag {
                    write_header(dst, TAG_VALU, inner.wire_type());
                }
                encode_value_body(dst, inner, depth + 1, has_tag, Some(TAG_VALU), opts)?;
            }
        }
        TdfValue::VariableTdf {
            present,
            tdf_id,
            value,
        } => {
            if *present {
                dst.put_u8(1);
                write_varint(dst, i64::from(*tdf_id));
                if has_tag {
                    write_header(dst, parent_tag.unwrap_or(TAG_VALU), WireType::Struct);
                }
                if let Some(s) = value {
                    encode_struct_body(dst, s, depth + 1, opts)?;
                }
                dst.put_u8(0); // inner struct terminator
                dst.put_u8(0); // outer VariableTdf terminator
            } else {
                dst.put_u8(0);
            }
        }
        TdfValue::ObjectType {
            component,
            entity_type,
        } => {
            write_varint(dst, i64::from(*component));
            write_varint(dst, i64::from(*entity_type));
        }
        TdfValue::ObjectId {
            component,
            entity_type,
            entity_id,
        } => {
            write_varint(dst, i64::from(*component));
            write_varint(dst, i64::from(*entity_type));
            write_varint(dst, *entity_id);
        }
        TdfValue::Float(v) => dst.put_f32(*v),
    }
    Ok(())
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
    backtracks: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self {
            buf,
            pos: 0,
            backtracks: 0,
        }
    }

    fn consume_backtrack(&mut self) -> bool {
        if self.backtracks < MAX_HEAT2_BACKTRACKS {
            self.backtracks += 1;
            true
        } else {
            false
        }
    }

    fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    fn peek_u8(&self) -> Option<u8> {
        self.buf.get(self.pos).copied()
    }

    fn read_u8(&mut self, what: &'static str) -> Result<u8, WireError> {
        let b = *self
            .buf
            .get(self.pos)
            .ok_or(WireError::UnexpectedEof(what))?;
        self.pos += 1;
        Ok(b)
    }

    fn read_exact(&mut self, len: usize, what: &'static str) -> Result<&'a [u8], WireError> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or(WireError::UnexpectedEof(what))?;
        let slice = self
            .buf
            .get(self.pos..end)
            .ok_or(WireError::UnexpectedEof(what))?;
        self.pos = end;
        Ok(slice)
    }

    fn read_wire_type(&mut self, what: &'static str) -> Result<WireType, WireError> {
        WireType::try_from(self.read_u8(what)? & 0x1f)
    }

    fn read_len(&mut self, max: usize) -> Result<usize, WireError> {
        let len = self.read_varint()?;
        let Ok(len_usize) = usize::try_from(len) else {
            return Err(WireError::CollectionTooLarge { len: 0, max });
        };
        if len_usize > max {
            return Err(WireError::CollectionTooLarge {
                len: len_usize,
                max,
            });
        }
        Ok(len_usize)
    }

    fn read_u16_varint(&mut self) -> Result<u16, WireError> {
        u16::try_from(self.read_varint()?).map_err(|_| WireError::VarintOverflow)
    }

    fn read_varint(&mut self) -> Result<i64, WireError> {
        let first = self.read_u8("varint first byte")?;
        let negative = (first & 0x40) != 0;
        let mut mag = u64::from(first & 0x3f);
        let mut shift = 6u32;
        let mut cont = (first & 0x80) != 0;
        while cont {
            if shift > 62 {
                return Err(WireError::VarintOverflow);
            }
            let b = self.read_u8("varint continuation byte")?;
            let bits = u64::from(b & 0x7f);
            if shift == 62 && bits > 3 {
                return Err(WireError::VarintOverflow);
            }
            mag |= bits << shift;
            shift += 7;
            cont = (b & 0x80) != 0;
        }
        if negative {
            if mag == (i64::MIN as u64) || mag == 0 {
                Ok(i64::MIN)
            } else {
                Ok(-i64::try_from(mag).map_err(|_| WireError::VarintOverflow)?)
            }
        } else {
            // Blaze C++ encodes uint64_t values >= 2^63 as positive varints without sign bit.
            Ok(mag as i64)
        }
    }
}

fn is_valid_heat2_header(hdr: &[u8]) -> bool {
    if hdr.len() < 4 || WireType::try_from(hdr[3] & 0x1f).is_err() {
        return false;
    }
    let packed = Tag::from_bytes_be(hdr[0], hdr[1], hdr[2]).packed_u32();
    let chars = [26u32, 20, 14, 8].map(|sh| ((packed >> sh) & 0x3f) as u8);
    if chars[0] == 0 {
        return false;
    }
    let mut saw_pad = false;
    for c in chars {
        if c == 0 {
            saw_pad = true;
        } else {
            let ch = c + 0x20;
            if saw_pad || !(ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == b'_') {
                return false;
            }
        }
    }
    true
}

fn is_valid_struct_continuation(cur: &Cursor<'_>) -> bool {
    match cur.remaining() {
        0 => true,
        _ if matches!(cur.peek_u8(), Some(0x00 | 0x02)) => true,
        rem if rem >= 4 => is_valid_heat2_header(&cur.buf[cur.pos..cur.pos + 4]),
        _ => false,
    }
}

trait Heat2Sink<'a> {
    type Value: Clone;
    type Struct;
    type List: Clone;
    type Map;

    fn new_struct(&mut self) -> Self::Struct;
    fn insert_struct_field(
        &mut self,
        s: &mut Self::Struct,
        tag: Tag,
        val: Self::Value,
        depth: usize,
    );
    fn new_list(&mut self, cap: usize) -> Self::List;
    fn push_list(&mut self, list: &mut Self::List, item: Self::Value);
    fn new_map(&mut self, cap: usize) -> Self::Map;
    fn push_map(&mut self, map: &mut Self::Map, k: Self::Value, v: Self::Value);

    fn int_val(&mut self, v: i64) -> Self::Value;
    fn time_val(&mut self, v: i64) -> Self::Value;
    fn str_val(&mut self, s: &'a str) -> Self::Value;
    fn blob_val(&mut self, b: &'a [u8]) -> Self::Value;
    fn struct_val(&mut self, s: Self::Struct) -> Self::Value;
    fn list_val(&mut self, elem_type: WireType, items: Self::List) -> Self::Value;
    fn map_val(
        &mut self,
        key_type: WireType,
        val_type: WireType,
        entries: Self::Map,
    ) -> Self::Value;
    fn union_val(&mut self, active: u8, value: Option<Self::Value>) -> Self::Value;
    fn variable_tdf_val(
        &mut self,
        present: bool,
        tdf_id: u32,
        value: Option<Self::Struct>,
    ) -> Self::Value;
    fn object_type_val(&mut self, component: u16, entity_type: u16) -> Self::Value;
    fn object_id_val(&mut self, component: u16, entity_type: u16, entity_id: i64) -> Self::Value;
    fn float_val(&mut self, v: f32) -> Self::Value;
}

struct OwnedSink;

impl<'a> Heat2Sink<'a> for OwnedSink {
    type Value = TdfValue;
    type Struct = TdfStruct;
    type List = Vec<TdfValue>;
    type Map = Vec<(TdfValue, TdfValue)>;

    #[inline]
    fn new_struct(&mut self) -> Self::Struct {
        TdfStruct::new()
    }

    #[inline]
    fn insert_struct_field(
        &mut self,
        s: &mut Self::Struct,
        tag: Tag,
        val: Self::Value,
        _depth: usize,
    ) {
        s.insert(tag, val);
    }

    #[inline]
    fn new_list(&mut self, cap: usize) -> Self::List {
        Vec::with_capacity(cap)
    }

    #[inline]
    fn push_list(&mut self, list: &mut Self::List, item: Self::Value) {
        list.push(item);
    }

    #[inline]
    fn new_map(&mut self, cap: usize) -> Self::Map {
        Vec::with_capacity(cap)
    }

    #[inline]
    fn push_map(&mut self, map: &mut Self::Map, k: Self::Value, v: Self::Value) {
        map.push((k, v));
    }

    #[inline]
    fn int_val(&mut self, v: i64) -> Self::Value {
        TdfValue::Int(v)
    }

    #[inline]
    fn time_val(&mut self, v: i64) -> Self::Value {
        TdfValue::TimeValue(v)
    }

    #[inline]
    fn str_val(&mut self, s: &'a str) -> Self::Value {
        TdfValue::String(s.to_owned())
    }

    #[inline]
    fn blob_val(&mut self, b: &'a [u8]) -> Self::Value {
        TdfValue::Blob(b.to_vec())
    }

    #[inline]
    fn struct_val(&mut self, s: Self::Struct) -> Self::Value {
        TdfValue::Struct(s)
    }

    #[inline]
    fn list_val(&mut self, elem_type: WireType, items: Self::List) -> Self::Value {
        TdfValue::List { elem_type, items }
    }

    #[inline]
    fn map_val(
        &mut self,
        key_type: WireType,
        val_type: WireType,
        entries: Self::Map,
    ) -> Self::Value {
        TdfValue::Map {
            key_type,
            val_type,
            entries,
        }
    }

    #[inline]
    fn union_val(&mut self, active: u8, value: Option<Self::Value>) -> Self::Value {
        TdfValue::Union {
            active,
            value: value.map(Box::new),
        }
    }

    #[inline]
    fn variable_tdf_val(
        &mut self,
        present: bool,
        tdf_id: u32,
        value: Option<Self::Struct>,
    ) -> Self::Value {
        TdfValue::VariableTdf {
            present,
            tdf_id,
            value,
        }
    }

    #[inline]
    fn object_type_val(&mut self, component: u16, entity_type: u16) -> Self::Value {
        TdfValue::ObjectType {
            component,
            entity_type,
        }
    }

    #[inline]
    fn object_id_val(&mut self, component: u16, entity_type: u16, entity_id: i64) -> Self::Value {
        TdfValue::ObjectId {
            component,
            entity_type,
            entity_id,
        }
    }

    #[inline]
    fn float_val(&mut self, v: f32) -> Self::Value {
        TdfValue::Float(v)
    }
}

struct RootStringScanSink<F> {
    on_field: F,
}

impl<'a, F: FnMut(Tag, Option<&'a str>)> Heat2Sink<'a> for RootStringScanSink<F> {
    type Value = Option<&'a str>;
    type Struct = ();
    type List = ();
    type Map = ();

    #[inline]
    fn new_struct(&mut self) -> Self::Struct {}

    #[inline]
    fn insert_struct_field(
        &mut self,
        _s: &mut Self::Struct,
        tag: Tag,
        val: Self::Value,
        depth: usize,
    ) {
        if depth == 0 {
            (self.on_field)(tag, val);
        }
    }

    #[inline]
    fn new_list(&mut self, _cap: usize) -> Self::List {}

    #[inline]
    fn push_list(&mut self, _list: &mut Self::List, _item: Self::Value) {}

    #[inline]
    fn new_map(&mut self, _cap: usize) -> Self::Map {}

    #[inline]
    fn push_map(&mut self, _map: &mut Self::Map, _k: Self::Value, _v: Self::Value) {}

    #[inline]
    fn int_val(&mut self, _v: i64) -> Self::Value {
        None
    }

    #[inline]
    fn time_val(&mut self, _v: i64) -> Self::Value {
        None
    }

    #[inline]
    fn str_val(&mut self, s: &'a str) -> Self::Value {
        Some(s)
    }

    #[inline]
    fn blob_val(&mut self, _b: &'a [u8]) -> Self::Value {
        None
    }

    #[inline]
    fn struct_val(&mut self, _s: Self::Struct) -> Self::Value {
        None
    }

    #[inline]
    fn list_val(&mut self, _elem_type: WireType, _items: Self::List) -> Self::Value {
        None
    }

    #[inline]
    fn map_val(
        &mut self,
        _key_type: WireType,
        _val_type: WireType,
        _entries: Self::Map,
    ) -> Self::Value {
        None
    }

    #[inline]
    fn union_val(&mut self, _active: u8, _value: Option<Self::Value>) -> Self::Value {
        None
    }

    #[inline]
    fn variable_tdf_val(
        &mut self,
        _present: bool,
        _tdf_id: u32,
        _value: Option<Self::Struct>,
    ) -> Self::Value {
        None
    }

    #[inline]
    fn object_type_val(&mut self, _component: u16, _entity_type: u16) -> Self::Value {
        None
    }

    #[inline]
    fn object_id_val(
        &mut self,
        _component: u16,
        _entity_type: u16,
        _entity_id: i64,
    ) -> Self::Value {
        None
    }

    #[inline]
    fn float_val(&mut self, _v: f32) -> Self::Value {
        None
    }
}

fn decode_list_items<'a, T: DecodeTrace, K: Heat2Sink<'a>>(
    cur: &mut Cursor<'a>,
    et: WireType,
    count: usize,
    depth: usize,
    limits: DecodeLimits,
    trace: &mut T,
    sink: &mut K,
) -> Result<K::List, WireError> {
    if count > cur.remaining() {
        return Err(WireError::UnexpectedEof("list items"));
    }
    let mut items = sink.new_list(count.min(256));
    for i in 0..count {
        trace.push_path(|| format!("[{i}]"));
        let item = decode_value_body(cur, et, depth + 1, false, limits, trace, sink)?;
        sink.push_list(&mut items, item);
        trace.pop_path();
    }
    Ok(items)
}

fn decode_map_entries<'a, T: DecodeTrace, K: Heat2Sink<'a>>(
    cur: &mut Cursor<'a>,
    (kt, vt): (WireType, WireType),
    count: usize,
    depth: usize,
    limits: DecodeLimits,
    trace: &mut T,
    sink: &mut K,
) -> Result<K::Map, WireError> {
    if count.saturating_mul(2) > cur.remaining() {
        return Err(WireError::UnexpectedEof("map entries"));
    }
    let mut entries = sink.new_map(count.min(256));
    for i in 0..count {
        trace.push_path(|| format!("k{i}"));
        let k = decode_value_body(cur, kt, depth + 1, false, limits, trace, sink)?;
        trace.pop_path();
        trace.push_path(|| format!("v{i}"));
        let v = decode_value_body(cur, vt, depth + 1, false, limits, trace, sink)?;
        trace.pop_path();
        sink.push_map(&mut entries, k, v);
    }
    Ok(entries)
}

fn decode_hnet_union_list<'a, T: DecodeTrace, K: Heat2Sink<'a>>(
    cur: &mut Cursor<'a>,
    depth: usize,
    limits: DecodeLimits,
    trace: &mut T,
    sink: &mut K,
) -> Result<K::Value, WireError> {
    if depth > limits.max_depth {
        return Err(WireError::NestingTooDeep(depth));
    }
    let et = cur.read_wire_type("HNET list elem type")?;
    let count = cur.read_len(limits.max_collection)?;
    let decode_as = match et {
        WireType::Struct | WireType::Union => WireType::Union,
        other => other,
    };
    let items = decode_list_items(cur, decode_as, count, depth, limits, trace, sink)?;
    Ok(sink.list_val(et, items))
}

fn decode_struct_body<'a, T: DecodeTrace, K: Heat2Sink<'a>>(
    cur: &mut Cursor<'a>,
    terminated: bool,
    depth: usize,
    limits: DecodeLimits,
    trace: &mut T,
    sink: &mut K,
) -> Result<K::Struct, WireError> {
    if depth > limits.max_depth {
        return Err(WireError::NestingTooDeep(depth));
    }
    let mut out = sink.new_struct();
    while cur.remaining() > 0 {
        match cur.peek_u8() {
            Some(0x00) => {
                cur.read_u8("struct terminator")?;
                if terminated {
                    return Ok(out);
                }
                continue;
            }
            // Optional Heat2 default-extension marker 0x02 inside struct
            Some(0x02) => {
                cur.read_u8("struct default-extension marker")?;
                continue;
            }
            _ => {}
        }
        let field_pos = cur.pos;
        let hdr = cur.read_exact(4, "field header")?;
        if (hdr[0] >> 2) == 0 {
            return Err(WireError::InvalidTag(format!(
                "0x{:02x}{:02x}{:02x}",
                hdr[0], hdr[1], hdr[2]
            )));
        }
        let tag = Tag::from_bytes_be(hdr[0], hdr[1], hdr[2]);
        let wt = WireType::try_from(hdr[3] & 0x1f)?;
        trace.record(|| format!("{tag}({wt:?})@{field_pos}"));
        trace.push_path(|| tag.to_ascii_string());
        let val = if tag == TAG_HNET && wt == WireType::List {
            // HNET (`TdfPtrVector<NetworkAddress>`) carries elem_type = Struct (3) on the wire
            // while encoding each element as an untagged NetworkAddress TdfUnion.
            decode_hnet_union_list(cur, depth + 1, limits, trace, sink)?
        } else {
            decode_value_body(cur, wt, depth + 1, true, limits, trace, sink)?
        };
        trace.pop_path();
        sink.insert_struct_field(&mut out, tag, val, depth);
    }
    if terminated {
        return Err(WireError::UnexpectedEof("missing struct terminator 0x00"));
    }
    Ok(out)
}

fn decode_value_body<'a, T: DecodeTrace, K: Heat2Sink<'a>>(
    cur: &mut Cursor<'a>,
    wt: WireType,
    depth: usize,
    has_tag: bool,
    limits: DecodeLimits,
    trace: &mut T,
    sink: &mut K,
) -> Result<K::Value, WireError> {
    if depth > limits.max_depth {
        return Err(WireError::NestingTooDeep(depth));
    }
    match wt {
        WireType::Integer => Ok(sink.int_val(cur.read_varint()?)),
        WireType::TimeValue => Ok(sink.time_val(cur.read_varint()?)),
        WireType::String => {
            let len = cur.read_len(limits.max_collection)?;
            let raw = cur.read_exact(len, "string bytes")?;
            let trimmed = raw.strip_suffix(&[0]).unwrap_or(raw);
            let s = std::str::from_utf8(trimmed).map_err(|_| WireError::InvalidUtf8)?;
            Ok(sink.str_val(s))
        }
        WireType::Blob => {
            let len = cur.read_len(MAX_HEAT2_BLOB)?;
            Ok(sink.blob_val(cur.read_exact(len, "blob bytes")?))
        }
        WireType::Struct => {
            let s = decode_struct_body(cur, true, depth + 1, limits, trace, sink)?;
            Ok(sink.struct_val(s))
        }
        WireType::List => {
            let et = cur.read_wire_type("list elem type")?;
            let count = cur.read_len(limits.max_collection)?;
            trace.record(|| format!("List<{et:?}>[{count}]"));

            // Optional 0x01 stub flag on empty struct lists (0x01 can never start a valid Heat2 header).
            if et == WireType::Struct && count == 0 && cur.peek_u8() == Some(0x01) {
                cur.read_u8("empty struct list stub flag")?;
                let empty = sink.new_list(0);
                return Ok(sink.list_val(et, empty));
            }

            let items_pos = cur.pos;
            let mark = trace.mark();

            if et == WireType::Struct && count > 0 {
                let first_res = decode_list_items(cur, et, count, depth, limits, trace, sink);
                let first_end_pos = cur.pos;
                let first_valid_cont = !has_tag || is_valid_struct_continuation(cur);
                let first_res = match first_res {
                    Ok(items) if first_valid_cont => return Ok(sink.list_val(et, items)),
                    other => other,
                };

                // Fallback for non-HNET TdfPtrVector<TdfUnion> writing elem_type = Struct (3).
                let mut union_fallback: Option<(K::List, usize)> = None;
                if cur.consume_backtrack() {
                    cur.pos = items_pos;
                    trace.restore(mark);
                    if let Ok(items) =
                        decode_list_items(cur, WireType::Union, count, depth, limits, trace, sink)
                    {
                        if !has_tag || is_valid_struct_continuation(cur) {
                            return Ok(sink.list_val(WireType::Union, items));
                        }
                        union_fallback = Some((items, cur.pos));
                    }
                }

                // Fallback for struct lists prefixed by an optional 0x01 stub byte.
                if cur.buf.get(items_pos) == Some(&0x01) && cur.consume_backtrack() {
                    cur.pos = items_pos + 1;
                    trace.restore(mark);
                    if let Ok(items) = decode_list_items(cur, et, count, depth, limits, trace, sink)
                        && (!has_tag || is_valid_struct_continuation(cur))
                    {
                        return Ok(sink.list_val(et, items));
                    }
                }

                if let Some((items, end_pos)) = union_fallback {
                    cur.pos = end_pos;
                    return Ok(sink.list_val(WireType::Union, items));
                }

                cur.pos = first_end_pos;
                return Ok(sink.list_val(et, first_res?));
            }

            let items = decode_list_items(cur, et, count, depth, limits, trace, sink)?;
            Ok(sink.list_val(et, items))
        }
        WireType::Map => {
            let kt = cur.read_wire_type("map key type")?;
            let vt = cur.read_wire_type("map val type")?;
            let count = cur.read_len(limits.max_collection)?;
            trace.record(|| format!("Map<{kt:?},{vt:?}>[{count}]"));
            let entries_pos = cur.pos;
            let mark = trace.mark();

            if vt == WireType::Struct && count > 0 {
                let first_res =
                    decode_map_entries(cur, (kt, vt), count, depth, limits, trace, sink);
                let first_end_pos = cur.pos;
                let first_valid_cont = !has_tag || is_valid_struct_continuation(cur);
                let first_res = match first_res {
                    Ok(entries) if first_valid_cont => return Ok(sink.map_val(kt, vt, entries)),
                    other => other,
                };

                // Blaze 14 TdfMap<K, TdfVector<V>> quirk: val_type = 3 (Struct) while values are Lists.
                if cur.consume_backtrack() {
                    cur.pos = entries_pos;
                    trace.restore(mark);
                    if let Ok(entries) = decode_map_entries(
                        cur,
                        (kt, WireType::List),
                        count,
                        depth,
                        limits,
                        trace,
                        sink,
                    ) {
                        return Ok(sink.map_val(kt, WireType::List, entries));
                    }
                }

                cur.pos = first_end_pos;
                return Ok(sink.map_val(kt, vt, first_res?));
            }

            let entries = decode_map_entries(cur, (kt, vt), count, depth, limits, trace, sink)?;
            Ok(sink.map_val(kt, vt, entries))
        }
        WireType::Union => {
            let active = cur.read_u8("union active member")?;
            if active == UNION_UNSET {
                return Ok(sink.union_val(active, None));
            }
            trace.push_path(|| format!("U{active}"));
            let inner = if has_tag {
                let hdr = cur.read_exact(4, "union value header")?;
                let inner_wt = WireType::try_from(hdr[3] & 0x1f)?;
                decode_value_body(cur, inner_wt, depth + 1, true, limits, trace, sink)?
            } else {
                let s = decode_struct_body(cur, true, depth + 1, limits, trace, sink)?;
                sink.struct_val(s)
            };
            trace.pop_path();
            Ok(sink.union_val(active, Some(inner)))
        }
        WireType::VariableTdf => {
            if cur.read_u8("variable tdf present")? == 0 {
                return Ok(sink.variable_tdf_val(false, 0, None));
            }
            let tdf_id = cur.read_varint()? as u32;
            trace.push_path(|| format!("V(0x{tdf_id:x})"));
            let s = if has_tag {
                if cur.peek_u8() == Some(0x00) {
                    cur.read_u8("empty variable tdf terminator")?;
                    sink.new_struct()
                } else {
                    let is_struct_hdr = cur
                        .buf
                        .get(cur.pos..cur.pos + 4)
                        .and_then(|h| WireType::try_from(h[3] & 0x1f).ok())
                        == Some(WireType::Struct);
                    if is_struct_hdr {
                        let start_pos = cur.pos;
                        let mark = trace.mark();
                        let wrapped = (|| -> Option<K::Struct> {
                            let _hdr = cur.read_exact(4, "variable tdf struct header").ok()?;
                            let inner =
                                decode_struct_body(cur, true, depth + 1, limits, trace, sink)
                                    .ok()?;
                            if cur.peek_u8() == Some(0x00) {
                                let _ = cur.read_u8("variable tdf trailing terminator");
                                Some(inner)
                            } else {
                                None
                            }
                        })();
                        match wrapped {
                            Some(inner) => inner,
                            None if cur.consume_backtrack() => {
                                cur.pos = start_pos;
                                trace.restore(mark);
                                decode_struct_body(cur, true, depth + 1, limits, trace, sink)?
                            }
                            None => return Err(WireError::UnexpectedEof("variable tdf struct")),
                        }
                    } else {
                        decode_struct_body(cur, true, depth + 1, limits, trace, sink)?
                    }
                }
            } else {
                let inner = decode_struct_body(cur, true, depth + 1, limits, trace, sink)?;
                if cur.peek_u8() == Some(0x00) {
                    cur.read_u8("variable tdf trailing terminator")?;
                }
                inner
            };
            trace.pop_path();
            Ok(sink.variable_tdf_val(true, tdf_id, Some(s)))
        }
        WireType::ObjectType => {
            let component = cur.read_u16_varint()?;
            let entity_type = cur.read_u16_varint()?;
            Ok(sink.object_type_val(component, entity_type))
        }
        WireType::ObjectId => {
            let component = cur.read_u16_varint()?;
            let entity_type = cur.read_u16_varint()?;
            let entity_id = cur.read_varint()?;
            Ok(sink.object_id_val(component, entity_type, entity_id))
        }
        WireType::Float => {
            let raw = cur.read_exact(4, "float32")?;
            Ok(sink.float_val(f32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]])))
        }
    }
}

#[cfg(test)]
mod tests;
