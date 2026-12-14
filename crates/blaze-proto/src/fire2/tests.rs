use super::*;

#[test]
fn fire2_v2_16byte_header_roundtrip() {
    let req = Fire2Frame {
        component: 0x0004,
        command: 13,
        msg_num: 0x12_3456,
        msg_type: MsgType::Message,
        user_index: 3,
        options: 0,
        metadata: Fire2Metadata {
            context: Some(0xdead_beef),
            error_code: None,
            session_key: Some("sess-key-01".to_string()),
        },
        payload: Bytes::from_static(b"\x01\x02\x03\x04"),
    };
    let mut buf = BytesMut::new();
    req.encode_into(&mut buf, DEFAULT_MAX_FIRE2_FRAME)
        .expect("encode");

    assert_eq!(buf[13], 0x03);
    assert_eq!(&buf[0..4], &4u32.to_be_bytes());
    assert_eq!(&buf[6..8], &0x0004u16.to_be_bytes());
    assert_eq!(&buf[8..10], &13u16.to_be_bytes());
    assert_eq!(&buf[10..13], &[0x12, 0x34, 0x56]);

    let decoded = Fire2Frame::decode_from(&mut buf, DEFAULT_MAX_FIRE2_FRAME)
        .expect("decode")
        .expect("complete frame");
    assert_eq!(decoded, req);
}

#[test]
fn error_reply_encodes_errc_in_metadata() {
    let req = Fire2Frame::request(0x0009, 7, 1, Bytes::new());
    let err = Fire2Frame::error_reply(&req, 0x4003_0000, Bytes::new());
    let mut buf = BytesMut::new();
    err.encode_into(&mut buf, 4096).expect("encode error reply");
    assert_eq!((buf[13] >> 5) & 0x07, MsgType::ErrorReply as u8);
    let decoded = Fire2Frame::decode_from(&mut buf, 4096)
        .expect("decode")
        .expect("frame");
    assert_eq!(decoded.metadata.error_code, Some(0x4003_0000));
    assert_eq!(decoded.error_code(), Some(0x4003_0000));
}

#[test]
fn fire2_default_limit_512kib_ping_and_msg_num_overflow() {
    assert_eq!(DEFAULT_MAX_FIRE2_FRAME, 0x80000);
    assert_eq!(FIRE2_DEFAULT_PING_SECS, 15);
    assert_eq!(FIRE2_DEFAULT_RECONNECT_PING_SECS, 3);
    assert_eq!(FIRE2_DEFAULT_IDLE_TIMEOUT_SECS, 20);

    let ping = Fire2Frame::ping(42).with_user_index(5);
    let mut raw = ping.encode().expect("encode ping");
    let decoded = Fire2Frame::try_decode_from_vec(&mut raw, DEFAULT_MAX_FIRE2_FRAME)
        .expect("decode ping")
        .expect("complete ping");
    assert!(raw.is_empty());
    assert_eq!(decoded.msg_type, MsgType::Ping);
    assert_eq!(decoded.msg_num, 42);
    assert_eq!(decoded.user_index, 5);

    let pong = Fire2Frame::ping_reply(&decoded);
    assert_eq!(pong.msg_type, MsgType::PingReply);
    assert_eq!(pong.msg_num, 42);
    assert_eq!(pong.user_index, 5);

    // Reject frames exceeding BlazeSDK 14's 0x80000 (512 KiB) frame cap.
    let too_big = Fire2Frame::request(0x0009, 1, 1, vec![0u8; DEFAULT_MAX_FIRE2_FRAME]);
    assert!(matches!(
        too_big.encode(),
        Err(WireError::FrameTooLarge { .. })
    ));

    // Reject msg_num exceeding 24-bit limit.
    let overflow = Fire2Frame {
        msg_num: 0x0100_0000,
        ..Fire2Frame::request(0x0009, 1, 0, Bytes::new())
    };
    assert!(matches!(
        overflow.encode(),
        Err(WireError::MsgNumOverflow(0x0100_0000))
    ));

    // Fire2Header + Fire2StreamDecoder incremental reassembly.
    let frame = Fire2Frame::request(0x0023, 10, 7, b"hi".as_slice()).with_user_index(2);
    let raw = frame.encode().expect("encode");
    let hdr = Fire2Header::decode(&raw).expect("decode header");
    assert_eq!(hdr.encode(), raw[..FIRE2_HEADER_LEN]);
    assert_eq!(hdr.total_frame_len(), raw.len());

    let mut stream = Fire2StreamDecoder::new(EXTENDED_MAX_FIRE2_FRAME);
    stream.push_bytes(&raw[..5]);
    assert!(stream.next_frame().unwrap().is_none());
    stream.push_bytes(&raw[5..]);
    assert_eq!(stream.next_frame().unwrap(), Some(frame));
    assert_eq!(stream.buffered_len(), 0);
}
