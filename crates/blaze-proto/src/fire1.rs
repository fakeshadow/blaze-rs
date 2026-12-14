//! Blaze 3.x Fire1 binary frame format (pure sans-IO).
//!
//! Base header (12 bytes big-endian):
//! - `[0..2]`: `size_lo` (`u16`)
//! - `[2..4]`: `component_id` (`u16`)
//! - `[4..6]`: `command_id` (`u16`)
//! - `[6..8]`: `error_code` (`u16`)
//! - `[8]`: `(msg_type[3:0] << 4) | (user_index[3:0])`
//! - `[9]`: `(options[3:0] << 4) | ((msg_num >> 16) & 0x0F)`
//! - `[10..12]`: `msg_num_lo` (`u16`)
//! - If `options & 1` (`OPT_JUMBO_FRAME`): +2 bytes `[(size >> 24), (size >> 16)]`
//!   (clients may set this flag even when `size <= 0xFFFF`, writing `size_hi = 0`)
//! - If `options & 2` (`OPT_JUMBO_CONTEXT` / `OPT_HAS_CONTEXT`): +4 bytes `context_lo` (`u32` BE)
//! - If `(options & 2) != 0 && (options & 8) != 0` (`OPT_JUMBO_CONTEXT_HI`, Blaze 3.19+):
//!   +4 bytes `context_hi` (`u32` BE) immediately following `context_lo` (word-swapped 64-bit context)

use bytes::{Buf, BufMut, Bytes, BytesMut};

use crate::dialect::MsgType;
use crate::error::WireError;

pub const FIRE1_BASE_HEADER_LEN: usize = 12;
pub const OPT_JUMBO_FRAME: u8 = 0x01;
pub const OPT_JUMBO_CONTEXT: u8 = 0x02;
/// Alias for [`OPT_JUMBO_CONTEXT`] (bit `0x02`: 32-bit `context_lo` word present).
pub const OPT_HAS_CONTEXT: u8 = OPT_JUMBO_CONTEXT;
/// Blaze 3.19+ option bit (`0x08`, valid alongside [`OPT_JUMBO_CONTEXT`]):
/// appends a 4-byte big-endian `context_hi` word immediately after `context_lo`.
pub const OPT_JUMBO_CONTEXT_HI: u8 = 0x08;
pub const DEFAULT_MAX_FIRE1_PAYLOAD: usize = 1024 * 1024;

const MSG_NUM_MASK: u32 = 0x000f_ffff;

/// A single Fire1 (Blaze 3.x) framed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fire1Frame {
    pub component_id: u16,
    pub command_id: u16,
    pub error_code: u16,
    pub msg_type: MsgType,
    pub user_index: u8,
    pub msg_num: u32,
    pub context: Option<u32>,
    pub payload: Bytes,
}

impl Fire1Frame {
    pub fn request(
        component_id: u16,
        command_id: u16,
        msg_num: u32,
        payload: impl Into<Bytes>,
    ) -> Self {
        Self {
            component_id,
            command_id,
            error_code: 0,
            msg_type: MsgType::Message,
            user_index: 0,
            msg_num: msg_num & MSG_NUM_MASK,
            context: None,
            payload: payload.into(),
        }
    }

    pub fn reply_to(req: &Self, payload: impl Into<Bytes>) -> Self {
        Self {
            component_id: req.component_id,
            command_id: req.command_id,
            error_code: 0,
            msg_type: MsgType::Reply,
            user_index: req.user_index & 0x0f,
            msg_num: req.msg_num & MSG_NUM_MASK,
            context: None,
            payload: payload.into(),
        }
    }

    pub fn error_reply_to(req: &Self, error_code: u16, payload: impl Into<Bytes>) -> Self {
        Self {
            error_code,
            msg_type: MsgType::ErrorReply,
            ..Self::reply_to(req, payload)
        }
    }

    pub fn notification(component_id: u16, command_id: u16, payload: impl Into<Bytes>) -> Self {
        Self::notification_for_user(component_id, command_id, 0, payload)
    }

    /// Create an asynchronous server-pushed `Notification` frame targeting `user_index` (`0..=15`).
    pub fn notification_for_user(
        component_id: u16,
        command_id: u16,
        user_index: u8,
        payload: impl Into<Bytes>,
    ) -> Self {
        Self {
            user_index: user_index & 0x0f,
            msg_type: MsgType::Notification,
            ..Self::request(component_id, command_id, 0, payload)
        }
    }

    /// Create a 12-byte all-zero Blaze 2.x keepalive ping/pong frame.
    pub fn keepalive_zero() -> Self {
        Self {
            component_id: 0,
            command_id: 0,
            error_code: 0,
            msg_type: MsgType::Message,
            user_index: 0,
            msg_num: 0,
            context: None,
            payload: Bytes::new(),
        }
    }

