use super::*;

#[test]
fn tag_packing_matches_verified_constants() {
    assert_eq!(TAG_VALU.packed_u32(), 0xda1b_3500);
    assert_eq!(TAG_VALU.to_wire_bytes(), [0xda, 0x1b, 0x35]);
    assert_eq!(TAG_VALU.to_ascii_string(), "VALU");
    assert_eq!(Tag::from_str_const("AUTH").packed_u32(), 0x875d_2800);
    assert_eq!(Tag::from_str_const("EXTB").packed_u32(), 0x978d_2200);
    assert_eq!(Tag::from_str_const("CNTX").packed_u32(), 0x8eed_3800);
    assert_eq!(Tag::from_str_const("ERRC").packed_u32(), 0x972c_a300);
    assert_eq!(Tag::from_str_const("SKEY").packed_u32(), 0xceb9_7900);

    assert!(matches!(Tag::parse(""), Err(WireError::InvalidTag(_))));
    assert!(matches!(Tag::parse("ABCDE"), Err(WireError::InvalidTag(_))));
    assert!(matches!(Tag::parse("abcd"), Err(WireError::InvalidTag(_))));
}

#[test]
fn varint_golden_vectors_and_extremes() {
    let golden: &[(i64, &[u8])] = &[
        (0, &[0x00]),
        (1, &[0x01]),
        (63, &[0x3f]),
        (64, &[0x80, 0x01]),
        (65, &[0x81, 0x01]),
        (-1, &[0x41]),
        (-63, &[0x7f]),
        (-64, &[0xc0, 0x01]),
        (-65, &[0xc1, 0x01]),
        (i64::MIN, &[0x40]),
    ];
    for &(val, expected) in golden {
        let mut buf = Vec::new();
        encode_varint(&mut buf, val);
        assert_eq!(buf.as_slice(), expected, "encode {val}");
        let mut pos = 0;
        assert_eq!(decode_varint(&buf, &mut pos).unwrap(), val);
        assert_eq!(pos, buf.len());
    }
    // Legacy 10-byte signed-magnitude encoding of i64::MIN must still decode cleanly.
    let legacy_i64_min = [0xc0u8, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x02];
    let mut pos = 0;
    assert_eq!(decode_varint(&legacy_i64_min, &mut pos).unwrap(), i64::MIN);
    assert_eq!(pos, legacy_i64_min.len());
    for val in [
        i64::from(i32::MAX),
        i64::from(i32::MIN),
        i64::from(u32::MAX),
        i64::MAX,
        i64::MIN,
        10_041,
    ] {
        let mut buf = Vec::new();
        encode_varint(&mut buf, val);
        let mut pos = 0;
        assert_eq!(decode_varint(&buf, &mut pos).unwrap(), val);
        assert_eq!(pos, buf.len());
    }
}

#[test]
fn cmp_tdf_string_ci_matches_signed_nul_terminated_order() {
    assert_eq!(cmp_tdf_string_ci("Alpha", "alpha"), Ordering::Equal);
    assert_eq!(cmp_tdf_string_ci("ping", "pingPeriod"), Ordering::Less);
    assert_eq!(cmp_tdf_string_ci("a", "ab"), Ordering::Less);
    assert_eq!(cmp_tdf_string_ci("a", "a\0"), Ordering::Equal);
    // Signed i8 comparison against trailing NUL (0i8 > -62i8 for 0xC2 in U+0080).
    assert_eq!(cmp_tdf_string_ci("a", "a\u{80}"), Ordering::Greater);
    assert_eq!(cmp_tdf_string_ci("a\u{80}", "a"), Ordering::Less);
}

