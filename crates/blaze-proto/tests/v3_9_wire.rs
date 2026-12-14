use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use blaze_proto::heat2::{
    Heat2EncodeOptions, Tag, TdfStruct, TdfValue, decode_tdf_root, encode_tdf_root_with_options,
};
use blaze_proto::{v3_9, v3_15};

fn assert_strictly_ascending_wire_tags(bytes: &[u8]) {
    let decoded = decode_tdf_root(bytes).expect("Heat2 payload must decode");
    let reencoded =
        encode_tdf_root_with_options(&decoded, Heat2EncodeOptions::blaze_3_9()).expect("re-encode");
    let decoded_again = decode_tdf_root(&reencoded).expect("re-decode");
    assert_eq!(decoded.len(), decoded_again.len());
    let mut prev: Option<Tag> = None;
    for (&tag, _) in decoded.iter() {
        if let Some(p) = prev {
            assert!(
                p < tag,
                "tags out of ascending order: {} >= {}",
                p.decode_ascii(),
                tag.decode_ascii()
            );
        }
        prev = Some(tag);
    }
}

#[test]
fn v3_9_components_errors_and_tdf_roundtrip() {
    assert_eq!(v3_9::component::CLUBS, 0x000B);
    assert_eq!(v3_9::ALL_NOTIFICATIONS.len(), 55);
    assert_eq!(
        v3_9::notification_tdf_name(v3_9::component::MESSAGING, v3_9::messaging::NOTIF_MESSAGE),
        Some("Blaze::Messaging::ServerMessage")
    );
    assert_eq!(v3_9::error::expand_sdk_error(0x0004, 0x0002), 0x0002_0004);
    assert_eq!(
        v3_9::error::expand_sdk_error(0x0004, v3_9::error::BLAZE_ERR_SYSTEM),
        0x4001_0000
    );
    assert_eq!(v3_9::decode_tdf(&[]).unwrap(), TdfStruct::new());

    let s = TdfStruct::new()
        .with_str("NAME", "demo")
        .with_u32("VER", 39);
    let wire = v3_9::encode_tdf(&s);
    assert_strictly_ascending_wire_tags(&wire);
    assert_eq!(v3_9::decode_tdf(&wire).unwrap().get_u32("VER"), Some(39));
}

