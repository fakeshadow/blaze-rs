//! Golden byte-for-byte wire-contract tests for Blaze 2.11 (`Fire1` framing + fixed-width
//! big-endian Heat2 TLV codecs and shared Blaze 2.x/3.x types).

use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use blaze_proto::fire1::{DEFAULT_MAX_FIRE1_PAYLOAD, Fire1Frame};
use blaze_proto::redirector_http::ParsedServerInstanceRequest;
use blaze_proto::v2_11::auth::{LoginResponse, PersonaDetails, Ps3LoginRequest, SessionInfo};
use blaze_proto::v2_11::gamereporting::{
    GameReportAttrMap, GameReportPlayerMap, ResultNotification, SubmitGameReportRequest,
};
use blaze_proto::v2_11::redirector::{
    RedirectorIpAddress, ServerInstanceInfo, ServerInstanceRequest,
};
use blaze_proto::v2_11::stats::{
    EntityStatAggregates, EntityStats, GetStatGroupRequest, GetStatsAsyncNotification,
    LeaderboardGroupRequest, LeaderboardGroupResponse, LeaderboardStatValues,
    LeaderboardStatValuesRow, StatDescSummary, StatValues,
};
use blaze_proto::v2_11::user_sessions::{
    IpAddress, IpPairAddress, NetworkQosData, SCE_NP_ID_SIZE, UpdateHardwareFlagsRequest,
    UpdateNetworkInfoRequest, UserData, UserIdentification, UserSessionExtendedData,
    UserSessionExtendedDataUpdate, decode_sce_np_id_online_id, encode_sce_np_id,
};
use blaze_proto::v2_11::util::{
    ClientInfo, FetchClientConfigResponse, PreAuthResponse, QosConfigInfo, TelemetryServer,
    TickerServer, UserSettingsResponse, UserSettingsSaveRequest,
};
use blaze_proto::v2_11::{
    self, Heat2Struct, Heat2Value, Tag, TdfMessage, WireType, component, error, tags,
};
use blaze_proto::{MsgType, v3_9};
use bytes::{Bytes, BytesMut};

#[test]
fn v2_11_tag_packing_matches_verified_constants() {
    let expected: &[(&str, u32)] = &[
        ("ADDR", 0x8649_3200),
        ("AGGR", 0x8679_f200),
        ("AGUP", 0x867d_7000),
        ("AID", 0x8699_0000),
        ("ALOC", 0x86cb_e300),
        ("ATRB", 0x874c_a200),
        ("BNAM", 0x8ae8_6d00),
        ("BUID", 0x8b5a_6400),
        ("BWPS", 0x8b7c_3300),
        ("CIDS", 0x8e99_3300),
        ("CONF", 0x8efb_a600),
        ("DATA", 0x921d_2100),
        ("DSNM", 0x933b_ad00),
        ("EDAT", 0x9648_7400),
        ("ENAM", 0x96e8_6d00),
        ("ENID", 0x96ea_6400),
        ("EROR", 0x972b_f200),
        ("EXBB", 0x9788_a200),
        ("EXIP", 0x978a_7000),
        ("FNL", 0x9aeb_0000),
        ("FPID", 0x9b0a_6400),
        ("GRID", 0x9f2a_6400),
        ("GRNM", 0x9f2b_ad00),
        ("GTYP", 0x9f4e_7000),
        ("HOST", 0xa2fc_f400),
        ("ID", 0xa640_0000),
        ("INIP", 0xa6ea_7000),
        ("IP", 0xa700_0000),
        ("KEY", 0xae5e_4000),
        ("KSUM", 0xaf3d_6d00),
        ("LBID", 0xb22a_6400),
        ("LDLS", 0xb24b_3300),
        ("NAME", 0xba1b_6500),
        ("ONLN", 0xbeeb_2e00),
        ("PDTL", 0xc24d_2c00),
        ("PORT", 0xc2fc_b400),
        ("QOSS", 0xc6fc_f300),
        ("RANK", 0xca1b_ab00),
        ("RPMP", 0xcb0b_7000),
        ("RPRT", 0xcb0c_b400),
        ("RSTA", 0xcb3d_2100),
        ("RTM", 0xcb4b_4000),
        ("SECU", 0xce58_f500),
        ("SESS", 0xce5c_f300),
        ("STAT", 0xcf48_7400),
        ("STIM", 0xcf4a_6d00),
        ("SVER", 0xcf69_7200),
        ("TCKT", 0xd23a_f400),
        ("USID", 0xd73a_6400),
        ("VALU", 0xda1b_3500),
        ("XDNS", 0xe24b_b300),
    ];

    for &(label, hex) in expected {
        let tag = Tag::from_str_const(label);
        assert_eq!(tag.packed_u32(), hex, "tag mismatch for {label}");
        assert_eq!(Tag::from_raw_u32(hex | 0xFF), tag);
        assert_eq!(tag.decode_ascii(), label);
    }
}

