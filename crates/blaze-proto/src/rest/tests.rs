use super::*;
use crate::heat2::WireType;

#[test]
fn base64_roundtrip_and_validation() {
    for sample in [
        b"".as_slice(),
        b"f",
        b"fo",
        b"foo",
        b"BlazeSDK-14.2\x00\xff",
    ] {
        let encoded = base64::encode(sample);
        let decoded = base64::decode(&encoded).expect("decode valid base64");
        assert_eq!(decoded.as_slice(), sample);
    }
    assert!(matches!(
        base64::decode("abc"),
        Err(RestError::InvalidBase64)
    ));
    assert!(matches!(
        base64::decode("===="),
        Err(RestError::InvalidBase64)
    ));
}

#[test]
fn xml2_json_and_rest_envelope_roundtrip() {
    let tdf = TdfStruct::new()
        .with_str("HOST", "blaze.example.invalid")
        .with_u16("PORT", 10041)
        .with_blob("BLOB", vec![0xde, 0xad, 0xbe, 0xef])
        .with_list(
            "CIDS",
            WireType::Integer,
            vec![TdfValue::int(1), TdfValue::int(4)],
        )
        .with_str_map("CONF", [("env", "prod")])
        .with_union(
            "ADDR",
            0,
            Some(TdfValue::Struct(TdfStruct::new().with_u16("PORT", 42230))),
        )
        .with_object_id("OID", 4, 1, 99);

    let xml = Xml2Encoder::encode("testroot", &tdf);
    let dom = Xml2Decoder::parse(&xml).expect("parse xml2");
    assert_eq!(dom.name, "testroot");
    assert_eq!(dom.child_text("host"), Some("blaze.example.invalid"));
    assert_eq!(dom.child_text("port"), Some("10041"));
    assert_eq!(dom.child_text("oid"), Some("4/1/99"));
    let blob_node = dom.child("blob").expect("blob node");
    assert_eq!(
        blob_node.attrs.get("enc").map(String::as_str),
        Some("base64")
    );
    assert_eq!(
        base64::decode(&blob_node.text).expect("blob b64"),
        vec![0xde, 0xad, 0xbe, 0xef]
    );

    let json_str = JsonEncoder::encode_struct(&tdf);
    let parsed_json: serde_json::Value =
        serde_json::from_str(&json_str).expect("valid json output");
    assert_eq!(parsed_json["HOST"], "blaze.example.invalid");
    assert_eq!(parsed_json["PORT"], 10041);
    assert_eq!(parsed_json["OID"]["id"], 99);

    let raw_http = b"POST /redirector/getServerInstance?env=prod HTTP/1.1\r\n\
        Host: redirector.example.invalid\r\n\
        Content-Type: application/xml; charset=utf-8\r\n\
        X-BLAZE-METHOD: GET\r\n\
        Transfer-Encoding: chunked\r\n\
        \r\n\
        5\r\nhello\r\n\
        0\r\n\r\n";
    let env = RestEnvelope::parse_http_request(raw_http).expect("parse rest envelope");
    assert_eq!(env.method, "POST");
    assert_eq!(env.path, "/redirector/getServerInstance");
    assert_eq!(env.query.get("env").map(String::as_str), Some("prod"));
    assert_eq!(env.content_type, Some(BlazeContentType::Xml));
    assert_eq!(env.blaze_method.as_deref(), Some("GET"));
    assert_eq!(env.body, b"hello");
}
