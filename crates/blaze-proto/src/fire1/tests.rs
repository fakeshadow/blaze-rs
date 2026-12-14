use super::*;

#[test]
fn fire1_base_jumbo_and_invalid_frames() {
    let frame = Fire1Frame {
        component_id: 5,
        command_id: 1,
        error_code: 0,
        msg_type: MsgType::Message,
        user_index: 0,
        msg_num: 0x0001_2345,
        context: None,
        payload: Bytes::from_static(&[1, 2, 3, 4]),
    };
    let wire = frame.encode().expect("encode base");
    assert_eq!(wire.len(), 16);
    assert_eq!(&wire[0..2], &[0x00, 0x04]);
    assert_eq!(&wire[2..4], &[0x00, 0x05]);
    assert_eq!(&wire[4..6], &[0x00, 0x01]);
    assert_eq!(wire[8], 0x00);
    assert_eq!(wire[9], 0x01);
    assert_eq!(&wire[10..12], &[0x23, 0x45]);

    let mut src = BytesMut::from(wire.as_slice());
    assert_eq!(
        Fire1Frame::decode_from(&mut src, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap(),
        frame
    );

    // Jumbo payload (> 65535) + jumbo context
    let jumbo = Fire1Frame {
        component_id: 9,
        command_id: 7,
        error_code: 0,
        msg_type: MsgType::Reply,
        user_index: 3,
        msg_num: 42,
        context: Some(0xcafe_babe),
        payload: Bytes::from(vec![0x5au8; 70_000]),
    };
    let wire = jumbo.encode().expect("encode jumbo");
    assert_eq!(wire[9] >> 4, OPT_JUMBO_FRAME | OPT_JUMBO_CONTEXT);
    let mut src = BytesMut::from(wire.as_slice());
    assert_eq!(
        Fire1Frame::decode_from(&mut src, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap(),
        jumbo
    );

    // Invalid msg_type nibble (0x0f and 0x06)
    let mut bad = BytesMut::from(&[0u8; 12][..]);
    bad[8] = 0xf0;
    assert!(matches!(
        Fire1Frame::decode_from(&mut bad, DEFAULT_MAX_FIRE1_PAYLOAD),
        Err(WireError::InvalidMessageType(0x0f))
    ));
    bad[8] = 0x60;
    assert!(matches!(
        Fire1Frame::decode_from(&mut bad, DEFAULT_MAX_FIRE1_PAYLOAD),
        Err(WireError::InvalidMessageType(0x06))
    ));
}

#[test]
fn fire1_all_six_msg_types_and_jumbo_options() {
    let req = Fire1Frame::request(0x0009, 0x0007, 0x000f_abcd, vec![0xaa, 0xbb]);
    let rep = Fire1Frame::reply_to(&req, vec![0xcc]);
    let notif = Fire1Frame::notification(0x0004, 0x0014, vec![0xdd]);
    let err = Fire1Frame::error_reply_to(&req, 0x4004, vec![]);
    let ping = Fire1Frame::ping(77);
    let ping_rep = Fire1Frame::ping_reply_to(&ping);

    let frames = [
        (req, MsgType::Message, 0u8),
        (rep, MsgType::Reply, 1u8),
        (notif, MsgType::Notification, 2u8),
        (err, MsgType::ErrorReply, 3u8),
        (ping, MsgType::Ping, 4u8),
        (ping_rep, MsgType::PingReply, 5u8),
    ];

    for (frame, expected_type, expected_nibble) in frames {
        assert_eq!(frame.msg_type, expected_type);
        if expected_type == MsgType::Notification {
            assert_eq!(frame.msg_num, 0);
        }
        let wire = frame.encode().expect("encode");
        assert_eq!(wire[8] >> 4, expected_nibble);
        let mut src = BytesMut::from(wire.as_slice());
        let decoded = Fire1Frame::decode_from(&mut src, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap();
        assert_eq!(decoded, frame);
        assert!(src.is_empty());
    }

    // Client-originated jumbo flag set with size_hi == 0 (payload <= 65535 bytes)
    let mut small_jumbo = BytesMut::new();
    small_jumbo.put_u16(3); // size_lo = 3
    small_jumbo.put_u16(0x0009);
    small_jumbo.put_u16(0x0007);
    small_jumbo.put_u16(0);
    small_jumbo.put_u8(0x02); // Message, user_index = 2
    small_jumbo.put_u8((OPT_JUMBO_FRAME << 4) | 0x03); // options = 1, msg_num_hi = 3
    small_jumbo.put_u16(0x0004); // msg_num_lo = 4
    small_jumbo.put_u16(0x0000); // size_hi = 0
    small_jumbo.extend_from_slice(&[1, 2, 3]);

    // Incremental partial-read check before completing the 14-byte header + 3-byte payload.
    for split in [11usize, 13, 16] {
        let mut partial = BytesMut::from(&small_jumbo[..split]);
        assert!(
            Fire1Frame::decode_from(&mut partial, DEFAULT_MAX_FIRE1_PAYLOAD)
                .unwrap()
                .is_none()
        );
    }

    let decoded = Fire1Frame::decode_from(&mut small_jumbo, DEFAULT_MAX_FIRE1_PAYLOAD)
        .unwrap()
        .unwrap();
    assert_eq!(decoded.component_id, 0x0009);
    assert_eq!(decoded.command_id, 0x0007);
    assert_eq!(decoded.user_index, 2);
    assert_eq!(decoded.msg_num, 0x0003_0004);
    assert_eq!(decoded.context, None);
    assert_eq!(&decoded.payload[..], &[1, 2, 3]);
    assert!(small_jumbo.is_empty());

    // OPT_JUMBO_CONTEXT alone without jumbo payload
    let ctx_frame = Fire1Frame {
        component_id: 0x0001,
        command_id: 0x001e,
        error_code: 0,
        msg_type: MsgType::Message,
        user_index: 1,
        msg_num: 9,
        context: Some(0x1122_3344),
        payload: Bytes::from_static(&[0x42]),
    };
    let wire = ctx_frame.encode().unwrap();
    assert_eq!(wire.len(), 12 + 4 + 1);
    assert_eq!(wire[9] >> 4, OPT_JUMBO_CONTEXT);
    let mut src = BytesMut::from(wire.as_slice());
    assert_eq!(
        Fire1Frame::decode_from(&mut src, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap(),
        ctx_frame
    );

    // 20-bit msg_num overflow rejected on encode
    let overflow = Fire1Frame {
        msg_num: 0x0010_0000,
        ..Fire1Frame::request(1, 1, 0, vec![])
    };
    assert!(matches!(
        overflow.encode(),
        Err(WireError::MsgNumOverflow(0x0010_0000))
    ));

    // Oversized payload with OPT_JUMBO_CONTEXT must fail immediately before waiting for 4 context bytes.
    let mut oversized_hdr = BytesMut::new();
    oversized_hdr.put_u16(100); // size_lo = 100 > max 64
    oversized_hdr.put_u16(0x0009);
    oversized_hdr.put_u16(0x0007);
    oversized_hdr.put_u16(0);
    oversized_hdr.put_u8(0x00);
    oversized_hdr.put_u8(OPT_JUMBO_CONTEXT << 4);
    oversized_hdr.put_u16(1);
    assert!(matches!(
        Fire1Frame::decode_from(&mut oversized_hdr, 64),
        Err(WireError::FrameTooLarge { len: 100, max: 64 })
    ));
}

#[test]
fn fire1_context64_word_swapped_roundtrip_and_decode_from_alignment() {
    let base_frame = Fire1Frame::request(0x0004, 0x0001, 0x1234, vec![0xDE, 0xAD, 0xBE, 0xEF]);

    // 1. 32-bit context (ctx_hi == 0) emits only OPT_JUMBO_CONTEXT (0x02) + 4 bytes.
    let mut wire_32 = BytesMut::new();
    base_frame
        .encode_into_with_context64(&mut wire_32, DEFAULT_MAX_FIRE1_PAYLOAD, Some(0x1122_3344))
        .expect("encode 32-bit context");
    assert_eq!(wire_32.len(), FIRE1_BASE_HEADER_LEN + 4 + 4);
    assert_eq!(wire_32[9] >> 4, OPT_JUMBO_CONTEXT);
    assert_eq!(&wire_32[12..16], &[0x11, 0x22, 0x33, 0x44]);
    assert_eq!(&wire_32[16..20], &[0xDE, 0xAD, 0xBE, 0xEF]);

    let (decoded_32, ctx_32) =
        Fire1Frame::decode_from_with_context64(&mut wire_32, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap();
    assert_eq!(ctx_32, Some(0x1122_3344));
    assert_eq!(decoded_32.context, Some(0x1122_3344));
    assert_eq!(&decoded_32.payload[..], &[0xDE, 0xAD, 0xBE, 0xEF]);
    assert!(wire_32.is_empty());

    // 2. 64-bit context (ctx_hi != 0) emits OPT_JUMBO_CONTEXT | OPT_JUMBO_CONTEXT_HI (0x0A)
    //    with word-swapped layout: ctx_lo (4B BE) followed by ctx_hi (4B BE).
    let ctx64: u64 = 0x0102_0304_AABB_CCDD;
    let mut wire_64 = BytesMut::new();
    base_frame
        .encode_into_with_context64(&mut wire_64, DEFAULT_MAX_FIRE1_PAYLOAD, Some(ctx64))
        .expect("encode 64-bit context");
    assert_eq!(wire_64.len(), FIRE1_BASE_HEADER_LEN + 8 + 4);
    assert_eq!(wire_64[9] >> 4, OPT_JUMBO_CONTEXT | OPT_JUMBO_CONTEXT_HI);
    assert_eq!(&wire_64[12..16], &[0xAA, 0xBB, 0xCC, 0xDD]); // ctx_lo first
    assert_eq!(&wire_64[16..20], &[0x01, 0x02, 0x03, 0x04]); // ctx_hi second
    assert_eq!(&wire_64[20..24], &[0xDE, 0xAD, 0xBE, 0xEF]); // payload starts at byte 20

    // Partial incremental reads before full 20-byte header + 4-byte payload.
    for split in [11usize, 15, 19, 23] {
        let mut partial = BytesMut::from(&wire_64[..split]);
        assert!(
            Fire1Frame::decode_from_with_context64(&mut partial, DEFAULT_MAX_FIRE1_PAYLOAD)
                .unwrap()
                .is_none()
        );
        assert_eq!(partial.len(), split, "partial read must not consume bytes");
    }

    // Round-trip via decode_from_with_context64.
    let mut src_64 = wire_64.clone();
    let (decoded_64, got_ctx64) =
        Fire1Frame::decode_from_with_context64(&mut src_64, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap();
    assert_eq!(got_ctx64, Some(ctx64));
    assert_eq!(decoded_64.context, Some(0xAABB_CCDD));
    assert_eq!(&decoded_64.payload[..], &[0xDE, 0xAD, 0xBE, 0xEF]);
    assert!(src_64.is_empty());

    // Compatibility check: plain decode_from must still consume ctx_hi so payload stays aligned
    // and trailing bytes (next frame) are untouched!
    let mut two_frames = wire_64.clone();
    let next_frame = Fire1Frame::ping(99);
    next_frame
        .encode_into(&mut two_frames, DEFAULT_MAX_FIRE1_PAYLOAD)
        .unwrap();

    let first = Fire1Frame::decode_from(&mut two_frames, DEFAULT_MAX_FIRE1_PAYLOAD)
        .unwrap()
        .unwrap();
    assert_eq!(first.context, Some(0xAABB_CCDD));
    assert_eq!(&first.payload[..], &[0xDE, 0xAD, 0xBE, 0xEF]);

    let second = Fire1Frame::decode_from(&mut two_frames, DEFAULT_MAX_FIRE1_PAYLOAD)
        .unwrap()
        .unwrap();
    assert_eq!(second, next_frame);
    assert!(two_frames.is_empty());

    // 3. Jumbo payload (> 65535) combined with 64-bit context.
    let jumbo_64 = Fire1Frame {
        component_id: 0x0007,
        command_id: 0x0010,
        error_code: 0,
        msg_type: MsgType::Notification,
        user_index: 1,
        msg_num: 0,
        context: None,
        payload: Bytes::from(vec![0x77u8; 70_000]),
    };
    let wire_j64 = jumbo_64
        .encode_with_context64(Some(0xFEED_FACE_1234_5678))
        .unwrap();
    assert_eq!(wire_j64.len(), FIRE1_BASE_HEADER_LEN + 2 + 8 + 70_000);
    assert_eq!(
        wire_j64[9] >> 4,
        OPT_JUMBO_FRAME | OPT_JUMBO_CONTEXT | OPT_JUMBO_CONTEXT_HI
    );
    let mut src_j64 = BytesMut::from(wire_j64.as_slice());
    let (dec_j64, dec_ctx) =
        Fire1Frame::decode_from_with_context64(&mut src_j64, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap();
    assert_eq!(dec_ctx, Some(0xFEED_FACE_1234_5678));
    assert_eq!(dec_j64.context, Some(0x1234_5678));
    assert_eq!(dec_j64.payload.len(), 70_000);
    assert!(src_j64.is_empty());

    // 4. Explicit None context omits context bytes even if self.context is Some.
    let with_ctx = Fire1Frame {
        context: Some(0xdead_beef),
        ..base_frame
    };
    let wire_none = with_ctx.encode_with_context64(None).unwrap();
    assert_eq!(wire_none.len(), FIRE1_BASE_HEADER_LEN + 4);
    assert_eq!(wire_none[9] >> 4, 0);
    let mut src_none = BytesMut::from(wire_none.as_slice());
    let (dec_none, got_none) =
        Fire1Frame::decode_from_with_context64(&mut src_none, DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .unwrap();
    assert_eq!(got_none, None);
    assert_eq!(dec_none.context, None);
}

#[test]
fn fire1_notification_for_user_and_keepalive_zero() {
    let notif = Fire1Frame::notification_for_user(0x7802, 0x0002, 0x13, vec![1]);
    let wire = notif.encode().unwrap();
    // msg_type=2 (Notification) in upper nibble, masked user_index=3 in lower nibble -> 0x23.
    assert_eq!(wire[8], 0x23);
    let mut src = BytesMut::from(wire.as_slice());
    let decoded = Fire1Frame::decode_from(&mut src, DEFAULT_MAX_FIRE1_PAYLOAD)
        .unwrap()
        .unwrap();
    assert_eq!(decoded.msg_type, MsgType::Notification);
    assert_eq!(decoded.user_index, 3);
    assert!(!decoded.is_keepalive_zero());

    let keepalive = Fire1Frame::keepalive_zero();
    assert!(keepalive.is_keepalive_zero());
    let ka_wire = keepalive.encode().unwrap();
    assert_eq!(ka_wire.as_slice(), &[0u8; 12]);
    let mut ka_src = BytesMut::from(ka_wire.as_slice());
    let ka_dec = Fire1Frame::decode_from(&mut ka_src, DEFAULT_MAX_FIRE1_PAYLOAD)
        .unwrap()
        .unwrap();
    assert!(ka_dec.is_keepalive_zero());
}