#[test]
fn golden_fire1_error_reply_and_v2_11_error_codes() {
    let req = Fire1Frame::request(
        component::AUTHENTICATION,
        v2_11::auth::CMD_PS3_LOGIN,
        0x0001_2345,
        Bytes::new(),
    );

    assert_eq!(component::GAME_REPORTING, 0x000C);
    assert_eq!(error::BLAZE_ERR_SYSTEM, 0x4001);
    assert_eq!(error::BLAZE_ERR_COMPONENT_NOT_FOUND, 0x4002);
    assert_eq!(error::BLAZE_ERR_COMMAND_NOT_FOUND, 0x4003);
    assert_eq!(error::BLAZE_ERR_AUTHENTICATION_REQUIRED, 0x4004);
    assert_eq!(error::BLAZE_ERR_AUTHORIZATION_REQUIRED, 0x4008);
    assert_eq!(
        v2_11::redirector::ERR_REDIRECTOR_NO_MATCHING_INSTANCE,
        0x0003
    );
    assert_eq!(v2_11::auth::ERR_AUTH_INVALID_PS3_TICKET, 0x0068);
    assert_eq!(v2_11::user_sessions::ERR_USER_NOT_FOUND, 0x0001);
    assert_eq!(v2_11::gamereporting::ERR_GR_OFFLINE_REPORT_INVALID, 0x012F);

    let err_frame =
        Fire1Frame::error_reply_to(&req, v2_11::auth::ERR_AUTH_INVALID_PS3_TICKET, Bytes::new());
    let mut wire = BytesMut::new();
    err_frame
        .encode_into(&mut wire, DEFAULT_MAX_FIRE1_PAYLOAD)
        .expect("encode error reply");

    assert_eq!(
        &wire[..],
        &[
            0x00, 0x00, 0x00, 0x01, 0x00, 0xc8, 0x00, 0x68, 0x30, 0x01, 0x23, 0x45
        ]
    );

    let decoded = Fire1Frame::decode_from(&mut wire, 65_536)
        .expect("decode")
        .expect("complete frame");
    assert_eq!(decoded.msg_type, MsgType::ErrorReply);
    assert_eq!(decoded.error_code, 0x0068);
    assert_eq!(decoded.msg_num, 0x0001_2345);
}

