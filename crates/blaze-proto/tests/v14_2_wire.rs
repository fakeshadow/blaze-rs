use std::net::Ipv4Addr;

use blaze_proto::fire2::{DEFAULT_MAX_FIRE2_FRAME, Fire2Frame};
use blaze_proto::heat2::{
    Heat2EncodeOptions, Tag, TdfValue, WireType, decode_tdf_root, encode_tdf_root_with_options,
};
use blaze_proto::v3_15;
use blaze_proto::v14_2::{
    self, association, auth2, component, gamemanager as gm, gamereporting as gr,
    gps_content as gps, messaging as msg, playgroups as pg, redirector, stats, user_sessions as us,
    util,
};

fn assert_v14_2_roundtrip(tdf: &blaze_proto::TdfStruct) -> bytes::Bytes {
    let encoded = v14_2::encode_tdf(tdf);
    let decoded = decode_tdf_root(&encoded).expect("v14_2 TDF must decode");
    let reencoded = encode_tdf_root_with_options(&decoded, Heat2EncodeOptions::blaze_14_2())
        .expect("re-encode");
    assert_eq!(
        decoded.len(),
        tdf.len(),
        "Blaze 14.2 encoding must preserve empty lists/maps and all fields"
    );
    assert_eq!(encoded, reencoded);
    encoded
}

