//! Wire-level error types shared across Heat2, Fire1, Fire2, and Redirector codecs.

use thiserror::Error;

/// Errors returned by Heat2, Fire1, and Fire2 wire encoders and decoders.
#[derive(Debug, Error)]
pub enum WireError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("unexpected end of buffer while decoding {0}")]
    UnexpectedEof(&'static str),
    #[error("invalid Blaze message type: {0}")]
    InvalidMessageType(u8),
    #[error("Blaze frame size {len} exceeds maximum allowed {max}")]
    FrameTooLarge { len: usize, max: usize },
    #[error("Blaze msg_num 0x{0:x} exceeds wire bit width")]
    MsgNumOverflow(u32),
    #[error("Fire2 metadata size {len} exceeds u16::MAX")]
    MetadataTooLarge { len: usize },
    #[error("invalid Heat2 wire type: {0}")]
    InvalidWireType(u8),
    #[error("invalid Heat2 tag: '{0}' (must be 1..=4 ASCII chars in 0x20..=0x5F)")]
    InvalidTag(String),
    #[error("Heat2 nesting depth exceeded limit ({0})")]
    NestingTooDeep(usize),
    #[error("Heat2 collection length {len} exceeds limit {max}")]
    CollectionTooLarge { len: usize, max: usize },
    #[error("Heat2 varint overflow")]
    VarintOverflow,
    #[error("invalid Heat2 string length: {0}")]
    InvalidString(usize),
    #[error("Heat2 string length {len} exceeds field maximum {max}")]
    StringTooLong { len: usize, max: usize },
    #[error("invalid UTF-8 string in TDF payload")]
    InvalidUtf8,
    #[error("trailing bytes or malformed TDF: {0}")]
    Malformed(String),
}