#[test]
fn golden_redirector_server_instance_info_and_request_variants() {
    let info = ServerInstanceInfo {
        address: RedirectorIpAddress::from_ipv4(
            String::new(),
            Ipv4Addr::new(192, 168, 1, 10),
            10041,
        ),
        secure: false,
        default_dns_address: 0,
    };
    let wire = info.encode_heat2().expect("encode");

    let expected: Vec<u8> = vec![
        0x86, 0x49, 0x32, 0xD0, 0x00, // ADDR union active=0
        0xDA, 0x1B, 0x35, 0x00, // VALU struct
        0xA2, 0xFC, 0xF4, 0x11, 0x00, // HOST = "" (len+nul = 1)
        0xA7, 0x00, 0x00, 0x74, 0xC0, 0xA8, 0x01, 0x0A, // IP = 192.168.1.10
        0xC2, 0xFC, 0xB4, 0x52, 0x27, 0x39, // PORT = 10041 (0x2739)
        0x00, // end VALU struct
        0xCE, 0x58, 0xF5, 0x21, 0x00, // SECU = false
        0xE2, 0x4B, 0xB3, 0x74, 0x00, 0x00, 0x00, 0x00, // XDNS = 0
    ];
    assert_eq!(wire, expected);
    assert_eq!(
        ServerInstanceInfo::decode_heat2(&wire).expect("decode"),
        info
    );

    // Tolerate struct FPID in ServerInstanceRequest and convert to ParsedServerInstanceRequest.
    let mut fpid_struct = Heat2Struct::new();
    fpid_struct.insert_string(tags::GTAG, "");
    fpid_struct.insert_u64(tags::XUID, 0);
    fpid_struct.insert_blob(tags::EXBB, vec![1, 2, 3, 4]);

    let mut raw = Heat2Struct::new();
    raw.insert_struct(tags::FPID, fpid_struct);
    raw.insert_string(tags::NAME, "demo-2010-ps3");
    raw.insert_string(tags::PLAT, "ps3");

    let req_wire = raw.encode_root().expect("encode req");
    let decoded_raw = v2_11::decode_tdf(&req_wire).expect("decode raw");
    let parsed_meta = ParsedServerInstanceRequest::from_heat2_v2(&decoded_raw);
    assert_eq!(parsed_meta.service_name.as_deref(), Some("demo-2010-ps3"));
    assert_eq!(parsed_meta.platform.as_deref(), Some("ps3"));
    assert!(parsed_meta.first_party_id_present);

    let decoded_req = ServerInstanceRequest::decode_heat2(&req_wire).expect("decode req");
    assert_eq!(decoded_req.name, "demo-2010-ps3");
    assert_eq!(
        decoded_req.first_party_ticket.as_deref(),
        Some([1, 2, 3, 4].as_slice())
    );
    assert_eq!(decoded_req.to_parsed(), parsed_meta);
}

#[test]
fn golden_pre_auth_response_and_shared_util_structs() {
    let resp = PreAuthResponse {
        component_ids: vec![component::AUTHENTICATION, component::UTIL, component::STATS],
        config: FetchClientConfigResponse {
            config: BTreeMap::from([("pingPeriodInMs".to_owned(), "20000".to_owned())]),
        },
        qos_settings: QosConfigInfo::empty(),
        server_version: "Blaze 2.11.5.2".to_owned(),
    };
    let wire = resp.encode_heat2().expect("encode");
    let raw = Heat2Struct::decode_root(&wire).expect("decode raw");

    assert_eq!(
        &wire[0..12],
        &[
            0x8E, 0x99, 0x33, 0xA1, 0x03, 0x52, // CIDS list<uint16>[3]
            0x00, 0x01, 0x00, 0x09, 0x00, 0x07, // AUTH, UTIL, STATS
        ]
    );
    let keys: Vec<String> = raw.fields.keys().map(|t| t.decode_ascii()).collect();
    assert_eq!(keys, vec!["CIDS", "CONF", "QOSS", "SVER"]);
    assert_eq!(PreAuthResponse::decode_heat2(&wire).expect("decode"), resp);

    // TelemetryServer & TickerServer PORT must encode as UInt32 (0x74), NOT UInt16.
    let tele = TelemetryServer::disabled();
    let tele_wire = tele.encode_heat2().expect("encode tele");
    let tele_raw = Heat2Struct::decode_root(&tele_wire).expect("decode tele raw");
    assert_eq!(
        tele_raw.get(tags::PORT).map(Heat2Value::wire_type),
        Some(WireType::UInt32)
    );
    assert_eq!(TelemetryServer::decode_heat2(&tele_wire).unwrap(), tele);

    let tick = TickerServer::disabled();
    let tick_wire = tick.encode_heat2().expect("encode tick");
    let tick_raw = Heat2Struct::decode_root(&tick_wire).expect("decode tick raw");
    assert_eq!(
        tick_raw.get(tags::PORT).map(Heat2Value::wire_type),
        Some(WireType::UInt32)
    );
    assert_eq!(TickerServer::decode_heat2(&tick_wire).unwrap(), tick);

    // Shared ClientInfo & jumbo UserSettingsSaveRequest work identically on Blaze 2.11 & 3.x types.
    let cinfo: v3_9::util::ClientInfo = ClientInfo {
        blaze_sdk_version: "2.11.5.2".to_owned(),
        client_locale: 0x656E_5553,
        platform: "ps3".to_owned(),
        ..Default::default()
    };
    let cinfo_wire = cinfo.encode_heat2().expect("encode v2 ClientInfo");
    assert_eq!(ClientInfo::decode_heat2(&cinfo_wire).unwrap(), cinfo);

    let big_save = UserSettingsSaveRequest {
        key: "jumbo".to_owned(),
        data: "X".repeat(70_000),
        user_id: 100_001,
    };
    let save_wire = big_save.encode_heat2().expect("encode jumbo save");
    assert!(save_wire.len() > 65_535);
    assert_eq!(
        UserSettingsSaveRequest::decode_heat2(&save_wire).unwrap(),
        big_save
    );

    let big_resp = UserSettingsResponse {
        key: "jumbo".to_owned(),
        data: big_save.data,
    };
    let resp_wire = big_resp.encode_heat2().expect("encode jumbo resp");
    assert_eq!(
        UserSettingsResponse::decode_heat2(&resp_wire).unwrap(),
        big_resp
    );
}

