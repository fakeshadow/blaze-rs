use super::*;
use blaze_proto::{Fire1Frame, Fire2Frame};
use bytes::Bytes;

#[test]
fn fire1_and_fire2_codecs_roundtrip() {
    let mut f1 = Fire1Codec::default();
    assert_eq!(
        f1.max_frame_bytes(),
        blaze_proto::fire1::DEFAULT_MAX_FIRE1_PAYLOAD
    );
    let req1 = Fire1Frame::request(0x0009, 0x0007, 1, Bytes::from_static(b"abc"));
    let mut buf1 = BytesMut::new();
    f1.encode(req1.clone(), &mut buf1).unwrap();
    assert_eq!(f1.decode(&mut buf1).unwrap().unwrap(), req1);
    assert!(buf1.is_empty());

    let mut f2 = Fire2Codec::default();
    assert_eq!(f2.max_frame_bytes(), 0x80000);
    let req2 = Fire2Frame::request(0x0009, 0x0007, 42, Bytes::from_static(b"xyz"));
    let mut buf2 = BytesMut::new();
    f2.encode(req2.clone(), &mut buf2).unwrap();
    assert_eq!(f2.decode(&mut buf2).unwrap().unwrap(), req2);
    assert!(buf2.is_empty());
}
