use super::*;

#[test]
fn encodes_big_endian_varints() {
    let cases: &[(u32, &[u8])] = &[
        (0, &[0x00]),
        (15, &[0x0F]),
        (0x7F, &[0x7F]),
        (0x80, &[0x81, 0x00]),
        (0x3FFF, &[0xFF, 0x7F]),
        (0x4000, &[0x81, 0x80, 0x00]),
    ];
    for &(val, expected) in cases {
        let mut buf = Vec::new();
        write_varint(&mut buf, val).expect("write_varint");
        assert_eq!(buf.as_slice(), expected, "varint mismatch for {val}");
        let mut reader = Heat2Reader::new(&buf);
        assert_eq!(reader.read_varint().expect("read_varint"), val);
    }
}

#[test]
fn encodes_strings_below_and_above_15_bytes_with_nul() {
    let mut s = Heat2Struct::new();
    s.insert_string(Tag::from_str_const("KEY"), "");
    s.insert_string(Tag::from_str_const("NAME"), "0123456789abcd");

    let encoded = s.encode_root().expect("encode");
    let mut expected = Vec::new();
    // KEY (0xae5e4000) < NAME (0xba1b6500)
    expected.extend_from_slice(&[0xae, 0x5e, 0x40, 0x11, 0x00]);
    expected.extend_from_slice(&[0xba, 0x1b, 0x65, 0x1F, 0x0F]);
    expected.extend_from_slice(b"0123456789abcd\0");
    assert_eq!(encoded, expected);

    let decoded = Heat2Struct::decode_root(&encoded).expect("decode");
    assert_eq!(decoded, s);
}

#[test]
fn encodes_list_of_strings_with_0x1f_descriptor_and_per_element_varints() {
    let mut s = Heat2Struct::new();
    s.insert_list(
        Tag::from_str_const("STAT"),
        vec![
            Heat2Value::String("100".to_owned()),
            Heat2Value::String("2500".to_owned()),
        ],
    );

    let encoded = s.encode_root().expect("encode");
    let mut expected = Vec::new();
    expected.extend_from_slice(&[0xcf, 0x48, 0x74, 0xA1, 0x02, 0x1F, 0x04]);
    expected.extend_from_slice(b"100\0");
    expected.push(0x05);
    expected.extend_from_slice(b"2500\0");
    assert_eq!(encoded, expected);

    let decoded = Heat2Struct::decode_root(&encoded).expect("decode");
    assert_eq!(decoded, s);
}

#[test]
fn encodes_map_of_strings_reusing_descriptors_across_entries() {
    let mut s = Heat2Struct::new();
    s.insert_map(
        Tag::from_str_const("CONF"),
        vec![
            (
                Heat2Value::String("a".to_owned()),
                Heat2Value::String("1".to_owned()),
            ),
            (
                Heat2Value::String("bb".to_owned()),
                Heat2Value::String("22".to_owned()),
            ),
        ],
    );

    let encoded = s.encode_root().expect("encode");
    let mut expected = Vec::new();
    expected.extend_from_slice(&[
        0x8e, 0xfb, 0xa6, 0xC2, 0x1F, 0x02, b'a', 0x00, 0x1F, 0x02, b'1', 0x00,
    ]);
    expected.extend_from_slice(&[0x03, b'b', b'b', 0x00, 0x03, b'2', b'2', 0x00]);
    assert_eq!(encoded, expected);

    let decoded = Heat2Struct::decode_root(&encoded).expect("decode");
    assert_eq!(decoded, s);
}

#[test]
fn encodes_union_active_struct_and_unset_union() {
    let mut inner = Heat2Struct::new();
    inner.insert_string(Tag::from_str_const("HOST"), "");
    inner.insert_u32(Tag::from_str_const("IP"), 0x7F00_0001);
    inner.insert_u16(Tag::from_str_const("PORT"), 10041);

    let mut root = Heat2Struct::new();
    root.insert_union(
        Tag::from_str_const("ADDR"),
        0,
        Some(Heat2Value::Struct(inner)),
    );
    root.insert_bool(Tag::from_str_const("SECU"), false);
    root.insert_u32(Tag::from_str_const("XDNS"), 0);

    let encoded = root.encode_root().expect("encode");
    assert_eq!(&encoded[0..5], &[0x86, 0x49, 0x32, 0xD0, 0x00]);
    assert_eq!(&encoded[5..9], &[0xda, 0x1b, 0x35, 0x00]);

    let decoded = Heat2Struct::decode_root(&encoded).expect("decode");
    assert_eq!(decoded, root);

    // Unset union (VALU_NONE = 0x7F)
    let mut unset = Heat2Struct::new();
    unset.insert_union(Tag::from_str_const("ADDR"), UNION_ACTIVE_NONE, None);
    let unset_bytes = unset.encode_root().expect("encode unset");
    assert_eq!(unset_bytes, &[0x86, 0x49, 0x32, 0xD0, 0x7F]);
    assert_eq!(
        Heat2Struct::decode_root(&unset_bytes).expect("decode unset"),
        unset
    );
}

#[test]
fn rejects_malformed_truncated_and_excessive_inputs() {
    assert!(matches!(
        Heat2Struct::decode_root(&[0x86, 0x49]),
        Err(Heat2V2Error::Truncated { .. })
    ));
    assert_eq!(
        Heat2Struct::decode_root(&[0x86, 0x49, 0x32, 0xE0]),
        Err(Heat2V2Error::InvalidWireType(0x0E))
    );
    assert!(matches!(
        Heat2Struct::decode_root(&[0x86, 0x49, 0x32, 0x00]),
        Err(Heat2V2Error::Truncated { .. })
    ));
    assert_eq!(
        Heat2Struct::decode_root(&[0xba, 0x1b, 0x65, 0x13, b'a', b'b', b'c']),
        Err(Heat2V2Error::MissingStringNul)
    );
    let mut huge_map = vec![0x8e, 0xfb, 0xa6, 0xCF];
    write_varint(&mut huge_map, 20_000).expect("varint");
    assert!(matches!(
        Heat2Struct::decode_root(&huge_map),
        Err(Heat2V2Error::MaxCollectionExceeded { .. })
    ));
    let mut deep_dims = vec![0xcf, 0x48, 0x74, 0xAF];
    write_varint(&mut deep_dims, 64).expect("varint");
    assert!(matches!(
        Heat2Struct::decode_root(&deep_dims),
        Err(Heat2V2Error::MaxDepthExceeded { .. })
    ));
    let mut bad_union = Heat2Struct::new();
    bad_union.insert_union(Tag::from_str_const("ADDR"), 0, None);
    assert!(matches!(
        bad_union.encode_root(),
        Err(Heat2V2Error::InvalidFieldValue { .. })
    ));
    let mut summary_s = Heat2Struct::new();
    summary_s.insert_string(Tag::from_str_const("NAME"), "secret_value");
    summary_s.insert_u32(Tag::from_str_const("LOC"), 0x656E_5553);
    assert_eq!(
        summary_s.field_summary(),
        vec!["LOC:uint32".to_owned(), "NAME:string".to_owned()]
    );
}