#[test]
fn golden_console_login_response_and_shared_ps3_login() {
    let login_req = Ps3LoginRequest {
        email: "player@example.invalid".to_owned(),
        ticket: vec![0xAA, 0xBB, 0xCC],
    };
    let req_wire = login_req.encode_heat2().expect("encode ps3 login");
    assert_eq!(Ps3LoginRequest::decode_heat2(&req_wire).unwrap(), login_req);

    let resp = LoginResponse {
        is_of_legal_contact_age: true,
        persona_connect_token: String::new(),
        privacy_policy_uri: String::new(),
        session_info: SessionInfo {
            blaze_user_id: 100_001,
            is_first_login: true,
            session_key: "sess-1".to_owned(),
            last_login_date_time: 1_700_000_000,
            email: "player@example.invalid".to_owned(),
            persona_details: PersonaDetails {
                display_name: "PlayerOne".to_owned(),
                last_authenticated: 1_700_000_000,
                persona_id: 100_001,
                ext_id: 0x0123_4567_89AB_CDEF,
                ext_type: v2_11::auth::EXT_TYPE_PS3,
            },
            user_id: 100_001,
        },
        is_spammer: false,
        tos_host: String::new(),
        tos_uri: String::new(),
    };

    let wire = resp.encode_heat2().expect("encode");
    let raw = Heat2Struct::decode_root(&wire).expect("decode raw");
    let keys: Vec<String> = raw.fields.keys().map(|t| t.decode_ascii()).collect();
    assert_eq!(keys, vec!["AGUP", "PRIV", "SESS", "SPAM", "THST", "TURI"]);
    assert!(raw.get(tags::PCTK).is_none());
    assert_eq!(LoginResponse::decode_heat2(&wire).expect("decode"), resp);

    let mut with_pctk = resp;
    with_pctk.persona_connect_token = "tok123".to_owned();
    let wire2 = with_pctk.encode_heat2().expect("encode2");
    let raw2 = Heat2Struct::decode_root(&wire2).expect("decode raw2");
    let keys2: Vec<String> = raw2.fields.keys().map(|t| t.decode_ascii()).collect();
    assert_eq!(
        keys2,
        vec!["AGUP", "PCTK", "PRIV", "SESS", "SPAM", "THST", "TURI"]
    );
    assert_eq!(LoginResponse::decode_heat2(&wire2).unwrap(), with_pctk);
}