#[test]
fn v14_2_verified_command_and_notification_ids() {
    // Playgroups notifications match Blaze 3.15 (50=Destroy, 51=Join, 52=MemberJoined, 53=MemberRemoved, 54=AttributesSet, 75=MemberAttributesSet).
    assert_eq!(v3_15::playgroups::NOTIF_PLAYGROUPS_DESTROY, 50);
    assert_eq!(v3_15::playgroups::NOTIF_PLAYGROUPS_JOIN, 51);
    assert_eq!(pg::NOTIF_DESTROY, 50);
    assert_eq!(pg::NOTIF_JOIN, 51);
    assert_eq!(pg::NOTIF_MEMBER_JOINED, 52);
    assert_eq!(pg::NOTIF_MEMBER_REMOVED, 53);
    assert_eq!(pg::NOTIF_ATTRIBUTES_SET, 54);
    assert_eq!(pg::NOTIF_MEMBER_ATTRIBUTES_SET, 75);
    assert_eq!(pg::ALL_PG_COMMANDS.len(), 11);
    assert_eq!(pg::ALL_PG_NOTIFICATIONS.len(), 11);

    // UserSessions core IDs match BlazeSDK 14 (8=updateHardwareFlags, 20=updateNetworkInfo).
    assert_eq!(us::CMD_FETCH_EXTENDED_DATA, 3);
    assert_eq!(us::CMD_UPDATE_EXTENDED_DATA_ATTRIBUTE, 5);
    assert_eq!(us::CMD_UPDATE_HARDWARE_FLAGS, 8);
    assert_eq!(us::CMD_LOOKUP_USER, 12);
    assert_eq!(us::CMD_LOOKUP_USERS, 13);
    assert_eq!(us::CMD_UPDATE_NETWORK_INFO, 20);
    assert_eq!(us::CMD_UPDATE_USER_SESSION_CLIENT_DATA, 25);
    assert_eq!(us::CMD_SET_USER_INFO_ATTRIBUTE, 26);
    assert_eq!(us::CMD_LOOKUP_USER_SESSION_ID, 32);
    assert_eq!(us::CMD_RESUME_SESSION, 35);
    assert_eq!(us::NOTIF_EXTENDED_DATA_UPDATE, 1);
    assert_eq!(us::NOTIF_USER_ADDED, 2);
    assert_eq!(us::NOTIF_USER_REMOVED, 3);
    assert_eq!(us::NOTIF_DISCONNECTED, 4);
    assert_eq!(us::NOTIF_USER_UPDATED, 5);
    assert_eq!(us::NOTIF_USER_AUTHENTICATED, 8);

    // GameBrowser commands 100..=105 match EA Blaze numbering (100=getGameListSnapshot, 105=getGameDataFromId).
    assert_eq!(v3_15::gamemanager::CMD_GM_GET_GAME_LIST_SNAPSHOT, 100);
    assert_eq!(v3_15::gamemanager::CMD_GM_GET_GAME_DATA_FROM_ID, 105);
    assert_eq!(gm::CMD_GET_GAME_LIST_SNAPSHOT, 100);
    assert_eq!(gm::CMD_GET_GAME_LIST_SUBSCRIPTION, 101);
    assert_eq!(gm::CMD_DESTROY_GAME_LIST, 102);
    assert_eq!(gm::CMD_GET_FULL_GAME_DATA, 103);
    assert_eq!(gm::CMD_GET_MATCHMAKING_CONFIG, 104);
    assert_eq!(gm::CMD_GET_GAME_DATA_FROM_ID, 105);
    assert_eq!(gm::CMD_GET_GAME_DATA_BY_USER, 113);
    assert_eq!(gm::CMD_REGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR, 150);
    assert_eq!(gm::CMD_UNREGISTER_DYNAMIC_DEDICATED_SERVER_CREATOR, 151);
    assert_eq!(gm::CMD_GET_GAME_LIST_SNAPSHOT_SYNC, 152);
    assert_eq!(gm::CMD_REPORT_TELEMETRY, 171);

    // Other standard Blaze 14 component IDs & counts.
    assert_eq!(component::ALL_STANDARD.len(), 23);
    assert_eq!(auth2::ALL_AUTH2_COMMANDS, [10, 11, 20]);
    assert_eq!(redirector::ALL_REDIRECTOR_COMMANDS, [1, 9, 10, 17]);
    assert_eq!(util::ALL_UTIL_COMMANDS.len(), 21);
    assert_eq!(association::COMP_ASSOC_LISTS, component::ASSOC_LISTS);
    assert_eq!(association::ALL_ASSOC_COMMANDS.len(), 11);
    assert_eq!(association::NOTIF_UPDATE_LIST_MEMBERSHIP, 1);
    assert_eq!(association::NOTIF_UPDATE_LIST_MEMBERSHIP_V14, 100);
    assert_eq!(gr::ALL_GR_COMMANDS.len(), 15);
    assert_eq!(gr::NOTIF_RESULT_NOTIFICATION, 114);
    assert_eq!(gps::ALL_GPS_COMMANDS, [1, 2, 3]);
    assert_eq!(msg::ALL_MSG_COMMANDS.len(), 6);
    assert_eq!(msg::NOTIF_MESSAGE, 1);
    assert_eq!(stats::ALL_STATS_COMMANDS.len(), 23);
    assert_eq!(stats::CMD_GET_LEADERBOARD_TREE_ASYNC, 17);
    assert_eq!(stats::CMD_GET_LEADERBOARD_ENTITY_COUNT, 18);
    assert_eq!(stats::CMD_GET_ENTITY_RANK, 25);
    assert_eq!(stats::ALL_STATS_NOTIFICATIONS, [50, 51]);
    assert_eq!(us::ALL_US_COMMANDS.len(), 25);
    assert_eq!(us::ALL_US_NOTIFICATIONS.len(), 7);

    // Verified GameState / NetworkTopology wire values.
    assert_eq!(gm::GameState::Virtual as i32, 2);
    assert_eq!(gm::GameState::PreGame as i32, 0x82);
    assert_eq!(gm::GameState::InGame as i32, 0x83);
    assert_eq!(gm::NetworkTopology::PeerToPeerFullMesh as i32, 0x82);
}

