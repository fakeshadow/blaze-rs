//! Blaze 14 (Spring14) Fire2 v2 16-byte frame format with `Blaze::Fire2Metadata` (pure sans-IO).
//!
//! Header layout (16 bytes big-endian):
//! - `0..4`  : `payload_size: u32` (BE)
//! - `4..6`  : `metadata_size: u16` (BE)
//! - `6..8`  : `component: u16` (BE)
//! - `8..10` : `command: u16` (BE)
//! - `10..13`: `msg_num: u24` (BE)
//! - `13`    : `(msg_type << 5) | (user_index & 0x1F)`
//! - `14..16`: `options: u16` (BE, typically 0)
//! - `16..16+metadata_size`: Heat2-encoded `Blaze::Fire2Metadata` (`CNTX`, `ERRC`, `SKEY`)
//! - `16+metadata_size..`: Heat2-encoded payload

use bytes::{Buf, BufMut, Bytes, BytesMut};

use crate::dialect::MsgType;
use crate::error::WireError;
use crate::heat2::{TdfStruct, TdfValue, decode_tdf_root, encode_tdf_root};

pub const FIRE2_HEADER_LEN: usize = 16;
/// Maximum Fire2 v2 frame size enforced by BlazeSDK 14 (`0x80000` = 512 KiB).
pub const DEFAULT_MAX_FIRE2_FRAME: usize = 0x80000;
/// Extended Fire2 v2 frame limit (`4 MiB`) for clients or tools permitting larger responses.
pub const EXTENDED_MAX_FIRE2_FRAME: usize = 4 * 1024 * 1024;
/// Maximum encoded `Blaze::Fire2Metadata` byte length (`u16::MAX` = 65,535 bytes).
pub const FIRE2_MAX_METADATA_LEN: usize = u16::MAX as usize;
/// BlazeSDK 14 default client ping interval in seconds (`15s`).
pub const FIRE2_DEFAULT_PING_SECS: u64 = 15;
/// BlazeSDK 14 default reconnect ping interval in seconds (`3s`).
pub const FIRE2_DEFAULT_RECONNECT_PING_SECS: u64 = 3;
/// BlazeSDK 14 default idle timeout in seconds (`20s`).
pub const FIRE2_DEFAULT_IDLE_TIMEOUT_SECS: u64 = 20;

const MSG_NUM_MASK: u32 = 0x00ff_ffff;

/// Fixed 16-byte big-endian Fire2 v2 frame header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fire2Header {
    pub payload_size: u32,
    pub metadata_size: u16,
    pub component: u16,
    pub command: u16,
    pub msg_num: u32,
    pub msg_type: MsgType,
    pub user_index: u8,
    pub options: u16,
}

impl Fire2Header {
    /// Encode this 16-byte big-endian Fire2 v2 header.
    pub fn encode(&self) -> [u8; FIRE2_HEADER_LEN] {
        let mut out = [0u8; FIRE2_HEADER_LEN];
        out[0..4].copy_from_slice(&self.payload_size.to_be_bytes());
        out[4..6].copy_from_slice(&self.metadata_size.to_be_bytes());
        out[6..8].copy_from_slice(&self.component.to_be_bytes());
        out[8..10].copy_from_slice(&self.command.to_be_bytes());
        out[10..13].copy_from_slice(&(self.msg_num & MSG_NUM_MASK).to_be_bytes()[1..]);
        out[13] = (((self.msg_type as u8) & 0x07) << 5) | (self.user_index & 0x1f);
        out[14..16].copy_from_slice(&self.options.to_be_bytes());
        out
    }