#[test]
fn heat2_roundtrip_fluent_builder_and_time_value_wire_type() {
    let inner = TdfStruct::new()
        .with_str("MAPN", "level_alpha")
        .with_str("MODE", "mode_default")
        .with_u32("RNDS", 2);

    let root = TdfStruct::new()
        .with_i64("INTV", -123_456_789)
        .with_i64("ZERO", 0)
        .with_str("STR", "HELLO")
        .with_blob("BLOB", vec![0xde, 0xad, 0xbe, 0xef])
        .with_time_us("TIME", 1_700_000_000_000_000)
        .with_float("FLTV", 1.5)
        .with_object_id("OID", 0x0004, 1, 42)
        .with_list("LIST", WireType::Struct, vec![TdfValue::Struct(inner)])
        .with_str_map(
            "MAP",
            [("ZebraKey", "1"), ("alphaKey", "2"), ("BetaKey", "3")],
        )
        .with_union("UNON", 2, Some(TdfValue::int(99)))
        .with("UEMP", TdfValue::unset_union());

    let bytes = encode_tdf_root(&root).expect("encode");

    // Verify TIME serialized with WireType::Integer (0) on the wire.
    let time_tag = Tag::from_str_const("TIME").to_wire_bytes();
    let time_hdr = [
        time_tag[0],
        time_tag[1],
        time_tag[2],
        WireType::Integer as u8,
    ];
    assert!(
        bytes.windows(4).any(|w| w == time_hdr),
        "TimeValue must serialize with WireType::Integer (0)"
    );

    let decoded = decode_tdf_root(&bytes).expect("decode");
    assert_eq!(decoded.get_i64("INTV"), Some(-123_456_789));
    assert_eq!(decoded.get_i64("ZERO"), Some(0));
    assert_eq!(decoded.get_str("STR"), Some("HELLO"));
    assert_eq!(
        decoded.get_blob("BLOB"),
        Some(&[0xde, 0xad, 0xbe, 0xef][..])
    );
    assert_eq!(decoded.get_i64("TIME"), Some(1_700_000_000_000_000));
    assert_eq!(decoded.get_object_id("OID"), Some((0x0004, 1, 42)));
    assert_eq!(decoded.get_list("LIST").map(|l| l.len()), Some(1));

    // Verify case-insensitive wire key ordering in MAP: alphaKey < BetaKey < ZebraKey.
    let keys: Vec<&str> = decoded
        .get_map("MAP")
        .expect("MAP")
        .iter()
        .map(|(k, _)| k.as_str().unwrap())
        .collect();
    assert_eq!(keys, vec!["alphaKey", "BetaKey", "ZebraKey"]);
}

#[test]
fn hnet_union_list_lossless_roundtrip_all_five_variants_and_unset() {
    let xbox_client = TdfValue::union_struct(
        0,
        TdfStruct::new()
            .with_blob("XDDR", vec![0xaa, 0xbb])
            .with_u64("XUID", 12345),
    );
    let xbox_server = TdfValue::union_struct(
        1,
        TdfStruct::new()
            .with_u16("PORT", 3074)
            .with_str("SITE", "local")
            .with_u32("SVID", 1),
    );
    let ip_pair = TdfValue::union_struct(
        2,
        TdfStruct::new()
            .with_struct(
                "EXIP",
                TdfStruct::new()
                    .with_u32("IP", 0x0a00_0001)
                    .with_u16("PORT", 25200),
            )
            .with_struct(
                "INIP",
                TdfStruct::new()
                    .with_u32("IP", 0x0a00_0001)
                    .with_u16("PORT", 25200),
            ),
    );
    let ip_only = TdfValue::union_struct(
        3,
        TdfStruct::new()
            .with_u32("IP", 0x0a00_0002)
            .with_u16("PORT", 3659),
    );
    let hostname = TdfValue::union_struct(
        4,
        TdfStruct::new()
            .with_str("NAME", "host.local")
            .with_u16("PORT", 25200),
    );
    let unset = TdfValue::unset_union();

    let hnet = TdfValue::list(
        WireType::Struct,
        vec![xbox_client, xbox_server, ip_pair, ip_only, hostname, unset],
    );
    let root = TdfStruct::new()
        .with("HNET", hnet.clone())
        .with_str("TAIL", "aligned");

    let bytes = encode_tdf_root(&root).expect("encode HNET");
    // Ensure no TAG_VALU + WIRE_STRUCT appears inside HNET.
    assert!(!bytes.windows(4).any(|w| w == [0xda, 0x1b, 0x35, 0x03]));

    let decoded = decode_tdf_root(&bytes).expect("decode HNET");
    assert_eq!(decoded.get("HNET"), Some(&hnet));
    assert_eq!(decoded.get_str("TAIL"), Some("aligned"));
}