#[test]
fn golden_usersessions_and_shared_sce_np_id_helpers() {
    let ext = UserSessionExtendedData {
        ip_pair: Some(IpPairAddress::new(
            Ipv4Addr::new(10, 0, 0, 5),
            3659,
            Ipv4Addr::new(192, 168, 0, 5),
            3659,
        )),
        best_ping_site_alias: "sjc".to_owned(),
        client_attributes: BTreeMap::from([(7, 42)]),
        country: "US".to_owned(),
        data_map: BTreeMap::from([(1, -5)]),
        hardware_flags: 3,
        latency_list: vec![15, 22],
        qos_data: NetworkQosData {
            downstream_bps: 10_000_000,
            nat_type: 1,
            upstream_bps: 2_000_000,
        },
        user_info_attribute: 0xDEAD_BEEF,
        blaze_object_id_list: vec![0x0001_0002_0003_0004],
    };

    let user_data = UserData {
        extended_data: ext.clone(),
        status_flags: 1,
        user: UserIdentification {
            account_id: 100_001,
            account_locale: 0x656E_5553,
            external_blob: encode_sce_np_id("PlayerOne"),
            external_id: 0x5555,
            blaze_id: 100_001,
            name: "PlayerOne".to_owned(),
            online: true,
            persona_namespace: "ps3".to_owned(),
        },
    };
    let ud_wire = user_data.encode_heat2().expect("encode UserData");
    assert_eq!(UserData::decode_heat2(&ud_wire).unwrap(), user_data);

    let uid_wire = user_data
        .user
        .encode_heat2()
        .expect("encode UserIdentification");
    let uid_raw = Heat2Struct::decode_root(&uid_wire).expect("decode UserIdentification raw");
    let uid_keys: Vec<String> = uid_raw.fields.keys().map(|t| t.decode_ascii()).collect();
    assert_eq!(
        uid_keys,
        vec!["AID", "ALOC", "EXBB", "EXID", "ID", "NAME", "ONLN", "PID"]
    );
    assert_eq!(
        UserIdentification::decode_heat2(&uid_wire).unwrap(),
        user_data.user
    );

    let update = UserSessionExtendedDataUpdate {
        extended_data: ext,
        user_id: 100_001,
    };
    let upd_wire = update.encode_heat2().expect("encode update");
    assert_eq!(
        UserSessionExtendedDataUpdate::decode_heat2(&upd_wire).unwrap(),
        update
    );

    let hw = UpdateHardwareFlagsRequest { hardware_flags: 7 };
    let hw_wire = hw.encode_heat2().expect("encode hw");
    assert_eq!(
        UpdateHardwareFlagsRequest::decode_heat2(&hw_wire).unwrap(),
        hw
    );

    // Tolerate ADDR union member 3 (IpAddress) and numeric PID.
    let mut raw_net = Heat2Struct::new();
    raw_net.insert_union(
        tags::ADDR,
        3,
        Some(Heat2Value::Struct(
            IpAddress::new(Ipv4Addr::new(192, 168, 1, 5), 3659).to_heat2(),
        )),
    );
    let decoded_net = UpdateNetworkInfoRequest::from_heat2(&raw_net).expect("decode member 3");
    let pair = decoded_net.ip_pair.expect("ip_pair");
    assert_eq!(pair.ex_ip, Ipv4Addr::UNSPECIFIED);
    assert_eq!(pair.in_ip, Ipv4Addr::new(192, 168, 1, 5));
    assert_eq!(pair.in_port, 3659);

    // PS3 SceNpId round-trip & validation.
    let short = encode_sce_np_id("Agent_One");
    assert_eq!(short.len(), SCE_NP_ID_SIZE);
    assert_eq!(
        decode_sce_np_id_online_id(&short).as_deref(),
        Some("Agent_One")
    );
    let mut max_len = encode_sce_np_id("SixteenCharName1");
    assert_eq!(max_len[16], 0);
    max_len[20..24].copy_from_slice(b"c2\0\0");
    assert_eq!(
        decode_sce_np_id_online_id(&max_len).as_deref(),
        Some("SixteenCharName1")
    );
    max_len[16] = b'X';
    assert_eq!(decode_sce_np_id_online_id(&max_len), None);
    assert_eq!(decode_sce_np_id_online_id(&[]), None);
    assert_eq!(decode_sce_np_id_online_id(&[0u8; 36]), None);
}