#[test]
fn v3_9_stats_6_field_leaderboard_row_and_requests() {
    // 6-field Blaze 3.9 LeaderboardStatValuesRow (no RWFG/RWOT/RWST).
    let row = v3_9::stats::LeaderboardStatValuesRow {
        entity_name: "AgentZero".to_owned(),
        entity_id: 1001,
        rank: 1,
        ranked_stat: "9500".to_owned(),
        other_stats: vec!["42".to_owned(), "7".to_owned()],
        user_info_attribute: 0x0001_0002,
    };
    let row_tdf = row.encode_tdf();
    assert_eq!(row_tdf.len(), 6);
    assert!(row_tdf.get("RWFG").is_none());
    assert!(row_tdf.get("RWOT").is_none());
    assert!(row_tdf.get("RWST").is_none());
    let row_wire = v3_9::encode_tdf(&row_tdf);
    assert_strictly_ascending_wire_tags(&row_wire);
    assert_eq!(
        v3_9::stats::LeaderboardStatValuesRow::parse(&decode_tdf_root(&row_wire).unwrap()),
        row
    );

    // Contrast with v3_15 9-field LeaderboardStatValuesRow.
    let row_315 = v3_15::stats::LeaderboardStatValuesRow::default().encode_tdf();
    assert_eq!(row_315.len(), 9);
    assert!(row_315.contains("RWFG"));
    assert!(row_315.contains("RWOT"));
    assert!(row_315.contains("RWST"));

    let lb_vals = v3_9::stats::build_leaderboard_stat_values(std::slice::from_ref(&row));
    let lb_wire = v3_9::encode_tdf(&lb_vals);
    assert_strictly_ascending_wire_tags(&lb_wire);

    // 6-field StatGroupResponse (DESC, ETYP, KSUM, META, NAME, STAT — no CNAM).
    let sg_req = v3_9::stats::GetStatGroupRequest {
        name: "career_stats".to_owned(),
    };
    let sg_req_wire = v3_9::encode_tdf(&sg_req.encode_tdf());
    assert_eq!(
        v3_9::stats::GetStatGroupRequest::parse(&decode_tdf_root(&sg_req_wire).unwrap()),
        sg_req
    );

    let sg_resp = v3_9::stats::StatGroupResponse {
        description: "Career stats".to_owned(),
        entity_type: (v3_9::component::USER_SESSIONS, 1),
        key_scope_map: BTreeMap::from([("mode".to_owned(), 1)]),
        metadata: "meta".to_owned(),
        name: "career_stats".to_owned(),
        stat_descs: vec![v3_9::stats::StatDescSummary {
            category: "overall".to_owned(),
            default_value: "0".to_owned(),
            derived: false,
            format: "%d".to_owned(),
            kind: "int".to_owned(),
            long_desc: "Total Score".to_owned(),
            metadata: String::new(),
            name: "score".to_owned(),
            short_desc: "Score".to_owned(),
            stat_type: 0,
        }],
    };
    let sg_tdf = sg_resp.encode_tdf();
    assert_eq!(sg_tdf.len(), 6);
    assert!(sg_tdf.get("CNAM").is_none());
    let sg_wire = v3_9::encode_tdf(&sg_tdf);
    assert_strictly_ascending_wire_tags(&sg_wire);
    assert_eq!(
        v3_9::stats::StatGroupResponse::parse(&decode_tdf_root(&sg_wire).unwrap()),
        sg_resp
    );

    // KeyScopes / KeyScopeItem.
    let key_scopes = v3_9::stats::KeyScopes {
        key_scopes: BTreeMap::from([(
            "map".to_owned(),
            v3_9::stats::KeyScopeItem {
                aggregate_key_value: -1,
                enable_aggregation: true,
                key_scope_values: BTreeMap::from([(1, 1), (2, 2)]),
            },
        )]),
    };
    let ks_wire = v3_9::encode_tdf(&key_scopes.encode_tdf());
    assert_strictly_ascending_wire_tags(&ks_wire);
    assert_eq!(
        v3_9::stats::KeyScopes::parse(&decode_tdf_root(&ks_wire).unwrap()),
        key_scopes
    );

    // GetStatsByGroupRequest, LeaderboardStatsRequest, CenteredLeaderboardStatsRequest.
    let by_group = v3_9::stats::GetStatsByGroupRequest {
        aggr_flags: 1,
        entity_ids: vec![1001, 1002],
        key_scope_name_value_map: BTreeMap::from([("map".to_owned(), 2)]),
        group_name: "career_stats".to_owned(),
        period_ctr: 1,
        period_offset: 0,
        period_id: 0,
        period_type: 0,
        time: 0,
        view_id: 7,
    };
    let bg_wire = v3_9::encode_tdf(&by_group.encode_tdf());
    assert_strictly_ascending_wire_tags(&bg_wire);
    assert_eq!(
        v3_9::stats::GetStatsByGroupRequest::parse(&decode_tdf_root(&bg_wire).unwrap()),
        by_group
    );

    let lb_req = v3_9::stats::LeaderboardStatsRequest {
        count: 25,
        key_scope_name_value_map: BTreeMap::from([("map".to_owned(), 1)]),
        board_id: 10,
        board_name: "top_agents".to_owned(),
        period_offset: 0,
        rank_start: 1,
        time: 0,
        user_set_id: (v3_9::component::USER_SESSIONS, 1, 1001),
    };
    let lbr_wire = v3_9::encode_tdf(&lb_req.encode_tdf());
    assert_strictly_ascending_wire_tags(&lbr_wire);
    assert_eq!(
        v3_9::stats::LeaderboardStatsRequest::parse(&decode_tdf_root(&lbr_wire).unwrap()),
        lb_req
    );

    let centered_req = v3_9::stats::CenteredLeaderboardStatsRequest {
        center: 1001,
        count: 10,
        key_scope_name_value_map: BTreeMap::from([("map".to_owned(), 1)]),
        board_id: 10,
        board_name: "top_agents".to_owned(),
        period_offset: 0,
        show_at_bottom_if_not_found: true,
        time: 0,
        user_set_id: (0, 0, 0),
    };
    let cr_wire = v3_9::encode_tdf(&centered_req.encode_tdf());
    assert_strictly_ascending_wire_tags(&cr_wire);
    assert_eq!(
        v3_9::stats::CenteredLeaderboardStatsRequest::parse(&decode_tdf_root(&cr_wire).unwrap()),
        centered_req
    );
}