#[test]
fn v14_2_gamemanager_45_field_game_25_field_player_and_9_field_setup() {
    let thst = gm::HostInfo {
        connection_group_id: 900_000,
        slot_id: 0,         // CSID == 0 for dedicated host
        player_id: 900_000, // HPID != 0, distinct from player IDs
        host_slot: 0,
    };
    let phst = gm::HostInfo {
        connection_group_id: 1001,
        slot_id: 1,
        player_id: 1001,
        host_slot: 1,
    };
    let game = gm::ReplicatedGameData {
        admin_ids: vec![1001],
        attributes: vec![
            ("mode".to_string(), "skirmish".to_string()),
            ("map".to_string(), "arena01".to_string()),
        ],
        slot_capacities: [10, 0, 2, 0], // 4-slot Blaze 14 CAP
        correlation_id: "corr-1".to_string(),
        game_id: 500,
        mod_register: 0,
        name: "Dedicated Match".to_string(),
        protocol_version_hash: 0xABCD_1234,
        game_settings: 0x011F,
        game_reporting_id: 777,
        state: gm::GameState::PreGame,
        game_type: "standard".to_string(),
        host_ip: Ipv4Addr::new(192, 0, 2, 50),
        host_port: 25200,
        host_session_id: 900_000,
        max_players: 10,
        min_players: 2,
        topology: gm::NetworkTopology::ClientServerDedicated,
        creator_blaze_id: 1001,
        persisted_game_id: "persist-500".to_string(),
        platform_host: phst,
        presence_mode: 1,
        ping_site_alias: "local".to_string(),
        queue_capacity: 4,
        default_role_name: "soldier".to_string(),
        seed: 42,
        topology_host: thst,
        team_ids: vec![0, 1],
        uuid: "00000000-0000-4000-8000-000000000500".to_string(),
        voip_topology: 0,
        protocol_version_string: "proto-14".to_string(),
    };

    let game_tdf = game.encode_tdf();
    assert_eq!(
        game_tdf.len(),
        45,
        "v14_2 ReplicatedGameData must have 45 fields"
    );
    let decoded_game = decode_tdf_root(&assert_v14_2_roundtrip(&game_tdf)).unwrap();
    let cap = decoded_game.get("CAP").unwrap().as_list().unwrap();
    assert_eq!(cap.len(), 4);
    let decoded_thst = decoded_game.get_struct("THST").unwrap();
    assert_ne!(decoded_thst.get_i64("HPID"), Some(0));
    assert_eq!(decoded_thst.get_i64("CSID"), Some(0));
    assert!(decoded_game.get_struct("RNFO").is_some());

    let player = gm::ReplicatedGamePlayer {
        game_id: 500,
        blaze_id: 1001,
        session_id: 2001,
        external_id: 3001,
        external_blob: vec![1, 2, 3],
        persona_name: "PlayerOne".to_string(),
        nasp: "ps3".to_string(),
        locale: 0x656E_5553,
        slot_id: 1, // Client player slots start at 1
        team_index: 0,
        role_name: "soldier".to_string(),
        state: gm::PlayerState::ActiveConnected,
        client_ip: Ipv4Addr::new(192, 0, 2, 60),
        client_port: 3659,
        joined_via_matchmaking: true,
        joined_at_secs: 1_700_000_000,
        attributes: vec![("ready".to_string(), "1".to_string())],
        playgroup_id: Some(88),
        custom_data: vec![],
        uuid: "player-uuid-1".to_string(),
    };
    let player_tdf = player.encode_tdf();
    assert_eq!(
        player_tdf.len(),
        25,
        "v14_2 ReplicatedGamePlayer must have 25 fields"
    );
    assert_v14_2_roundtrip(&player_tdf);

    let reason = gm::build_game_setup_reason_matchmaking(10, 2001, 1000);
    let setup = gm::build_notify_game_setup(
        game_tdf,
        vec![TdfValue::Struct(player_tdf)],
        reason,
        "gameMode",
        5_000_000,
    );
    assert_eq!(setup.len(), 9, "v14_2 NotifyGameSetup must have 9 fields");
    let setup_bytes = assert_v14_2_roundtrip(&setup);

    // Wrap in Fire2Frame notification and verify roundtrip.
    let frame =
        Fire2Frame::notification(component::GAME_MANAGER, gm::NOTIF_GAME_SETUP, setup_bytes);
    let mut wire = bytes::BytesMut::new();
    frame
        .encode_into(&mut wire, DEFAULT_MAX_FIRE2_FRAME)
        .expect("encode Fire2Frame");
    let decoded_frame = Fire2Frame::decode_from(&mut wire, DEFAULT_MAX_FIRE2_FRAME)
        .unwrap()
        .expect("Fire2Frame must decode");
    assert!(wire.is_empty());
    assert_eq!(decoded_frame, frame);

    // Remaining GameManager builders.
    let gb = gm::GameBrowserGameData {
        game_id: 500,
        name: "Dedicated Match".to_string(),
        state: gm::GameState::PreGame,
        game_settings: 0x011F,
        max_players: 10,
        player_count: 1,
        ping_site_alias: "local".to_string(),
        queue_capacity: 4,
        queue_count: 0,
        protocol_version_string: "proto-14".to_string(),
        attributes: vec![("mode".to_string(), "skirmish".to_string())],
    };
    assert_v14_2_roundtrip(&gb.encode_tdf());
    assert_v14_2_roundtrip(&gm::build_start_matchmaking_response(10, "corr-10"));
    assert_v14_2_roundtrip(&gm::build_notify_matchmaking_failed(10, 2001, 3));
    assert_v14_2_roundtrip(&gm::build_notify_matchmaking_status(10, 2001, 2, 10));
}

