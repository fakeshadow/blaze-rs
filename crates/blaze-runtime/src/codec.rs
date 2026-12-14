//! `tokio_util::codec` framing adapters for [`Fire1Dialect`] and [`Fire2Dialect`].

use std::marker::PhantomData;

use blaze_proto::{BlazeDialect, Fire1Dialect, Fire2Dialect, WireError};
use bytes::BytesMut;
use tokio_util::codec::{Decoder, Encoder};

/// Default maximum Blaze frame size (1 MiB).
pub const DEFAULT_MAX_FRAME_BYTES: usize = 1024 * 1024;

/// Generic `tokio_util::codec` framing codec parameterized by [`BlazeDialect`].
#[derive(Debug, Clone)]
pub struct DialectCodec<D: BlazeDialect> {
    max_frame_bytes: usize,
    _marker: PhantomData<fn() -> D>,
}

impl<D: BlazeDialect> DialectCodec<D> {
    pub const fn new(max_frame_bytes: usize) -> Self {
        Self {
            max_frame_bytes,
            _marker: PhantomData,
        }
    }

    pub const fn max_frame_bytes(&self) -> usize {
        self.max_frame_bytes
    }
}

impl<D: BlazeDialect> Default for DialectCodec<D> {
    fn default() -> Self {
        Self::new(D::DEFAULT_MAX_BYTES)
    }
}

impl<D: BlazeDialect> Decoder for DialectCodec<D> {
    type Item = D::Frame;
    type Error = WireError;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        D::decode_frame(src, self.max_frame_bytes)
    }
}

impl<D: BlazeDialect> Encoder<D::Frame> for DialectCodec<D> {
    type Error = WireError;

    fn encode(&mut self, item: D::Frame, dst: &mut BytesMut) -> Result<(), Self::Error> {
        D::encode_frame(&item, dst, self.max_frame_bytes)
    }
}

/// Blaze 3.x Fire1 codec.
pub type Fire1Codec = DialectCodec<Fire1Dialect>;

/// Blaze 14.x / Spring14 Fire2 v2 codec.
pub type Fire2Codec = DialectCodec<Fire2Dialect>;

#[cfg(test)]
mod tests;