#[test]
fn golden_stats_and_gamereporting_contracts() {
    let sg_req = GetStatGroupRequest {
        name: "GlobalStats".to_owned(),
    };
    assert_eq!(
        GetStatGroupRequest::decode_heat2(&sg_req.encode_heat2().unwrap()).unwrap(),
        sg_req
    );

    let lbg_req = LeaderboardGroupRequest {
        board_id: 10,
        board_name: "GlobalBoard".to_owned(),
    };
    assert_eq!(
        LeaderboardGroupRequest::decode_heat2(&lbg_req.encode_heat2().unwrap()).unwrap(),
        lbg_req
    );

    let notif = GetStatsAsyncNotification {
        group_name: "LevelStats".to_owned(),
        scope_key: "LEVEL;1".to_owned(),
        last: true,
        stats: StatValues {
            aggregates: vec![EntityStatAggregates {
                aggr_values: vec!["1200".to_owned()],
                aggr_type: 1,
            }],
            entity_stats: vec![EntityStats {
                entity_id: 100_001,
                entity_type: 1,
                period_offset: 0,
                stat_values: vec!["2".to_owned(), "0.85".to_owned()],
            }],
        },
        view_id: 42,
    };
    let wire = notif.encode_heat2().expect("encode notif");
    let raw = Heat2Struct::decode_root(&wire).expect("decode raw");
    let keys: Vec<String> = raw.fields.keys().map(|t| t.decode_ascii()).collect();
    assert_eq!(keys, vec!["GRNM", "KEY", "LAST", "STS", "VID"]);
    assert_eq!(
        GetStatsAsyncNotification::decode_heat2(&wire).unwrap(),
        notif
    );

    let lb_group = LeaderboardGroupResponse {
        board_name: "BOARD_SCORE".to_owned(),
        category_type: 0,
        description: "Top Score".to_owned(),
        entity_type: 1,
        key_scopes: BTreeMap::new(),
        leaderboard_size: 250_000,
        stat_descs: vec![StatDescSummary {
            format: "%d".to_owned(),
            kind: String::new(),
            long_desc: "score".to_owned(),
            metadata: String::new(),
            name: "score".to_owned(),
            short_desc: "score".to_owned(),
            stat_type: 0,
        }],
        metadata: String::new(),
        group_name: "GlobalStats".to_owned(),
        stat_name: "score".to_owned(),
    };
    assert_eq!(
        LeaderboardGroupResponse::decode_heat2(&lb_group.encode_heat2().unwrap()).unwrap(),
        lb_group
    );

    let lb_vals = LeaderboardStatValues {
        rows: vec![LeaderboardStatValuesRow {
            entity_name: "PlayerOne".to_owned(),
            entity_id: 100_001,
            rank: 1,
            ranked_stat: "1100".to_owned(),
            other_stats: vec!["1100".to_owned(), "2".to_owned()],
            user_attribute: 0,
        }],
    };
    assert_eq!(
        LeaderboardStatValues::decode_heat2(&lb_vals.encode_heat2().unwrap()).unwrap(),
        lb_vals
    );

    // SubmitGameReportRequest with sections + flat & nested RTM tables + golden ResultNotification.
    let mut attrs = GameReportAttrMap::default();
    attrs.attributes.insert("level".to_owned(), "1".to_owned());
    attrs
        .attributes
        .insert("score".to_owned(), "1140".to_owned());

    let mut pmap = GameReportPlayerMap::default();
    pmap.players.insert(100_001, attrs.clone());

    let mut req = SubmitGameReportRequest {
        attributes: BTreeMap::from([("mode".to_owned(), "solo".to_owned())]),
        finished: true,
        game_reporting_id: 42,
        game_type_id: 20,
        process: true,
        ..Default::default()
    };
    req.report_sections.insert(4, pmap.clone());
    req.named_tables.insert("summary".to_owned(), attrs);
    req.named_player_tables
        .insert("detailTable".to_owned(), pmap);

    let gr_wire = req.encode_heat2().expect("encode gr");
    assert_eq!(
        SubmitGameReportRequest::decode_heat2(&gr_wire).unwrap(),
        req
    );

    let rn = ResultNotification {
        error: 0,
        final_result: true,
        game_reporting_id: 42,
    };
    let rn_wire = rn.encode_heat2().expect("encode rn");
    assert_eq!(
        rn_wire,
        vec![
            0x97, 0x2b, 0xf2, 0x64, 0x00, 0x00, 0x00, 0x00, // EROR = 0 (i32)
            0x9a, 0xeb, 0x00, 0x21, 0x01, // FNL = true (bool)
            0x9f, 0x2a, 0x64, 0x74, 0x00, 0x00, 0x00, 0x2a, // GRID = 42 (u32)
        ]
    );
    assert_eq!(ResultNotification::decode_heat2(&rn_wire).unwrap(), rn);
}