#[test]
fn variable_tdf_and_map_of_list_quirks_roundtrip() {
    let inner_var = TdfStruct::new()
        .with_str("NAME", "rule_x")
        .with_i64("VAL", 7);

    let root = TdfStruct::new()
        .with(
            "VFLD",
            TdfValue::VariableTdf {
                present: true,
                tdf_id: 0x1234_5678,
                value: Some(inner_var.clone()),
            },
        )
        .with(
            "CVAR",
            TdfValue::Map {
                key_type: WireType::String,
                val_type: WireType::VariableTdf,
                entries: vec![
                    (
                        TdfValue::string("ruleA"),
                        TdfValue::VariableTdf {
                            present: true,
                            tdf_id: 0x00ab_cdef,
                            value: Some(inner_var),
                        },
                    ),
                    (
                        TdfValue::string("ruleB"),
                        TdfValue::VariableTdf {
                            present: false,
                            tdf_id: 0,
                            value: None,
                        },
                    ),
                ],
            },
        )
        .with_str("TAIL", "ok");

    let bytes = encode_tdf_root(&root).expect("encode");
    let decoded = decode_tdf_root(&bytes).expect("decode");
    assert_eq!(decoded.get_str("TAIL"), Some("ok"));
    assert_eq!(decoded.get_map("CVAR").map(|m| m.len()), Some(2));
    let (tdf_id, s) = decoded.get_var_tdf("VFLD").expect("VFLD");
    assert_eq!(tdf_id, 0x1234_5678);
    assert_eq!(s.get_str("NAME"), Some("rule_x"));
    assert_eq!(s.get_i64("VAL"), Some(7));

    // Synthesize Blaze 14 Map<String, List<Int>> encoded with val_type = Struct (3) quirk.
    let mut wire = BytesMut::new();
    write_header(&mut wire, Tag::from_str_const("RRST"), WireType::Map);
    wire.put_u8(WireType::String as u8);
    wire.put_u8(WireType::Struct as u8);
    write_varint(&mut wire, 1);
    encode_value_body(
        &mut wire,
        &TdfValue::string("role_a"),
        1,
        false,
        None,
        Heat2EncodeOptions::blaze_14_2(),
    )
    .unwrap();
    encode_value_body(
        &mut wire,
        &TdfValue::list(WireType::Integer, vec![TdfValue::int(1_000_001)]),
        1,
        false,
        None,
        Heat2EncodeOptions::blaze_14_2(),
    )
    .unwrap();
    write_header(&mut wire, Tag::from_str_const("VOIP"), WireType::Integer);
    write_varint(&mut wire, 0);

    let decoded_rrst = decode_tdf_root(&wire).expect("decode RRST quirk");
    assert_eq!(decoded_rrst.get_i64("VOIP"), Some(0));
    let rrst = decoded_rrst.get_map("RRST").expect("RRST");
    assert_eq!(rrst.len(), 1);
    assert_eq!(
        rrst[0].1,
        TdfValue::list(WireType::Integer, vec![TdfValue::int(1_000_001)])
    );
}

#[test]
fn blaze_3_15_options_omit_empty_collections_and_reject_malformed() {
    let s = TdfStruct::new()
        .with_u32("GID", 42)
        .with_list("EMPT", WireType::Integer, Vec::new())
        .with_str_map("EMAP", Vec::<(String, String)>::new());

    let v3 = encode_tdf_root_with_options(&s, Heat2EncodeOptions::blaze_3_15()).unwrap();
    let d3 = decode_tdf_root(&v3).unwrap();
    assert_eq!(d3.get_u32("GID"), Some(42));
    assert!(d3.get("EMPT").is_none());
    assert!(d3.get("EMAP").is_none());

    let v14 = encode_tdf_root_with_options(&s, Heat2EncodeOptions::blaze_14_2()).unwrap();
    let d14 = decode_tdf_root(&v14).unwrap();
    assert_eq!(d14.get_list("EMPT").map(|l| l.len()), Some(0));
    assert_eq!(d14.get_map("EMAP").map(|m| m.len()), Some(0));

    // Unknown wire type 0x1E
    let bad_type = [0xda, 0x1b, 0x35, 0x1e, 0x00];
    assert!(matches!(
        decode_tdf_root(&bad_type),
        Err(WireError::InvalidWireType(0x1e))
    ));
    assert!(diagnose_decode_error(&bad_type).contains("invalid Heat2 wire type: 30"));

    // Deep nesting limit
    let deep: Vec<u8> = [0xda, 0x1b, 0x35, 0x03].repeat(40);
    assert!(matches!(
        decode_tdf_root(&deep),
        Err(WireError::NestingTooDeep(_))
    ));
}