    /// Decode a 16-byte big-endian Fire2 v2 header from the start of `raw`.
    pub fn decode(raw: &[u8]) -> Result<Self, WireError> {
        if raw.len() < FIRE2_HEADER_LEN {
            return Err(WireError::UnexpectedEof("Fire2 header"));
        }
        let payload_size = u32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]);
        let metadata_size = u16::from_be_bytes([raw[4], raw[5]]);
        let component = u16::from_be_bytes([raw[6], raw[7]]);
        let command = u16::from_be_bytes([raw[8], raw[9]]);
        let msg_num = u32::from_be_bytes([0, raw[10], raw[11], raw[12]]);
        let msg_type = MsgType::try_from((raw[13] >> 5) & 0x07)?;
        let user_index = raw[13] & 0x1f;
        let options = u16::from_be_bytes([raw[14], raw[15]]);
        Ok(Self {
            payload_size,
            metadata_size,
            component,
            command,
            msg_num,
            msg_type,
            user_index,
            options,
        })
    }

    /// Total wire length in bytes (`16 + metadata_size + payload_size`), checked against overflow.
    pub fn checked_total_frame_len(&self) -> Option<usize> {
        FIRE2_HEADER_LEN
            .checked_add(usize::from(self.metadata_size))?
            .checked_add(self.payload_size as usize)
    }

    /// Saturating total wire length in bytes (`16 + metadata_size + payload_size`).
    pub fn total_frame_len(&self) -> usize {
        self.checked_total_frame_len().unwrap_or(usize::MAX)
    }
}

/// Decoded `Blaze::Fire2Metadata` (`CNTX`, `ERRC`, `SKEY`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fire2Metadata {
    pub context: Option<u64>,
    pub error_code: Option<u32>,
    pub session_key: Option<String>,
}

impl Fire2Metadata {
    pub fn is_empty(&self) -> bool {
        self.context.is_none() && self.error_code.is_none() && self.session_key.is_none()
    }

    pub fn encode(&self) -> Result<Bytes, WireError> {
        if self.is_empty() {
            return Ok(Bytes::new());
        }
        let mut s = TdfStruct::new();
        if let Some(ctx) = self.context {
            s.set("CNTX", TdfValue::uint(ctx));
        }
        if let Some(err) = self.error_code {
            s.set("ERRC", TdfValue::int(i64::from(err)));
        }
        if let Some(skey) = &self.session_key {
            s.set("SKEY", TdfValue::string(skey.clone()));
        }
        encode_tdf_root(&s)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let s = decode_tdf_root(bytes)?;
        Ok(Self {
            context: s.get_u64("CNTX"),
            error_code: s.get_u32("ERRC"),
            session_key: s.get_str("SKEY").map(str::to_owned),
        })
    }
}

/// A single Fire2 v2 (Blaze 14.x / Spring14) framed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fire2Frame {
    pub component: u16,
    pub command: u16,
    pub msg_num: u32,
    pub msg_type: MsgType,
    pub user_index: u8,
    pub options: u16,
    pub metadata: Fire2Metadata,
    pub payload: Bytes,
}

impl Fire2Frame {
    pub fn request(component: u16, command: u16, msg_num: u32, payload: impl Into<Bytes>) -> Self {
        Self {
            component,
            command,
            msg_num: msg_num & MSG_NUM_MASK,
            msg_type: MsgType::Message,
            user_index: 0,
            options: 0,
            metadata: Fire2Metadata::default(),
            payload: payload.into(),
        }
    }

    pub fn reply(req: &Self, payload: impl Into<Bytes>) -> Self {
        Self {
            component: req.component,
            command: req.command,
            msg_num: req.msg_num & MSG_NUM_MASK,
            msg_type: MsgType::Reply,
            user_index: req.user_index & 0x1f,
            options: 0,
            metadata: Fire2Metadata::default(),
            payload: payload.into(),
        }
    }

    pub fn reply_with_session_key(
        req: &Self,
        session_key: impl Into<String>,
        payload: impl Into<Bytes>,
    ) -> Self {
        let mut frame = Self::reply(req, payload);
        frame.metadata.session_key = Some(session_key.into());
        frame
    }

    pub fn error_reply(req: &Self, error_code: u32, payload: impl Into<Bytes>) -> Self {
        Self {
            msg_type: MsgType::ErrorReply,
            metadata: Fire2Metadata {
                error_code: Some(error_code),
                ..Fire2Metadata::default()
            },
            ..Self::reply(req, payload)
        }
    }