    /// Returns `true` if this frame is a 12-byte all-zero Blaze 2.x keepalive ping/pong frame.
    pub fn is_keepalive_zero(&self) -> bool {
        self.payload.is_empty()
            && self.component_id == 0
            && self.command_id == 0
            && self.error_code == 0
            && self.msg_type == MsgType::Message
            && self.user_index == 0
            && self.msg_num == 0
            && self.context.is_none()
    }

    pub fn ping(msg_num: u32) -> Self {
        Self {
            component_id: 0,
            command_id: 0,
            error_code: 0,
            msg_type: MsgType::Ping,
            user_index: 0,
            msg_num: msg_num & MSG_NUM_MASK,
            context: None,
            payload: Bytes::new(),
        }
    }

    pub fn ping_reply_to(req: &Self) -> Self {
        Self {
            msg_type: MsgType::PingReply,
            ..Self::reply_to(req, Bytes::new())
        }
    }

    /// Encode this frame into a new `Vec<u8>` using [`DEFAULT_MAX_FIRE1_PAYLOAD`].
    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        let mut buf = BytesMut::with_capacity(FIRE1_BASE_HEADER_LEN + 6 + self.payload.len());
        self.encode_into(&mut buf, DEFAULT_MAX_FIRE1_PAYLOAD)?;
        Ok(buf.to_vec())
    }

    /// Encode this frame with an explicit 64-bit Fire1 context (Blaze 3.19+) into a new `Vec<u8>`
    /// using [`DEFAULT_MAX_FIRE1_PAYLOAD`].
    pub fn encode_with_context64(&self, context: Option<u64>) -> Result<Vec<u8>, WireError> {
        let mut buf = BytesMut::with_capacity(FIRE1_BASE_HEADER_LEN + 10 + self.payload.len());
        self.encode_into_with_context64(&mut buf, DEFAULT_MAX_FIRE1_PAYLOAD, context)?;
        Ok(buf.to_vec())
    }

    /// Append this frame to `dst`, rejecting payloads larger than `max_payload_bytes`.
    pub fn encode_into(
        &self,
        dst: &mut BytesMut,
        max_payload_bytes: usize,
    ) -> Result<(), WireError> {
        self.encode_into_with_context64(dst, max_payload_bytes, self.context.map(u64::from))
    }

    /// Append this frame to `dst` with an explicit optional 64-bit context (overriding
    /// `self.context`).
    ///
    /// When `context` is `Some(ctx)`:
    /// - Sets [`OPT_JUMBO_CONTEXT`] (`0x02`) and writes `ctx as u32` (`ctx_lo`, big-endian).
    /// - If `(ctx >> 32) != 0`, also sets [`OPT_JUMBO_CONTEXT_HI`] (`0x08`) and immediately writes
    ///   `(ctx >> 32) as u32` (`ctx_hi`, big-endian) after `ctx_lo` (word-swapped 64-bit layout).
    pub fn encode_into_with_context64(
        &self,
        dst: &mut BytesMut,
        max_payload_bytes: usize,
        context: Option<u64>,
    ) -> Result<(), WireError> {
        let len = self.payload.len();
        if len > max_payload_bytes {
            return Err(WireError::FrameTooLarge {
                len,
                max: max_payload_bytes,
            });
        }
        if self.msg_num > MSG_NUM_MASK {
            return Err(WireError::MsgNumOverflow(self.msg_num));
        }

        let len_u32 = u32::try_from(len).map_err(|_| WireError::FrameTooLarge {
            len,
            max: max_payload_bytes,
        })?;
        let jumbo_frame = len_u32 > 0xffff;
        let has_ctx = context.is_some();
        let has_ctx_hi = context.is_some_and(|c| (c >> 32) != 0);
        let options = if jumbo_frame { OPT_JUMBO_FRAME } else { 0 }
            | if has_ctx { OPT_JUMBO_CONTEXT } else { 0 }
            | if has_ctx_hi { OPT_JUMBO_CONTEXT_HI } else { 0 };

        let header_len = FIRE1_BASE_HEADER_LEN
            + usize::from(jumbo_frame) * 2
            + usize::from(has_ctx) * 4
            + usize::from(has_ctx_hi) * 4;
        dst.reserve(header_len + len);

        dst.put_u16(len_u32 as u16);
        dst.put_u16(self.component_id);
        dst.put_u16(self.command_id);
        dst.put_u16(self.error_code);
        dst.put_u8(((self.msg_type as u8) << 4) | (self.user_index & 0x0f));
        dst.put_u8((options << 4) | ((self.msg_num >> 16) as u8 & 0x0f));
        dst.put_u16(self.msg_num as u16);
        if jumbo_frame {
            dst.put_u8((len_u32 >> 24) as u8);
            dst.put_u8((len_u32 >> 16) as u8);
        }
        if let Some(ctx) = context {
            dst.put_u32(ctx as u32);
            if has_ctx_hi {
                dst.put_u32((ctx >> 32) as u32);
            }
        }
        dst.extend_from_slice(&self.payload);
        Ok(())
    }

    /// Incrementally decode one Fire1 frame from `src`, leaving trailing bytes intact.
    ///
    /// If the frame carries a Blaze 3.19+ 64-bit context (`OPT_JUMBO_CONTEXT | OPT_JUMBO_CONTEXT_HI`),
    /// both 4-byte context words are consumed so payload alignment stays intact, while
    /// `frame.context` retains `Some(ctx_lo)`. Use [`Self::decode_from_with_context64`] to obtain
    /// the full 64-bit context.
    pub fn decode_from(
        src: &mut BytesMut,
        max_payload_bytes: usize,
    ) -> Result<Option<Self>, WireError> {
        Ok(Self::decode_from_with_context64(src, max_payload_bytes)?.map(|(frame, _)| frame))
    }

    /// Incrementally decode one Fire1 frame and its optional 64-bit context from `src`,
    /// leaving trailing bytes intact.
    ///
    /// When `OPT_JUMBO_CONTEXT` (`0x02`) is set without `OPT_JUMBO_CONTEXT_HI` (`0x08`), the
    /// returned 64-bit context is `Some(u64::from(ctx_lo))`. When both flags are set, `ctx_lo`
    /// is read first and `ctx_hi` second, yielding `Some((u64::from(ctx_hi) << 32) | u64::from(ctx_lo))`
    /// while `frame.context` holds `Some(ctx_lo)`.
    pub fn decode_from_with_context64(
        src: &mut BytesMut,
        max_payload_bytes: usize,
    ) -> Result<Option<(Self, Option<u64>)>, WireError> {
        if src.len() < FIRE1_BASE_HEADER_LEN {
            return Ok(None);
        }

        let size_lo = u16::from_be_bytes([src[0], src[1]]) as u32;
        let component_id = u16::from_be_bytes([src[2], src[3]]);
        let command_id = u16::from_be_bytes([src[4], src[5]]);
        let error_code = u16::from_be_bytes([src[6], src[7]]);
        let msg_type = MsgType::try_from(src[8] >> 4)?;
        let user_index = src[8] & 0x0f;
        let options = src[9] >> 4;
        let msg_num =
            (((src[9] & 0x0f) as u32) << 16) | u16::from_be_bytes([src[10], src[11]]) as u32;

        let mut offset = FIRE1_BASE_HEADER_LEN;
        let mut size = size_lo;
        if (options & OPT_JUMBO_FRAME) != 0 {
            if src.len() < offset + 2 {
                return Ok(None);
            }
            size |= ((src[offset] as u32) << 24) | ((src[offset + 1] as u32) << 16);
            offset += 2;
        }

        let size_usize = size as usize;
        if size_usize > max_payload_bytes {
            return Err(WireError::FrameTooLarge {
                len: size_usize,
                max: max_payload_bytes,
            });
        }

        let (context, context64) = if (options & OPT_JUMBO_CONTEXT) != 0 {
            if src.len() < offset + 4 {
                return Ok(None);
            }
            let ctx_lo = u32::from_be_bytes([
                src[offset],
                src[offset + 1],
                src[offset + 2],
                src[offset + 3],
            ]);
            offset += 4;
            let ctx_hi = if (options & OPT_JUMBO_CONTEXT_HI) != 0 {
                if src.len() < offset + 4 {
                    return Ok(None);
                }
                let hi = u32::from_be_bytes([
                    src[offset],
                    src[offset + 1],
                    src[offset + 2],
                    src[offset + 3],
                ]);
                offset += 4;
                hi
            } else {
                0
            };
            let full = (u64::from(ctx_hi) << 32) | u64::from(ctx_lo);
            (Some(ctx_lo), Some(full))
        } else {
            (None, None)
        };

        let total_len = offset
            .checked_add(size_usize)
            .ok_or(WireError::FrameTooLarge {
                len: size_usize,
                max: max_payload_bytes,
            })?;
        if src.len() < total_len {
            return Ok(None);
        }

        src.advance(offset);
        let payload = src.split_to(size_usize).freeze();

        Ok(Some((
            Self {
                component_id,
                command_id,
                error_code,
                msg_type,
                user_index,
                msg_num,
                context,
                payload,
            },
            context64,
        )))
    }

    /// Incrementally decode one Fire1 frame from a `Vec<u8>`, draining consumed bytes from the front.
    pub fn try_decode_from_vec(
        buf: &mut Vec<u8>,
        max_payload_bytes: usize,
    ) -> Result<Option<Self>, WireError> {
        let mut bytes_mut = BytesMut::from(buf.as_slice());
        let initial = bytes_mut.len();
        let res = Self::decode_from(&mut bytes_mut, max_payload_bytes)?;
        if res.is_some() {
            buf.drain(..initial - bytes_mut.len());
        }
        Ok(res)
    }
}

#[cfg(test)]
mod tests;