#[test]
fn unsigned_64bit_varints_neg_zero_and_exact_scalar_widths() {
    // 0x40 (negative zero) decodes to i64::MIN matching EA Heat2Decoder
    let mut pos = 0;
    assert_eq!(decode_varint(&[0x40], &mut pos).unwrap(), i64::MIN);
    assert_eq!(pos, 1);

    // Unsigned 64-bit values >= 2^63 encoded without sign bit must decode cleanly
    for u in [0x8000_0000_0000_0000u64, 0x8000_0000_0000_0001u64, u64::MAX] {
        let mut buf = Vec::new();
        encode_varint_u64(&mut buf, u);
        assert_eq!(buf[0] & 0x40, 0, "unsigned varint must not set sign bit");
        let mut p = 0;
        let decoded = decode_varint(&buf, &mut p).unwrap();
        assert_eq!(decoded as u64, u);
        assert_eq!(p, buf.len());
    }

    // Exact signed scalar widths including int8 tri-state default (-1)
    let s = TdfStruct::new()
        .with_i8("GOPT", -1)
        .with_i8("TPOT", 1)
        .with_i16("I16V", -32_000)
        .with_i32("I32V", -2_000_000_000)
        .with_u16_list("U16L", [1u16, 65_535])
        .with_u32_list("U32L", [10u32, u32::MAX])
        .with_i64_struct_map("IMAP", [(1001i64, TdfStruct::new().with_u32("VAL", 7))])
        .with_u32_struct_map("UMAP", [(5u32, TdfStruct::new().with_str("NAM", "ok"))])
        .with_var_tdf(
            "VOPT",
            0x1122_3344,
            Some(TdfStruct::new().with_u8("FLAG", 1)),
        )
        .with_var_tdf("VNIL", 0x1122_3344, None);

    let wire = encode_tdf_root(&s).unwrap();
    let d = decode_tdf_root(&wire).unwrap();
    assert_eq!(d.get_i8("GOPT"), Some(-1));
    assert_eq!(d.get_i8("TPOT"), Some(1));
    assert_eq!(d.get_i16("I16V"), Some(-32_000));
    assert_eq!(d.get_i32("I32V"), Some(-2_000_000_000));
    assert_eq!(d.get_i64_list("U16L"), vec![1, 65_535]);
    assert_eq!(d.get_i64_list("U32L"), vec![10, i64::from(u32::MAX)]);
    assert_eq!(d.get_map("IMAP").map(|m| m.len()), Some(1));
    assert_eq!(d.get_map("UMAP").map(|m| m.len()), Some(1));
    assert_eq!(
        d.get_var_tdf("VOPT")
            .map(|(id, st)| (id, st.get_u8("FLAG"))),
        Some((0x1122_3344, Some(1)))
    );
    assert!(d.get_var_tdf("VNIL").is_none());
}

#[test]
fn string_max_len_validation_truncation_and_composite_markers() {
    // Empty string encodes on wire as 0x01 0x00 (length includes trailing NUL)
    let empty = TdfStruct::new().with_str("STR", "");
    let wire = encode_tdf_root(&empty).unwrap();
    let tag = Tag::from_str_const("STR").to_wire_bytes();
    assert_eq!(
        &wire[..],
        &[tag[0], tag[1], tag[2], WireType::String as u8, 0x01, 0x00]
    );
    assert_eq!(decode_tdf_root(&wire).unwrap().get_str("STR"), Some(""));

    // Per-field max_len enforcement & interior NUL rejection
    assert!(validate_heat2_string("12345678901234567890123456789012", 32).is_ok());
    assert!(matches!(
        validate_heat2_string("123456789012345678901234567890123", 32),
        Err(WireError::StringTooLong { len: 33, max: 32 })
    ));
    assert!(matches!(
        validate_heat2_string("abc\0def", 32),
        Err(WireError::InvalidString(7))
    ));
    assert_eq!(truncate_utf8_bytes("abc\0def", 32), "abc");
    // Multi-byte UTF-8 boundary truncation (3-byte char '€')
    assert_eq!(truncate_utf8_bytes("a€b", 3), "a");
    assert_eq!(truncate_utf8_bytes("a€b", 4), "a€");

    let capped = TdfStruct::new()
        .with_str_capped("GEN", "abcdefghijklmnopqrstuvwxyz0123456789", 32)
        .try_with_str_max("SUBJ", "short", 32)
        .unwrap();
    assert_eq!(capped.get_str("GEN").unwrap().len(), 32);
    assert!(
        TdfStruct::new()
            .try_with_str_max("SUBJ", "x".repeat(33), 32)
            .is_err()
    );

    // Optional 0x02 prefix on nested STRUCT + optional 0x01 stub flag on empty and non-empty STRUCT LIST
    let mut raw = BytesMut::new();
    // Nested struct with leading 0x02 marker
    write_header(&mut raw, Tag::from_str_const("NEST"), WireType::Struct);
    raw.put_u8(0x02);
    write_header(&mut raw, Tag::from_str_const("VAL"), WireType::Integer);
    write_varint(&mut raw, 42);
    raw.put_u8(0x00);
    // Empty struct list with optional 0x01 stub byte
    write_header(&mut raw, Tag::from_str_const("ELST"), WireType::List);
    raw.put_u8(WireType::Struct as u8);
    write_varint(&mut raw, 0);
    raw.put_u8(0x01);
    // Non-empty 2-element struct list with leading 0x01 stub byte
    write_header(&mut raw, Tag::from_str_const("SLST"), WireType::List);
    raw.put_u8(WireType::Struct as u8);
    write_varint(&mut raw, 2);
    raw.put_u8(0x01);
    write_header(&mut raw, Tag::from_str_const("ID"), WireType::Integer);
    write_varint(&mut raw, 1);
    raw.put_u8(0x00);
    write_header(&mut raw, Tag::from_str_const("ID"), WireType::Integer);
    write_varint(&mut raw, 2);
    raw.put_u8(0x00);
    // Trailing scalar field proving stream stayed perfectly aligned
    write_header(&mut raw, Tag::from_str_const("TAIL"), WireType::Integer);
    write_varint(&mut raw, 99);

    let decoded = decode_tdf_root(&raw).expect("decode 0x02 and 0x01 markers");
    assert_eq!(
        decoded.get_struct("NEST").and_then(|n| n.get_i64("VAL")),
        Some(42)
    );
    assert_eq!(decoded.get_list("ELST").map(|l| l.len()), Some(0));
    let slst = decoded.get_list("SLST").expect("SLST");
    assert_eq!(slst.len(), 2);
    assert_eq!(slst[0].as_struct().and_then(|s| s.get_i64("ID")), Some(1));
    assert_eq!(slst[1].as_struct().and_then(|s| s.get_i64("ID")), Some(2));
    assert_eq!(decoded.get_i64("TAIL"), Some(99));
}

