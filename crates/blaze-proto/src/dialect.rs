//! Uniform [`BlazeFrame`] and [`BlazeDialect`] abstractions spanning Fire1 and Fire2.

use bytes::{Bytes, BytesMut};

use crate::error::WireError;
use crate::fire1::Fire1Frame;
use crate::fire2::Fire2Frame;
use crate::heat2::{Heat2EncodeOptions, TdfStruct, decode_tdf_root, encode_tdf_root_with_options};

/// Blaze wire message type shared by Fire1 and Fire2 (`0..=5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MsgType {
    Message = 0,
    Reply = 1,
    Notification = 2,
    ErrorReply = 3,
    Ping = 4,
    PingReply = 5,
}

impl MsgType {
    pub fn from_u8(val: u8) -> Result<Self, WireError> {
        Self::try_from(val)
    }
}

impl TryFrom<u8> for MsgType {
    type Error = WireError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Message),
            1 => Ok(Self::Reply),
            2 => Ok(Self::Notification),
            3 => Ok(Self::ErrorReply),
            4 => Ok(Self::Ping),
            5 => Ok(Self::PingReply),
            other => Err(WireError::InvalidMessageType(other)),
        }
    }
}

/// Common interface implemented by [`Fire1Frame`] (Blaze 3.x) and [`Fire2Frame`] (Blaze 14.x).
pub trait BlazeFrame: Clone + Send + Sync + 'static {
    type ErrorCode: Copy + Eq + std::fmt::Debug + Send + Sync + 'static;

    fn component(&self) -> u16;
    fn command(&self) -> u16;
    fn msg_type(&self) -> MsgType;
    fn msg_num(&self) -> u32;
    fn user_index(&self) -> u8;
    fn payload(&self) -> &[u8];

    fn encode_options() -> Heat2EncodeOptions;

    fn decode_body(&self) -> Result<TdfStruct, WireError> {
        if self.payload().is_empty() {
            Ok(TdfStruct::new())
        } else {
            decode_tdf_root(self.payload())
        }
    }

    fn reply_raw(&self, payload: Bytes) -> Self;
    fn error_reply_raw(&self, code: Self::ErrorCode, payload: Bytes) -> Self;
    fn notification_raw(component: u16, command: u16, payload: Bytes) -> Self;
    fn ping_reply(&self) -> Self;

    fn reply(&self, body: &TdfStruct) -> Result<Self, WireError> {
        Ok(self.reply_raw(encode_tdf_root_with_options(body, Self::encode_options())?))
    }

    fn empty_reply(&self) -> Self {
        self.reply_raw(Bytes::new())
    }

    fn error_reply(
        &self,
        code: Self::ErrorCode,
        body: Option<&TdfStruct>,
    ) -> Result<Self, WireError> {
        let payload = match body {
            Some(s) => encode_tdf_root_with_options(s, Self::encode_options())?,
            None => Bytes::new(),
        };
        Ok(self.error_reply_raw(code, payload))
    }

    fn notification(component: u16, command: u16, body: &TdfStruct) -> Result<Self, WireError> {
        let payload = encode_tdf_root_with_options(body, Self::encode_options())?;
        Ok(Self::notification_raw(component, command, payload))
    }
}

impl BlazeFrame for Fire1Frame {
    type ErrorCode = u16;

    fn component(&self) -> u16 {
        self.component_id
    }
    fn command(&self) -> u16 {
        self.command_id
    }
    fn msg_type(&self) -> MsgType {
        self.msg_type
    }
    fn msg_num(&self) -> u32 {
        self.msg_num
    }
    fn user_index(&self) -> u8 {
        self.user_index
    }
    fn payload(&self) -> &[u8] {
        &self.payload
    }
    fn encode_options() -> Heat2EncodeOptions {
        Heat2EncodeOptions::blaze_3_15()
    }
    fn reply_raw(&self, payload: Bytes) -> Self {
        Self::reply_to(self, payload)
    }
    fn error_reply_raw(&self, code: u16, payload: Bytes) -> Self {
        Self::error_reply_to(self, code, payload)
    }
    fn notification_raw(component: u16, command: u16, payload: Bytes) -> Self {
        Self::notification(component, command, payload)
    }
    fn ping_reply(&self) -> Self {
        Self::ping_reply_to(self)
    }
}

impl BlazeFrame for Fire2Frame {
    type ErrorCode = u32;

    fn component(&self) -> u16 {
        self.component
    }
    fn command(&self) -> u16 {
        self.command
    }
    fn msg_type(&self) -> MsgType {
        self.msg_type
    }
    fn msg_num(&self) -> u32 {
        self.msg_num
    }
    fn user_index(&self) -> u8 {
        self.user_index
    }
    fn payload(&self) -> &[u8] {
        &self.payload
    }
    fn encode_options() -> Heat2EncodeOptions {
        Heat2EncodeOptions::blaze_14_2()
    }
    fn reply_raw(&self, payload: Bytes) -> Self {
        Self::reply(self, payload)
    }
    fn error_reply_raw(&self, code: u32, payload: Bytes) -> Self {
        Self::error_reply(self, code, payload)
    }
    fn notification_raw(component: u16, command: u16, payload: Bytes) -> Self {
        Self::notification(component, command, payload)
    }
    fn ping_reply(&self) -> Self {
        Self::ping_reply(self)
    }
}

/// Wire-framing dialect pairing a [`BlazeFrame`] with incremental encode/decode functions.
///
/// `max_bytes` enforces the dialect's frame size bound (payload bytes for [`Fire1Dialect`],
/// total frame bytes including header and metadata for [`Fire2Dialect`]).
pub trait BlazeDialect: Send + Sync + 'static {
    type Frame: BlazeFrame;
    const NAME: &'static str;
    const DEFAULT_MAX_BYTES: usize;

    fn encode_frame(
        frame: &Self::Frame,
        dst: &mut BytesMut,
        max_bytes: usize,
    ) -> Result<(), WireError>;

    fn decode_frame(src: &mut BytesMut, max_bytes: usize)
    -> Result<Option<Self::Frame>, WireError>;
}

/// Blaze 3.x Fire1 framing dialect.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fire1Dialect;

impl BlazeDialect for Fire1Dialect {
    type Frame = Fire1Frame;
    const NAME: &'static str = "fire1";
    const DEFAULT_MAX_BYTES: usize = crate::fire1::DEFAULT_MAX_FIRE1_PAYLOAD;

    fn encode_frame(
        frame: &Self::Frame,
        dst: &mut BytesMut,
        max_bytes: usize,
    ) -> Result<(), WireError> {
        frame.encode_into(dst, max_bytes)
    }

    fn decode_frame(
        src: &mut BytesMut,
        max_bytes: usize,
    ) -> Result<Option<Self::Frame>, WireError> {
        Fire1Frame::decode_from(src, max_bytes)
    }
}

/// Blaze 14.x / Spring14 Fire2 v2 framing dialect.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fire2Dialect;

impl BlazeDialect for Fire2Dialect {
    type Frame = Fire2Frame;
    const NAME: &'static str = "fire2";
    const DEFAULT_MAX_BYTES: usize = crate::fire2::DEFAULT_MAX_FIRE2_FRAME;

    fn encode_frame(
        frame: &Self::Frame,
        dst: &mut BytesMut,
        max_bytes: usize,
    ) -> Result<(), WireError> {
        frame.encode_into(dst, max_bytes)
    }

    fn decode_frame(
        src: &mut BytesMut,
        max_bytes: usize,
    ) -> Result<Option<Self::Frame>, WireError> {
        Fire2Frame::decode_from(src, max_bytes)
    }
}