    pub fn notification(component: u16, command: u16, payload: impl Into<Bytes>) -> Self {
        Self::notification_for_user(component, command, 0, payload)
    }

    pub fn notification_for_user(
        component: u16,
        command: u16,
        user_index: u8,
        payload: impl Into<Bytes>,
    ) -> Self {
        Self {
            msg_type: MsgType::Notification,
            user_index: user_index & 0x1f,
            ..Self::request(component, command, 0, payload)
        }
    }

    pub fn ping(msg_num: u32) -> Self {
        Self {
            component: 0,
            command: 0,
            msg_num: msg_num & MSG_NUM_MASK,
            msg_type: MsgType::Ping,
            user_index: 0,
            options: 0,
            metadata: Fire2Metadata::default(),
            payload: Bytes::new(),
        }
    }

    pub fn ping_reply(req: &Self) -> Self {
        Self {
            component: 0,
            command: 0,
            msg_type: MsgType::PingReply,
            ..Self::reply(req, Bytes::new())
        }
    }

    pub fn with_user_index(mut self, user_index: u8) -> Self {
        self.user_index = user_index & 0x1f;
        self
    }

    pub fn with_session_key(mut self, session_key: impl Into<String>) -> Self {
        self.metadata.session_key = Some(session_key.into());
        self
    }

    pub fn with_context(mut self, context: u64) -> Self {
        self.metadata.context = Some(context);
        self
    }

    pub fn session_key(&self) -> Option<&str> {
        self.metadata.session_key.as_deref()
    }

    pub fn error_code(&self) -> Option<u32> {
        self.metadata.error_code
    }

    pub fn context(&self) -> Option<u64> {
        self.metadata.context
    }