#[test]
fn v3_9_preauth_seconds_suffix_empty_qos_and_console_login_session() {
    let params = v3_9::util::PreAuthParams {
        component_ids: vec![
            v3_9::component::AUTHENTICATION,
            v3_9::component::GAME_MANAGER,
            v3_9::component::STATS,
            v3_9::component::UTIL,
            v3_9::component::CLUBS,
            v3_9::component::MESSAGING,
            v3_9::component::USER_SESSIONS,
        ],
        ping_period_ms: 20_000,
        asrc: "100001".to_owned(),
        instance_name: "blaze39-core".to_owned(),
        nasp: "ps3".to_owned(),
        platform: "ps3".to_owned(),
        server_version: "Blaze 3.9".to_owned(),
        anonymous: false,
        minor_version: 0,
        qos: None,
    };

    // Default v3_9 PreAuthResponse formats CONF["pingPeriod"] as "<secs>s".
    let pre = v3_9::util::build_pre_auth_response(&params);
    let conf = pre.get_struct("CONF").unwrap().get_str_map("CONF");
    assert_eq!(conf.get("pingPeriod").map(String::as_str), Some("20s"));
    assert!(pre.get("QOSS").is_none());

    // Empty-QOSS preset emits empty BWPS and omits LTPS.
    let pre_empty_qos = v3_9::util::build_pre_auth_response_empty_qos(&params);
    let qoss = pre_empty_qos.get_struct("QOSS").unwrap();
    assert!(qoss.get("LTPS").is_none());
    let bwps = qoss.get_struct("BWPS").unwrap();
    assert_eq!(bwps.get_str("PSA"), Some(""));
    assert_eq!(bwps.get_u16("PSP"), Some(0));
    assert_eq!(bwps.get_str("SNA"), Some(""));
    let pre_wire = v3_9::encode_tdf(&pre_empty_qos);
    assert_strictly_ascending_wire_tags(&pre_wire);
    let decoded_pre = decode_tdf_root(&pre_wire).unwrap();
    assert!(
        decoded_pre
            .get_struct("QOSS")
            .unwrap()
            .get("LTPS")
            .is_none()
    );

    // PingPeriodFormat edge cases.
    assert_eq!(
        v3_9::util::PingPeriodFormat::SecondsSuffix.format_ms(0),
        "0s"
    );
    assert_eq!(
        v3_9::util::PingPeriodFormat::SecondsSuffix.format_ms(500),
        "1s"
    );
    assert_eq!(
        v3_9::util::PingPeriodFormat::Milliseconds.format_ms(15_000),
        "15000"
    );

    // ConsoleLoginResponse / SessionInfo with explicit PDTL.STAS, PDTL.XTYP = 2 (PS3),
    // and distinct truncated 31-bit BlazeId/PID/UID vs 64-bit PSN AccountId XREF.
    let session = v3_9::auth::SessionInfo {
        blaze_id: 0x1234_5678,
        first_login: false,
        session_key: "sess-ps3-key".to_owned(),
        last_login: 1_700_000_000,
        email: "agent@example.invalid".to_owned(),
        persona_details: v3_9::auth::PersonaDetails {
            display_name: "AgentPS3".to_owned(),
            last_authenticated: 1_700_000_000,
            persona_id: 0x1234_5678,
            status: 1,
            ext_id: 0x5053_4E5F_0123_4567,
            ext_type: v3_9::auth::EXT_TYPE_PS3,
        },
        account_id: 0x0000_0000_7FFF_0001,
    };
    let login = v3_9::auth::ConsoleLoginResponse::from_session(session.clone());
    let login_tdf = login.encode_tdf();
    assert_eq!(login_tdf.len(), 4);
    let login_wire = v3_9::encode_tdf(&login_tdf);
    assert_strictly_ascending_wire_tags(&login_wire);
    let parsed_login =
        v3_9::auth::ConsoleLoginResponse::parse(&decode_tdf_root(&login_wire).unwrap());
    assert_eq!(parsed_login, login);
    assert_eq!(parsed_login.session_info.blaze_id, 0x1234_5678);
    assert_eq!(parsed_login.session_info.account_id, 0x7FFF_0001);
    assert_eq!(parsed_login.session_info.persona_details.status, 1);
    assert_eq!(
        parsed_login.session_info.persona_details.ext_type,
        v3_9::auth::EXT_TYPE_PS3
    );
    assert_eq!(
        parsed_login.session_info.persona_details.ext_id,
        0x5053_4E5F_0123_4567
    );
}