#[test]
fn tdf_struct_macro_and_into_value_conversions() {
    let nested = crate::tdf_struct! {
        "PORT" => 10041u16,
        "HOST" => "blaze.example.invalid",
    };
    let present_opt: Option<u32> = Some(77);
    let absent_opt: Option<&str> = None;

    let built = crate::tdf_struct! {
        "FLAG" => true,
        "ID"   => 42i64,
        "NAME" => capped("abcdef", 4),
        "NEST" => nested.clone(),
        "OPT1" =>? present_opt,
        "OPT2" =>? absent_opt,
    };

    assert_eq!(built.get_bool("FLAG"), Some(true));
    assert_eq!(built.get_i64("ID"), Some(42));
    assert_eq!(built.get_str("NAME"), Some("abcd"));
    assert_eq!(built.get_struct("NEST"), Some(&nested));
    assert_eq!(built.get_u32("OPT1"), Some(77));
    assert!(built.get("OPT2").is_none());

    let empty = crate::tdf_struct! {};
    assert!(empty.is_empty());
}

#[test]
fn rejects_huge_collection_preallocation_and_nested_backtracking_fast() {
    // 1. 9-byte map claiming 65,536 entries must fail immediately without preallocating 4 MiB.
    let mut huge_map = BytesMut::new();
    write_header(&mut huge_map, Tag::from_str_const("HUGE"), WireType::Map);
    huge_map.put_u8(WireType::Integer as u8);
    huge_map.put_u8(WireType::Struct as u8);
    write_varint(&mut huge_map, MAX_HEAT2_COLLECTION as i64);
    assert!(matches!(
        decode_tdf_root(&huge_map),
        Err(WireError::UnexpectedEof(_))
    ));

    // 2. Deeply nested truncated List<Struct>[1] + VariableTdf backtracking attack must terminate
    //    well within milliseconds rather than blowing up exponentially.
    let mut nested = BytesMut::new();
    for _ in 0..10 {
        write_header(&mut nested, Tag::from_str_const("AAAA"), WireType::List);
        nested.put_u8(WireType::Struct as u8);
        write_varint(&mut nested, 1);
    }
    write_header(&mut nested, Tag::from_str_const("LEAF"), WireType::Map);
    nested.put_u8(WireType::Integer as u8);
    nested.put_u8(WireType::Struct as u8);
    write_varint(&mut nested, MAX_HEAT2_COLLECTION as i64);

    let start = std::time::Instant::now();
    assert!(decode_tdf_root(&nested).is_err());
    assert!(
        start.elapsed() < std::time::Duration::from_millis(100),
        "nested backtracking took too long: {:?}",
        start.elapsed()
    );
}