#[test]
fn v14_2_redirector_util_auth2_user_sessions_and_playgroups() {
    // Redirector ServerInstanceInfo must include empty AMAP/CERT/MSGS/NMAP in Blaze 14.2.
    let redir = redirector::build_server_instance_info(
        "blaze14.example.invalid",
        Ipv4Addr::new(192, 0, 2, 10),
        10071,
        true,
    );
    assert_eq!(redir.len(), 7);
    let redir_bytes = assert_v14_2_roundtrip(&redir);
    let decoded_redir = decode_tdf_root(&redir_bytes).unwrap();
    assert!(decoded_redir.get("AMAP").is_some());
    assert!(decoded_redir.get("CERT").is_some());
    assert!(decoded_redir.get("MSGS").is_some());
    assert!(decoded_redir.get("NMAP").is_some());

    // Util PreAuthResponse & QosConfigInfo (TIME must encode as WireType::Integer = 0).
    let qos = util::QosConfigParams {
        bandwidth_site: util::QosPingSite {
            alias: "local".to_string(),
            address: "192.0.2.10".to_string(),
            port: 17502,
            site_name: "local".to_string(),
        },
        latency_sites: vec![util::QosPingSite {
            alias: "local".to_string(),
            address: "192.0.2.10".to_string(),
            port: 17502,
            site_name: "local".to_string(),
        }],
        num_probes: 10,
        service_id: 1,
        timeout_us: 10_000_000,
    };
    let qos_bytes = assert_v14_2_roundtrip(&util::build_qos_config_info(&qos));
    let time_tb = Tag::from_str_const("TIME").to_bytes_be();
    let needle = [time_tb[0], time_tb[1], time_tb[2], WireType::Integer as u8];
    assert!(
        qos_bytes.windows(4).any(|w| w == needle),
        "QosConfigInfo.TIME must serialize with WireType::Integer (0)"
    );

    let pre = util::build_pre_auth_response(&util::PreAuthParams {
        asrc: "100001".to_string(),
        esrc: "100002".to_string(),
        rsrc: "100003".to_string(),
        component_ids: vec![
            component::UTIL,
            component::AUTHENTICATION2,
            component::GAME_MANAGER,
        ],
        config_entries: vec![("pingPeriod".to_string(), "20s".to_string())],
        instance_name: "example-blaze14".to_string(),
        machine_id: 1,
        minor: false,
        nasp: "ps3".to_string(),
        persona_id_list_domain: "ps3".to_string(),
        platform: "ps3".to_string(),
        qos,
        server_version: "Blaze 14.2".to_string(),
    });
    assert_v14_2_roundtrip(&pre);

    let post = util::build_post_auth_response(&util::PostAuthParams {
        telemetry_address: String::new(),
        telemetry_port: 0,
        telemetry_anonymous: true,
        telemetry_locale: 0x656E_5553,
        telemetry_no_toggle_ok: String::new(),
        telemetry_send_delay_ms: 15_000,
        telemetry_session: "sess".to_string(),
        telemetry_key: String::new(),
        telemetry_send_percentage: 0,
        telemetry_use_server_time: String::new(),
        service_name: "example-service".to_string(),
        ticker_address: String::new(),
        ticker_port: 0,
        ticker_key: String::new(),
        telemetry_opt: 0,
    });
    assert_v14_2_roundtrip(&post);
    assert_v14_2_roundtrip(&util::build_ping_response(1_700_000_000));

    // Auth2 + UserSessions (16-field LoginInfo, 9-field UserIdentification).
    let login_info = us::build_user_session_login_info(&us::UserSessionLoginInfoParams {
        blaze_id: 1001,
        session_id: 2001,
        account_id: 3001,
        external_id: 4001,
        display_name: "PlayerOne",
        session_key: "key-1",
        email: "player@example.invalid",
        nasp: "ps3",
        platform: us::PLATFORM_PS3,
        locale: 0x656E_5553,
        now_secs: 1_700_000_000,
        is_first_login: false,
    });
    assert_eq!(login_info.len(), 16);
    assert_v14_2_roundtrip(&auth2::build_login_response(login_info));

    let ent = auth2::build_entitlement(&auth2::EntitlementParams {
        id: 1,
        persona_id: 1001,
        group_name: "DEFAULT",
        tag: "ACCESS",
        product_id: "PROD-1",
        project_id: "PROJ-1",
        grant_day: "2026-01-01T00:00Z",
    });
    assert_v14_2_roundtrip(&ent);

    let ident =
        us::build_user_identification(1001, 3001, 4001, "PlayerOne", &[1, 2], "ps3", 0x656E_5553);
    assert_eq!(ident.len(), 9);
    let ext = us::build_user_session_extended_data(&us::UserSessionExtendedDataParams {
        ip: Ipv4Addr::new(192, 0, 2, 60),
        port: 3659,
        best_ping_site: "local",
        country: "US",
        latencies_ms: &[12],
        data_map: &[(1, 100)],
        hardware_flags: 0,
        object_ids: &[(component::GAME_MANAGER, gm::ENTITY_TYPE_GAME, 500)],
    });
    assert_v14_2_roundtrip(&us::build_user_data(ident.clone(), ext.clone()));
    assert_v14_2_roundtrip(&us::build_user_session_extended_data_update(2001, ext));

    // Playgroups (23-field PlaygroupInfo + PlaygroupMemberInfo).
    let pg_info = pg::PlaygroupInfo {
        id: 77,
        name: "Squad14".to_string(),
        correlation_id: "corr-77".to_string(),
        unique_key: "ukey-77".to_string(),
        uuid: "uuid-77".to_string(),
        owner_blaze_id: 1001,
        owner_session_id: 2001,
        host_ip: Ipv4Addr::new(192, 0, 2, 60),
        host_port: 3659,
        max_members: 5,
        joinability: 0,
        presence_mode: 1,
        network_topology: 0,
        enable_voip: false,
        voip_topology: 0,
        attributes: vec![("k".to_string(), "v".to_string())],
    };
    let pg_tdf = pg_info.encode_tdf();
    assert_eq!(pg_tdf.len(), 23, "v14_2 PlaygroupInfo must have 23 fields");
    let member_tdf = pg::PlaygroupMemberInfo {
        playgroup_id: 77,
        permissions: 1,
        attributes: vec![],
        user: ident,
    }
    .encode_tdf();
    let join_notif =
        pg::build_notify_join_playgroup(pg_tdf, vec![TdfValue::Struct(member_tdf.clone())], 1001);
    assert_eq!(join_notif.get_i64("USER"), Some(1001));
    assert_v14_2_roundtrip(&join_notif);
    assert_v14_2_roundtrip(&pg::build_notify_member_joined(77, member_tdf));
    assert_v14_2_roundtrip(&pg::build_notify_member_removed(77, 1001, 0));
    assert_v14_2_roundtrip(&pg::build_notify_destroy_playgroup(77, 0));

    // Auth2 LoginRequest, UserSessions updateNetworkInfo, and newly added v14_2 standard components.
    let login_req = auth2::LoginRequest {
        auth_code: "oauth-code-123".to_string(),
        device_id: None,
        device_locality: None,
    };
    let login_req_bytes = assert_v14_2_roundtrip(&login_req.encode_tdf());
    assert_eq!(
        auth2::LoginRequest::parse(&decode_tdf_root(&login_req_bytes).unwrap()),
        login_req
    );

    let full_redir =
        redirector::build_server_instance_info_full(&redirector::ServerInstanceInfoParams {
            hostname: "blaze14.example.invalid".to_string(),
            ip: Ipv4Addr::new(192, 0, 2, 10),
            port: 10071,
            secure: true,
            default_dns_addr: 0,
            address_remaps: vec![],
            certificates: vec![b"-----BEGIN CERTIFICATE-----\n".to_vec()],
            messages: vec![],
            name_remaps: vec![],
        });
    assert_eq!(full_redir.get_list("CERT").map(|l| l.len()), Some(1));
    assert_v14_2_roundtrip(&full_redir);

    assert_v14_2_roundtrip(&association::build_lists_response(&[
        association::ListMembers::default(),
    ]));
    assert_v14_2_roundtrip(&gr::build_result_notification(777, 888, 0, true, None));
    assert_v14_2_roundtrip(&msg::ServerMessage::default().encode_tdf());
    assert_v14_2_roundtrip(&stats::KeyScopedStatValues::default().encode_tdf());
    assert_v14_2_roundtrip(&stats::LeaderboardTreeNode::default().encode_tdf());
}