#[test]
fn v3_9_messaging_user_sessions_and_distinct_ip_pair_address() {
    // Messaging SendMessageResponse (MGID: u32, MIDS: list<u32>).
    let smr = v3_9::messaging::build_send_message_response(42, &[42, 43]);
    let smr_wire = v3_9::encode_tdf(&smr);
    assert_strictly_ascending_wire_tags(&smr_wire);
    let parsed_smr =
        v3_9::messaging::SendMessageResponse::parse(&decode_tdf_root(&smr_wire).unwrap());
    assert_eq!(parsed_smr.message_id, 42);
    assert_eq!(parsed_smr.message_ids, vec![42, 43]);

    // UserSessions FetchExtendedDataRequest & UpdateExtendedDataAttributeRequest (ATID/OPER/VALU).
    let fetch_req = v3_9::user_sessions::FetchExtendedDataRequest { blaze_id: 1001 };
    let fetch_wire = v3_9::encode_tdf(&fetch_req.encode_tdf());
    assert_eq!(
        v3_9::user_sessions::FetchExtendedDataRequest::parse(
            &decode_tdf_root(&fetch_wire).unwrap()
        ),
        fetch_req
    );

    let upd_req = v3_9::user_sessions::UpdateExtendedDataAttributeRequest {
        attribute_id: 0x0001_0007,
        operation: 1,
        value: -42,
    };
    let upd_tdf = upd_req.encode_tdf();
    assert_eq!(upd_tdf.get_u32("ATID"), Some(0x0001_0007));
    assert_eq!(upd_tdf.get_i32("OPER"), Some(1));
    assert_eq!(upd_tdf.get_i64("VALU"), Some(-42));
    let upd_wire = v3_9::encode_tdf(&upd_tdf);
    assert_strictly_ascending_wire_tags(&upd_wire);
    assert_eq!(
        v3_9::user_sessions::UpdateExtendedDataAttributeRequest::parse(
            &decode_tdf_root(&upd_wire).unwrap()
        ),
        upd_req
    );

    // Distinct observed external EXIP and LAN INIP IpPairAddress encode/decode.
    let pair = v3_9::user_sessions::IpPairAddress::new(
        Ipv4Addr::new(198, 51, 100, 77),
        3659,
        Ipv4Addr::new(192, 168, 1, 42),
        3659,
    );
    let net_val = v3_9::gamemanager::encode_ip_pair_network_address_distinct(
        pair.ex_ip,
        pair.ex_port,
        pair.in_ip,
        pair.in_port,
    );
    let root = TdfStruct::new().with("ADDR", net_val);
    let addr_wire = v3_9::encode_tdf(&root);
    assert_strictly_ascending_wire_tags(&addr_wire);
    let decoded_root = decode_tdf_root(&addr_wire).unwrap();
    let decoded_pair =
        v3_9::user_sessions::decode_ip_pair_network_address(decoded_root.get("ADDR").unwrap())
            .expect("must decode IpPairAddress union member 2");
    assert_eq!(decoded_pair, pair);
    assert_ne!(decoded_pair.ex_ip, decoded_pair.in_ip);

    // Non-matching union member returns None cleanly.
    assert!(
        v3_9::user_sessions::decode_ip_pair_network_address(&TdfValue::unset_union()).is_none()
    );
}
