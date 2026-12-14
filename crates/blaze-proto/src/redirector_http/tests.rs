use super::*;

#[test]
fn parses_xml_json_and_heat2_server_instance_requests() {
    let xml = br#"<serverinstancerequest><name>example-title-ps3</name><platform>ps3</platform><environment>prod</environment><clientversion>1.00</clientversion></serverinstancerequest>"#;
    let req = parse_server_instance_request(RedirectorWireFormat::Xml, xml);
    assert!(matches!(
        req.service_name,
        Some(Cow::Borrowed("example-title-ps3"))
    ));
    assert!(matches!(req.platform, Some(Cow::Borrowed("ps3"))));
    assert_eq!(req.environment.as_deref(), Some("prod"));
    assert_eq!(req.client_version.as_deref(), Some("1.00"));

    let json = br#"{"serverInstanceRequest":{"name":"example-title-ps3","platform":"ps3","environment":"prod","clientName":"ClientA","blazeSDKVersion":"14.2.1","firstPartyId":{"ps3":{"npId":"x"}}}}"#;
    let req_json = parse_server_instance_request(RedirectorWireFormat::Json, json);
    assert!(matches!(
        req_json.service_name,
        Some(Cow::Borrowed("example-title-ps3"))
    ));
    assert!(matches!(
        req_json.client_name,
        Some(Cow::Borrowed("ClientA"))
    ));
    assert_eq!(req_json.blaze_sdk_version.as_deref(), Some("14.2.1"));
    assert!(req_json.first_party_id_present);

    // JSON escapes & surrogate pairs decode cleanly via Cow::Owned, while malformed JSON fails closed.
    let json_escaped = br#"{"serverInstanceRequest":{"name":"esc\"title\u002d1","connectionProfile":"p\uD83D\uDE00"}}"#;
    let req_esc = parse_server_instance_request(RedirectorWireFormat::Json, json_escaped);
    assert_eq!(req_esc.service_name.as_deref(), Some("esc\"title-1"));
    assert_eq!(req_esc.profile.as_deref(), Some("p\u{1F600}"));
    assert_eq!(
        parse_server_instance_request(RedirectorWireFormat::Json, b"{bad"),
        ParsedServerInstanceRequest::default()
    );

    // Accept: */* must not override explicit Content-Type.
    assert_eq!(
        RedirectorWireFormat::negotiate(Some("*/*"), Some("application/json")),
        RedirectorWireFormat::Json
    );
    assert_eq!(
        RedirectorWireFormat::negotiate(Some("*/*"), Some("application/heat")),
        RedirectorWireFormat::Heat2
    );
    assert_eq!(
        RedirectorWireFormat::negotiate(Some("application/xml"), Some("application/json")),
        RedirectorWireFormat::Xml
    );

    // XML opening tags with attributes still extract cleanly.
    let xml_attr =
        br#"<serverinstancerequest><name type="str">attr-title</name></serverinstancerequest>"#;
    let req_attr = parse_server_instance_request(RedirectorWireFormat::Xml, xml_attr);
    assert!(matches!(
        req_attr.service_name,
        Some(Cow::Borrowed("attr-title"))
    ));

    let tdf = TdfStruct::new()
        .with_str("NAME", "example-title-ps3")
        .with_str("PLAT", "PS3")
        .with_str("ENV", "prod")
        .with_blob("FPID", vec![1, 2, 3]);
    let wire = crate::heat2::encode_tdf_root(&tdf).unwrap();
    let req_heat = parse_server_instance_request(RedirectorWireFormat::Heat2, &wire);
    assert!(matches!(
        req_heat.service_name,
        Some(Cow::Borrowed("example-title-ps3"))
    ));
    assert!(matches!(req_heat.platform, Some(Cow::Borrowed("PS3"))));
    assert!(req_heat.first_party_id_present);
}

#[test]
fn encodes_xml_and_json_server_instance_info() {
    let xml = encode_server_instance_info_xml("127.0.0.1", Ipv4Addr::LOCALHOST, 10041, false);
    assert!(xml.contains("<serverinstanceinfo>"));
    assert!(xml.contains("<ip>2130706433</ip>"));
    assert!(xml.contains("<port>10041</port>"));
    assert!(xml.contains("<secure>0</secure>"));

    let json = encode_server_instance_info_json("127.0.0.1", Ipv4Addr::LOCALHOST, 10041, true);
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["address"]["ipAddress"]["port"].as_u64(), Some(10041));
    assert_eq!(parsed["secure"].as_bool(), Some(true));

    let certs = vec![b"DER-CERT-1".to_vec(), b"DER-CERT-2".to_vec()];
    let xml_full = encode_server_instance_info_xml_full(
        "blaze14.example.invalid",
        Ipv4Addr::new(192, 0, 2, 20),
        10071,
        true,
        0x0808_0808,
        &certs,
    );
    assert!(xml_full.contains("<defaultdnsaddress>134744072</defaultdnsaddress>"));
    assert!(xml_full.contains("<member enc=\"base64\" count=\"10\">REVSLUNFUlQtMQ==</member>"));
    assert!(xml_full.contains("<member enc=\"base64\" count=\"10\">REVSLUNFUlQtMg==</member>"));

    let json_full = encode_server_instance_info_json_full(
        "blaze14.example.invalid",
        Ipv4Addr::new(192, 0, 2, 20),
        10071,
        true,
        0x0808_0808,
        &certs,
    );
    let parsed_full: serde_json::Value = serde_json::from_str(&json_full).unwrap();
    assert_eq!(parsed_full["defaultDnsAddress"].as_u64(), Some(0x0808_0808));
    assert_eq!(
        parsed_full["certificateList"],
        serde_json::json!(["REVSLUNFUlQtMQ==", "REVSLUNFUlQtMg=="])
    );
}