#[test]
fn v14_2_expanded_catalogs_tdfs_and_user_manager() {
    // Component, command, notification, and error lookup tables
    for comp in component::ALL_STANDARD {
        assert!(
            component::name(comp).is_some(),
            "missing name for {comp:#06x}"
        );
    }
    assert_eq!(
        v14_2::command_name(component::AUTHENTICATION, auth2::CMD_AUTH_PS3_LOGIN),
        Some("ps3Login")
    );
    assert_eq!(
        v14_2::command_name(component::REDIRECTOR, redirector::CMD_GET_CA_CERTIFICATES),
        Some("getCACertificates")
    );
    assert_eq!(
        v14_2::command_name(component::GAME_MANAGER, gm::CMD_GET_GAME_LIST_SNAPSHOT_SYNC),
        Some("getGameListSnapshotSync")
    );
    assert_eq!(
        v14_2::command_name(component::GAME_MANAGER, gm::CMD_GET_GAME_DATA_BY_USER),
        Some("getGameDataByUser")
    );
    assert_eq!(
        v14_2::command_name(component::USER_SESSIONS, us::CMD_FORCE_OWN_SESSION_LOGOUT),
        Some("forceOwnSessionLogout")
    );
    assert_eq!(
        v14_2::command_name(component::CLUBS, 1100),
        Some("createClub")
    );
    assert_eq!(
        v14_2::command_name(component::LOCKER, 1),
        Some("createContent")
    );
    assert_eq!(v14_2::command_name(component::ROOMS, 20), Some("joinRoom"));
    assert_eq!(
        v14_2::notification_name(
            component::ASSOC_LISTS,
            association::NOTIF_UPDATE_LIST_MEMBERSHIP_V14
        ),
        Some("NotifyUpdateListMembership")
    );
    assert_eq!(
        v14_2::notification_name(component::GAME_MANAGER, gm::NOTIF_GAME_PRESENCE_CHANGED),
        Some("NotifyGamePresenceChanged")
    );
    assert_eq!(
        v14_2::notification_name(component::USER_SESSIONS, us::NOTIF_SERVER_DRAINING),
        Some("ServerDraining")
    );
    assert_eq!(
        v14_2::blaze_err::name(v14_2::blaze_err::ERR_SERVER_BUSY),
        Some("ERR_SERVER_BUSY")
    );
    assert_eq!(
        v14_2::blaze_err::name(v14_2::blaze_err::SDK_ERR_PING_ERROR),
        Some("SDK_ERR_PING_ERROR")
    );
    assert_eq!(
        v14_2::ClientPlatformType::try_from(11),
        Ok(v14_2::ClientPlatformType::Ps4)
    );

    // ConsoleLoginRequest + SessionInfo roundtrip
    let console_login = auth2::ConsoleLoginRequest {
        auth_code: "ticket-or-code".to_string(),
        external_blob: vec![0xDE, 0xAD, 0xBE, 0xEF],
        external_id: 987_654_321,
        id: "1001".to_string(),
        id_type: "persona".to_string(),
        access_token: "nexus-tok".to_string(),
    };
    let cl_bytes = assert_v14_2_roundtrip(&console_login.encode_tdf());
    assert_eq!(
        auth2::ConsoleLoginRequest::parse(&decode_tdf_root(&cl_bytes).unwrap()),
        console_login
    );

    let session_info = auth2::SessionInfo {
        is_first_console_login: true,
        blaze_user_id: 1001,
        is_first_login: false,
        session_key: "SKEY-42".to_string(),
        last_login_datetime: 1_700_000_000,
        email: "player@example.invalid".to_string(),
        persona_details: auth2::PersonaDetails {
            display_name: "PlayerOne".to_string(),
            persona_id: 1001,
            client_platform: v14_2::ClientPlatformType::Ps4.as_i32(),
            external_id: Some(987_654_321),
        },
        user_id: 3001,
    };
    let si_bytes = assert_v14_2_roundtrip(&session_info.encode_tdf());
    assert_eq!(
        auth2::SessionInfo::parse(&decode_tdf_root(&si_bytes).unwrap()),
        session_info
    );

    // ServerInstanceRequest (TDF + XML) & ServerInstanceInfo (TDF + XML)
    let si_req = redirector::ServerInstanceRequest {
        blaze_sdk_version: "14.2.1.1.0".into(),
        blaze_sdk_build_date: "2015-01-01".into(),
        client_name: "example-client".into(),
        client_type: 0,
        client_platform: v14_2::ClientPlatformType::Ps4.as_i32(),
        client_sku_id: "SKU-1".into(),
        client_version: "1.0".into(),
        dirty_sdk_version: "14.2.1.0.0".into(),
        environment: "prod".into(),
        first_party_id: std::borrow::Cow::Owned(TdfValue::unset_union()),
        client_locale: 0x656E_5553,
        service_name: "example-service".into(),
        platform: "ps4".into(),
        connection_profile: "standardSecure_v4".into(),
    };
    let req_bytes = assert_v14_2_roundtrip(&si_req.encode_tdf());
    let decoded_req_tdf = decode_tdf_root(&req_bytes).unwrap();
    assert_eq!(
        redirector::ServerInstanceRequest::parse(&decoded_req_tdf),
        si_req
    );
    let xml = format!(
        "<serverinstancerequest><name>{}</name><platform>{}</platform><connectionprofile>{}</connectionprofile><clientname>{}</clientname></serverinstancerequest>",
        si_req.service_name, si_req.platform, si_req.connection_profile, si_req.client_name
    );
    let xml_node = blaze_proto::rest::Xml2Decoder::parse(&xml).expect("parse xml");
    let from_xml = redirector::ServerInstanceRequest::from_xml(&xml_node);
    assert_eq!(from_xml.service_name, "example-service");
    assert_eq!(from_xml.platform, "ps4");
    assert_eq!(from_xml.connection_profile, "standardSecure_v4");

    let info = redirector::ServerInstanceInfo {
        hostname: "blaze14.example.invalid".to_string(),
        ip: Ipv4Addr::new(192, 0, 2, 10),
        port: 10071,
        secure: true,
        default_dns_addr: u32::from(Ipv4Addr::new(192, 0, 2, 10)),
        address_remaps: vec![redirector::AddressRemapEntry {
            dst_port: 10072,
            src_netmask: 0xffff_ff00,
            service_id: 1,
            src_ip: u32::from(Ipv4Addr::new(192, 0, 2, 10)),
            src_port: 10071,
        }],
        certificates: vec![b"CERT1".to_vec()],
        messages: vec!["ok".to_string()],
        name_remaps: vec![redirector::NameRemapEntry {
            dst_port: 443,
            service_id: 2,
            src_hostname: "old.example.invalid".to_string(),
            site_alias: "site-a".to_string(),
            src_port: 8443,
        }],
    };
    let info_tdf = info.encode_tdf();
    let info_bytes = assert_v14_2_roundtrip(&info_tdf);
    let parsed_info = redirector::ServerInstanceInfo::parse(&decode_tdf_root(&info_bytes).unwrap());
    assert_eq!(parsed_info.hostname, info.hostname);
    assert_eq!(parsed_info.ip, info.ip);
    assert_eq!(parsed_info.port, info.port);
    assert_eq!(parsed_info.address_remaps.len(), 1);
    assert_eq!(parsed_info.name_remaps.len(), 1);
    assert!(info.to_xml().contains("<serverinstanceinfo>"));

    // UserIdentification roundtrip
    let uid = us::UserIdentification {
        account_id: 3001,
        account_locale: 0x656E_5553,
        external_blob: vec![1, 2, 3],
        external_id: 987_654_321,
        blaze_id: 1001,
        name: "PlayerOne".to_string(),
        persona_namespace: "ps3".to_string(),
        origin_persona_id: 3001,
        pid_id: 3001,
    };
    let uid_bytes = assert_v14_2_roundtrip(&uid.encode_tdf());
    let uid_parsed = us::UserIdentification::parse(&decode_tdf_root(&uid_bytes).unwrap());
    assert_eq!(uid_parsed, uid);
}
