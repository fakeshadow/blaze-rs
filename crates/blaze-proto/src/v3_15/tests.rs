use super::*;

#[test]
fn encode_decode_tdf_roundtrip_and_empty() {
    assert_eq!(decode_tdf(&[]).unwrap(), TdfStruct::new());
    let s = TdfStruct::new()
        .with_str("NAME", "example-title")
        .with_i64("VER", 2018);
    let wire = encode_tdf(&s);
    let decoded = decode_tdf(&wire).unwrap();
    assert_eq!(decoded.get_str("NAME"), Some("example-title"));
    assert_eq!(decoded.get_int("VER"), Some(2018));
}