    /// Encode this frame into a new `Vec<u8>` using [`DEFAULT_MAX_FIRE2_FRAME`] (`512 KiB`).
    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        let mut buf = BytesMut::with_capacity(FIRE2_HEADER_LEN + 64 + self.payload.len());
        self.encode_into(&mut buf, DEFAULT_MAX_FIRE2_FRAME)?;
        Ok(buf.to_vec())
    }

    /// Append this frame to `dst`, rejecting frames whose total wire size exceeds `max_frame_bytes`.
    pub fn encode_into(&self, dst: &mut BytesMut, max_frame_bytes: usize) -> Result<(), WireError> {
        if self.msg_num > MSG_NUM_MASK {
            return Err(WireError::MsgNumOverflow(self.msg_num));
        }
        let meta_bytes = self.metadata.encode()?;
        let meta_len =
            u16::try_from(meta_bytes.len()).map_err(|_| WireError::MetadataTooLarge {
                len: meta_bytes.len(),
            })?;
        let total = FIRE2_HEADER_LEN + meta_bytes.len() + self.payload.len();
        if total > max_frame_bytes {
            return Err(WireError::FrameTooLarge {
                len: total,
                max: max_frame_bytes,
            });
        }
        let payload_len =
            u32::try_from(self.payload.len()).map_err(|_| WireError::FrameTooLarge {
                len: total,
                max: max_frame_bytes,
            })?;

        dst.reserve(total);
        dst.put_u32(payload_len);
        dst.put_u16(meta_len);
        dst.put_u16(self.component);
        dst.put_u16(self.command);
        dst.put_slice(&self.msg_num.to_be_bytes()[1..]);
        dst.put_u8((((self.msg_type as u8) & 0x07) << 5) | (self.user_index & 0x1f));
        dst.put_u16(self.options);
        dst.extend_from_slice(&meta_bytes);
        dst.extend_from_slice(&self.payload);
        Ok(())
    }

    /// Incrementally decode one Fire2 frame from `src`, leaving trailing bytes intact.
    pub fn decode_from(
        src: &mut BytesMut,
        max_frame_bytes: usize,
    ) -> Result<Option<Self>, WireError> {
        if src.len() < FIRE2_HEADER_LEN {
            return Ok(None);
        }
        let payload_len = u32::from_be_bytes([src[0], src[1], src[2], src[3]]) as usize;
        let meta_len = usize::from(u16::from_be_bytes([src[4], src[5]]));
        let total = FIRE2_HEADER_LEN
            .checked_add(meta_len)
            .and_then(|v| v.checked_add(payload_len))
            .ok_or(WireError::FrameTooLarge {
                len: usize::MAX,
                max: max_frame_bytes,
            })?;
        if total > max_frame_bytes {
            return Err(WireError::FrameTooLarge {
                len: total,
                max: max_frame_bytes,
            });
        }
        if src.len() < total {
            return Ok(None);
        }

        let component = u16::from_be_bytes([src[6], src[7]]);
        let command = u16::from_be_bytes([src[8], src[9]]);
        let msg_num = u32::from_be_bytes([0, src[10], src[11], src[12]]);
        let msg_type = MsgType::try_from((src[13] >> 5) & 0x07)?;
        let user_index = src[13] & 0x1f;
        let options = u16::from_be_bytes([src[14], src[15]]);

        src.advance(FIRE2_HEADER_LEN);
        let meta_raw = src.split_to(meta_len);
        let payload = src.split_to(payload_len).freeze();
        let metadata = Fire2Metadata::decode(&meta_raw)?;
        Ok(Some(Self {
            component,
            command,
            msg_num,
            msg_type,
            user_index,
            options,
            metadata,
            payload,
        }))
    }

    /// Decode a complete Fire2 frame from `bytes` using [`DEFAULT_MAX_FIRE2_FRAME`].
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        Self::decode_with_limit(bytes, DEFAULT_MAX_FIRE2_FRAME)
    }

    /// Decode a complete Fire2 frame from `bytes` enforcing `max_frame_bytes`.
    pub fn decode_with_limit(bytes: &[u8], max_frame_bytes: usize) -> Result<Self, WireError> {
        let mut buf = BytesMut::from(bytes);
        Self::decode_from(&mut buf, max_frame_bytes)?.ok_or(WireError::UnexpectedEof("Fire2 frame"))
    }

    /// Incrementally decode one Fire2 frame from a `Vec<u8>`, draining consumed bytes from the front.
    pub fn try_decode_from_vec(
        buf: &mut Vec<u8>,
        max_frame_bytes: usize,
    ) -> Result<Option<Self>, WireError> {
        let mut bytes_mut = BytesMut::from(buf.as_slice());
        let initial = bytes_mut.len();
        let res = Self::decode_from(&mut bytes_mut, max_frame_bytes)?;
        if res.is_some() {
            buf.drain(..initial - bytes_mut.len());
        }
        Ok(res)
    }
}

/// Sans-IO streaming TCP reassembly decoder for Fire2 v2 frames.
#[derive(Debug, Clone)]
pub struct Fire2StreamDecoder {
    buf: BytesMut,
    max_frame_bytes: usize,
}

impl Default for Fire2StreamDecoder {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_FIRE2_FRAME)
    }
}

impl Fire2StreamDecoder {
    pub fn new(max_frame_bytes: usize) -> Self {
        Self {
            buf: BytesMut::new(),
            max_frame_bytes,
        }
    }

    pub fn max_frame_bytes(&self) -> usize {
        self.max_frame_bytes
    }

    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }

    /// Append incoming TCP bytes to the internal reassembly buffer.
    pub fn push_bytes(&mut self, data: &[u8]) {
        self.buf.extend_from_slice(data);
    }

    /// Pop the next complete [`Fire2Frame`], or `Ok(None)` when more bytes are needed.
    ///
    /// Clears the internal buffer if a frame exceeds `max_frame_bytes`.
    pub fn next_frame(&mut self) -> Result<Option<Fire2Frame>, WireError> {
        match Fire2Frame::decode_from(&mut self.buf, self.max_frame_bytes) {
            Ok(frame) => Ok(frame),
            Err(err @ WireError::FrameTooLarge { .. }) => {
                self.buf.clear();
                Err(err)
            }
            Err(err) => Err(err),
        }
    }
}

#[cfg(test)]
mod tests;
