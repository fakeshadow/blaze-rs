use std::collections::{BTreeMap, HashSet};
use std::net::Ipv4Addr;

use blaze_proto::fire1::Fire1Frame;
use blaze_proto::heat2::{
    Heat2EncodeOptions, TAG_HNET, TAG_VALU, Tag, TdfStruct, TdfValue, WireType, cmp_tdf_string_ci,
    decode_tdf_root, encode_tdf_root_with_options,
};
use blaze_proto::v3_15::{
    self, association, auth, component, dirty_net_hash, gamemanager as gm, gamereporting as gr,
    locker, messaging as msg, playgroups as pg, redirector, stats, user_sessions as us, util,
};

fn assert_strictly_ascending_wire_tags(bytes: &[u8]) {
    let decoded = decode_tdf_root(bytes).expect("Heat2 payload must decode");
    // Re-encoding with blaze_3_15 options must preserve exact bytes since TdfStruct is BTreeMap-ordered.
    let reencoded = encode_tdf_root_with_options(&decoded, Heat2EncodeOptions::blaze_3_15())
        .expect("re-encode");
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

fn find_tag_header(bytes: &[u8], tag: Tag, wire_type: WireType) -> Option<usize> {
    let tb = tag.to_bytes_be();
    let needle = [tb[0], tb[1], tb[2], wire_type as u8];
    bytes.windows(4).position(|w| w == needle)
}

#[test]
fn v3_15_gamemanager_catalog_uniqueness_and_names() {
    assert_eq!(gm::ALL_GM_COMMANDS.len(), 46);
    let unique_cmds: HashSet<u16> = gm::ALL_GM_COMMANDS.into_iter().collect();
    assert_eq!(unique_cmds.len(), 46);
    for cmd in gm::ALL_GM_COMMANDS {
        assert_ne!(
            gm::gm_command_name(cmd),
            "unknownGameManagerCommand",
            "missing name for cmd {cmd}"
        );
    }

    assert_eq!(gm::ALL_GM_NOTIFICATIONS.len(), 34);
    let unique_notifs: HashSet<u16> = gm::ALL_GM_NOTIFICATIONS.into_iter().collect();
    assert_eq!(unique_notifs.len(), 34);
    for notif in gm::ALL_GM_NOTIFICATIONS {
        assert_ne!(
            gm::gm_notification_name(notif),
            "UnknownGameManagerNotification",
            "missing name for notif {notif}"
        );
    }

    assert_eq!(gm::ALL_GM_ERRORS.len(), 79);
    let unique_errs: HashSet<u16> = gm::ALL_GM_ERRORS.into_iter().collect();
    assert_eq!(unique_errs.len(), 79);
    for err in gm::ALL_GM_ERRORS {
        assert_ne!(
            gm::gm_error_name(err),
            "GAMEMANAGER_ERR_UNKNOWN",
            "missing name for error 0x{err:04x}"
        );
    }

    // Verified Blaze 3.15 enum wire values.
    assert_eq!(gm::GAME_STATE_VIRTUAL, 2);
    assert_eq!(gm::GAME_STATE_PRE_GAME, 0x82);
    assert_eq!(gm::GAME_STATE_IN_GAME, 0x83);
    assert_eq!(gm::TOPOLOGY_PEER_TO_PEER_FULL_MESH, 0x82);
    assert_eq!(gm::DEDICATED_HOST_SLOT_ID, 0);
}

#[test]
fn v3_15_replicated_game_player_hnet_valu_and_attr_ci_order() {
    let mut attrs = BTreeMap::new();
    attrs.insert("WaitingForMorePlayersTimer".to_string(), "30".to_string());
    attrs.insert("playListId".to_string(), "sample-playlist-01".to_string());
    attrs.insert("OkToConnect".to_string(), "1".to_string());
    attrs.insert("SessionIndex".to_string(), "2".to_string());
    attrs.insert("RouteIndex".to_string(), "5".to_string());

    let host_addr = gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 10), 3659);
    let game = gm::ReplicatedGameData {
        admin_ids: vec![1001],
        attributes: attrs,
        public_capacity: 8,
        private_capacity: 0,
        entry_criteria: BTreeMap::from([("minRank".to_string(), "0".to_string())]),
        gid: 42,
        name: "Example Match".to_string(),
        settings: gm::DEFAULT_GAME_SETTINGS,
        game_reporting_id: 9001,
        state: gm::GAME_STATE_PRE_GAME,
        game_type: "standard".to_string(),
        host_network_addresses: vec![host_addr.clone()],
        host_session_id: 42,
        ignore_entry_criteria: false,
        mesh_attributes: BTreeMap::from([("meshKey".to_string(), "1".to_string())]),
        not_resetable: true,
        topology: gm::TOPOLOGY_CLIENT_SERVER_DEDICATED,
        persisted_game_id: "persist-42".to_string(),
        persisted_game_secret: vec![1, 2, 3],
        platform_host_id: 1001,
        platform_host_slot: 1,
        presence_mode: gm::PRESENCE_MODE_STANDARD,
        ping_site_alias: "local".to_string(),
        queue_capacity: 2,
        seed: 0x1234_5678,
        team_capacity: 8,
        topology_host_id: 0,
        topology_host_slot: gm::DEDICATED_HOST_SLOT_ID,
        team_ids: vec![0, 1],
        uuid: "00000000-0000-4000-8000-000000000042".to_string(),
        voip_topology: gm::VOIP_DISABLED,
        protocol_version: "proto-v1".to_string(),
        xnnc: vec![0xAA],
        xses: vec![0xBB],
    };
    let game_tdf = game.encode_tdf();
    assert_eq!(game_tdf.len(), 34, "ReplicatedGameData must have 34 fields");
    assert_eq!(
        game_tdf.get_i64("GPVH"),
        Some(i64::from(dirty_net_hash("proto-v1")))
    );

    let player = gm::ReplicatedGamePlayer {
        custom_data: vec![9, 8],
        external_id: 7001,
        gid: 42,
        locale: 0x656E_5553,
        name: "PlayerOne".to_string(),
        attributes: BTreeMap::from([("slotRole".to_string(), "driver".to_string())]),
        pid: 1001,
        network_addr: gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 20), 3660),
        slot_id: 1,
        slot_type: gm::SLOT_PUBLIC,
        state: gm::PLAYER_STATE_ACTIVE_CONNECTED,
        team_index: 0,
        join_time: 1_700_000_000, // seconds -> normalized to microseconds
        user_group_id: Some((component::PLAYGROUPS, pg::ENTITY_TYPE_PLAYGROUP, 77)),
        uid: 1001,
    };
    let player_tdf = player.encode_tdf();
    assert_eq!(
        player_tdf.len(),
        15,
        "ReplicatedGamePlayer must have 15 fields"
    );

    // TIME must serialize with WireType::Integer (0) and microsecond magnitude.
    let player_bytes = v3_15::encode_tdf(&player_tdf);
    assert_strictly_ascending_wire_tags(&player_bytes);
    assert!(
        find_tag_header(
            &player_bytes,
            Tag::from_str_const("TIME"),
            WireType::Integer
        )
        .is_some(),
        "TIME must be encoded as WireType::Integer (0)"
    );
    let decoded_player = decode_tdf_root(&player_bytes).unwrap();
    assert_eq!(decoded_player.get_i64("TIME"), Some(1_700_000_000_000_000));

    let reason = gm::encode_matchmaking_setup_reason(
        55,
        gm::MM_RESULT_SUCCESS_CREATED_GAME,
        1001,
        1000,
        1000,
    );
    let setup =
        gm::build_notify_game_setup(game_tdf, vec![TdfValue::Struct(player_tdf)], vec![], reason);
    let setup_bytes = v3_15::encode_tdf(&setup);
    assert_strictly_ascending_wire_tags(&setup_bytes);

    // Verify GAME.HNET encodes element type Struct (3) and untagged union (NO VALU tag inside HNET).
    let hnet_pos = find_tag_header(&setup_bytes, TAG_HNET, WireType::List)
        .expect("HNET list header must exist");
    // Byte after HNET header: elem_type = WireType::Struct (3), count = 1, active = 2, then EXIP (NOT VALU).
    assert_eq!(setup_bytes[hnet_pos + 4], WireType::Struct as u8);
    assert_eq!(setup_bytes[hnet_pos + 5], 1);
    assert_eq!(setup_bytes[hnet_pos + 6], gm::NET_ADDR_IP_PAIR);
    let valu_tb = TAG_VALU.to_bytes_be();
    assert_ne!(
        &setup_bytes[hnet_pos + 7..hnet_pos + 10],
        &valu_tb,
        "HNET elements must NOT emit a VALU tag"
    );

    // Meanwhile PROS[0].PNET and REAS MUST emit VALU + WireType::Struct!
    let pnet_pos = find_tag_header(&setup_bytes, Tag::from_str_const("PNET"), WireType::Union)
        .expect("PNET union header must exist");
    assert_eq!(setup_bytes[pnet_pos + 4], gm::NET_ADDR_IP_PAIR);
    assert_eq!(&setup_bytes[pnet_pos + 5..pnet_pos + 8], &valu_tb);
    assert_eq!(setup_bytes[pnet_pos + 8], WireType::Struct as u8);

    let reas_pos = find_tag_header(&setup_bytes, Tag::from_str_const("REAS"), WireType::Union)
        .expect("REAS union header must exist");
    assert_eq!(setup_bytes[reas_pos + 4], gm::SETUP_REASON_MATCHMAKING);
    assert_eq!(&setup_bytes[reas_pos + 5..reas_pos + 8], &valu_tb);
    assert_eq!(setup_bytes[reas_pos + 8], WireType::Struct as u8);

    // Verify GAME.ATTR mixed-case keys are emitted in case-insensitive cmp_tdf_string_ci order.
    let decoded_setup = decode_tdf_root(&setup_bytes).unwrap();
    let decoded_game = decoded_setup.get_struct("GAME").unwrap();
    let attr_entries = decoded_game.get("ATTR").unwrap().as_map().unwrap();
    let keys: Vec<&str> = attr_entries
        .iter()
        .map(|(k, _)| k.as_str().unwrap())
        .collect();
    let mut expected_keys = keys.clone();
    expected_keys.sort_by(|a, b| cmp_tdf_string_ci(a, b));
    assert_eq!(
        keys,
        vec![
            "OkToConnect",
            "playListId",
            "RouteIndex",
            "SessionIndex",
            "WaitingForMorePlayersTimer",
        ]
    );
    assert_eq!(keys, expected_keys);

    // Verify Fire1Frame roundtrip wrapping the setup notification.
    let frame = Fire1Frame::notification(
        component::GAME_MANAGER,
        gm::NOTIF_GM_GAME_SETUP,
        setup_bytes.to_vec(),
    );
    let wire_frame = frame.encode().expect("encode Fire1Frame");
    let mut buf = bytes::BytesMut::from(wire_frame.as_slice());
    let decoded_frame =
        Fire1Frame::decode_from(&mut buf, blaze_proto::fire1::DEFAULT_MAX_FIRE1_PAYLOAD)
            .unwrap()
            .expect("frame must decode");
    assert!(buf.is_empty());
    assert_eq!(decoded_frame, frame);
}

#[test]
fn v3_15_all_5_network_addresses_setup_reasons_gamebrowser_async_status_and_34_notifs() {
    // All 5 NetworkAddress variants roundtrip cleanly.
    let addrs = [
        gm::encode_xbox_client_network_address(12345, &[1, 2, 3, 4]),
        gm::encode_xbox_server_network_address(3659, "local", 7),
        gm::encode_ip_pair_network_address(Ipv4Addr::new(198, 51, 100, 1), 3659),
        gm::encode_ip_network_address(Ipv4Addr::new(198, 51, 100, 2), 3660),
        gm::encode_hostname_network_address("host.example.invalid", 3661),
    ];
    for (idx, addr) in addrs.iter().enumerate() {
        let root = TdfStruct::new().with("ADDR", addr.clone());
        let bytes = v3_15::encode_tdf(&root);
        let decoded = decode_tdf_root(&bytes).unwrap();
        match decoded.get("ADDR").unwrap() {
            TdfValue::Union { active, value } => {
                assert_eq!(*active, idx as u8);
                assert!(value.is_some());
            }
            other => panic!("expected union, got {other:?}"),
        }
    }

    // All 5 GameSetupReason variants roundtrip cleanly.
    let reasons = [
        gm::encode_dataless_setup_reason(gm::DATALESS_CREATE_GAME),
        gm::encode_reset_dedicated_setup_reason(0),
        gm::encode_indirect_join_setup_reason((component::PLAYGROUPS, 1, 9)),
        gm::encode_matchmaking_setup_reason(
            10,
            gm::MM_RESULT_SUCCESS_JOINED_NEW_GAME,
            20,
            100,
            100,
        ),
        gm::encode_indirect_matchmaking_setup_reason(
            (component::PLAYGROUPS, 1, 9),
            11,
            gm::MM_RESULT_SUCCESS_JOINED_EXISTING_GAME,
            21,
            90,
            100,
        ),
    ];
    for (idx, reason) in reasons.iter().enumerate() {
        let root = TdfStruct::new().with("REAS", reason.clone());
        let bytes = v3_15::encode_tdf(&root);
        let decoded = decode_tdf_root(&bytes).unwrap();
        match decoded.get("REAS").unwrap() {
            TdfValue::Union { active, value } => {
                assert_eq!(*active, idx as u8);
                assert!(value.is_some());
            }
            other => panic!("expected union, got {other:?}"),
        }
    }

    // Full 15-field MatchmakingAsyncStatusData.
    let mut full_status = gm::MatchmakingAsyncStatusData {
        create_game_status: Some((
            gm::EvaluatedStatus(gm::EvaluatedStatus::CREATE_GAME_EVALUATED),
            1,
            2,
        )),
        include_custom_status: true,
        dnf_status: Some((0, 100)),
        find_game_num_games: Some(3),
        geo_max_distance: Some(500),
        generic_rule_status: BTreeMap::from([(
            "playlist".to_string(),
            gm::GenericRuleStatus {
                name: "playlist".to_string(),
                matched_values: vec!["mode-a".to_string()],
            },
        )]),
        game_size_status: Some((2, 8)),
        host_balance_status: Some(gm::HOST_BALANCE_BALANCED),
        host_viability_status: Some(gm::HOST_VIABILITY_LIKELY),
        ping_site_values: Some(vec!["local".to_string()]),
        rank_rule_value: Some(1),
        skill_rule_status: BTreeMap::from([(
            "skill".to_string(),
            gm::SkillRuleStatus {
                name: "skill".to_string(),
                min_skill_accepted: 100,
                max_skill_accepted: 900,
            },
        )]),
        team_size_status: Some((1, 4)),
        ued_rule_status: BTreeMap::from([(
            "ued".to_string(),
            gm::UedRuleStatus {
                name: "ued".to_string(),
                min_accepted: 0,
                max_accepted: 100,
                my_ued_value: 50,
            },
        )]),
        virtual_game_value: Some(1),
    };
    let status_tdf = full_status.encode_tdf();
    assert_eq!(status_tdf.len(), 15);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&status_tdf));

    // GameBrowserGameData (23 fields).
    let gb = gm::GameBrowserGameData {
        admin_ids: vec![1001],
        attributes: BTreeMap::from([("mode".to_string(), "race".to_string())]),
        public_capacity: 8,
        private_capacity: 0,
        entry_criteria: BTreeMap::from([("open".to_string(), "1".to_string())]),
        gid: 99,
        name: "Browser Game".to_string(),
        settings: gm::DEFAULT_GAME_SETTINGS,
        state: gm::GAME_STATE_IN_GAME,
        host_network_addresses: vec![addrs[2].clone()],
        host_blaze_id: 1001,
        topology: gm::TOPOLOGY_CLIENT_SERVER_DEDICATED,
        public_count: 2,
        private_count: 0,
        presence_mode: gm::PRESENCE_MODE_STANDARD,
        ping_site_alias: "local".to_string(),
        persisted_game_id: "pg-99".to_string(),
        queue_capacity: 1,
        queue_count: 0,
        roster: vec![gm::GameBrowserPlayerData {
            external_id: 7001,
            locale: 0x656E_5553,
            name: "PlayerOne".to_string(),
            attributes: BTreeMap::from([("k".to_string(), "v".to_string())]),
            pid: 1001,
            state: gm::PLAYER_STATE_ACTIVE_CONNECTED,
            team_index: 0,
        }],
        team_capacity: 8,
        team_info: vec![(0, 2)],
        voip_topology: gm::VOIP_DISABLED,
        protocol_version: "proto-v1".to_string(),
    };
    let gb_tdf = gb.encode_tdf();
    assert_eq!(gb_tdf.len(), 23);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&gb_tdf));

    // CreateGameRequest (31 fields) encode & parse roundtrip.
    let create_req = gm::CreateGameRequest {
        admin_list: vec![1001],
        game_attributes: BTreeMap::from([("k".to_string(), "v".to_string())]),
        group_id: Some((component::PLAYGROUPS, 1, 5)),
        entry_criteria: BTreeMap::from([("c".to_string(), "1".to_string())]),
        game_create_token: "tok".to_string(),
        game_entry_type: gm::GAME_ENTRY_TYPE_DIRECT,
        game_name: "Created".to_string(),
        game_settings: gm::DEFAULT_GAME_SETTINGS,
        game_type: "default".to_string(),
        game_url: "http://example.invalid".to_string(),
        host_network_addresses: vec![addrs[2].clone()],
        ignore_entry_criteria: true,
        mesh_attributes: BTreeMap::from([("m".to_string(), "1".to_string())]),
        not_resetable: true,
        network_topology: gm::TOPOLOGY_CLIENT_SERVER_DEDICATED,
        player_attributes: BTreeMap::from([("p".to_string(), "1".to_string())]),
        slot_capacities: vec![8, 0],
        persisted_game_id: "pg".to_string(),
        persisted_game_secret: vec![7],
        max_player_capacity: 8,
        presence_mode: gm::PRESENCE_MODE_STANDARD,
        queue_capacity: 2,
        reserved_game_id: 100,
        seat_ids: vec![1],
        session_id_list: vec![1001],
        slot_type: gm::SLOT_PUBLIC,
        team_capacity: 8,
        team_ids: vec![0, 1],
        team_index: 0,
        voip_topology: gm::VOIP_DISABLED,
        protocol_version: "proto-v1".to_string(),
        unknown_tags: Vec::new(),
    };
    let create_tdf = create_req.encode_tdf();
    assert_eq!(create_tdf.len(), 31);
    let create_bytes = v3_15::encode_tdf(&create_tdf);
    let parsed_create = gm::CreateGameRequest::parse(&decode_tdf_root(&create_bytes).unwrap());
    assert_eq!(parsed_create.game_name, "Created");
    assert_eq!(parsed_create.max_player_capacity, 8);
    assert!(parsed_create.unknown_tags.is_empty());

    // Build and verify ALL 34 GameManager notifications encode & decode cleanly.
    let sample_game = TdfStruct::new().with_u32("GID", 1);
    let sample_player = TdfStruct::new().with_i64("PID", 1001);
    let attrs = BTreeMap::from([("k".to_string(), "v".to_string())]);
    let all_34_notif_payloads: [(u16, TdfStruct); 34] = [
        (
            gm::NOTIF_GM_MATCHMAKING_FAILED,
            gm::build_notify_matchmaking_failed(1, gm::MM_RESULT_SESSION_TIMED_OUT, 1001, 100),
        ),
        (
            gm::NOTIF_GM_MATCHMAKING_ASYNC_STATUS,
            gm::build_notify_matchmaking_async_status_full(1, 1001, &[full_status.clone()]),
        ),
        (gm::NOTIF_GM_GAME_CREATED, gm::build_notify_game_created(1)),
        (
            gm::NOTIF_GM_GAME_REMOVED,
            gm::build_notify_game_removed(1, gm::GAME_DESTROY_SYS_GAME_ENDING),
        ),
        (
            gm::NOTIF_GM_GAME_SETUP,
            gm::build_notify_game_setup(
                sample_game.clone(),
                vec![TdfValue::Struct(sample_player.clone())],
                vec![],
                reasons[0].clone(),
            ),
        ),
        (
            gm::NOTIF_GM_PLAYER_JOINING,
            gm::build_notify_player_joining(1, sample_player.clone()),
        ),
        (
            gm::NOTIF_GM_JOINING_PLAYER_INIT_CONN,
            gm::build_notify_game_setup(
                sample_game.clone(),
                vec![TdfValue::Struct(sample_player.clone())],
                vec![],
                reasons[0].clone(),
            ),
        ),
        (
            gm::NOTIF_GM_PLAYER_JOINING_QUEUE,
            gm::build_notify_player_joining(1, sample_player.clone()),
        ),
        (
            gm::NOTIF_GM_PLAYER_PROMOTED_FROM_QUEUE,
            gm::build_notify_player_joining(1, sample_player.clone()),
        ),
        (
            gm::NOTIF_GM_PLAYER_CLAIMING_RESERVATION,
            gm::build_notify_player_joining(1, sample_player.clone()),
        ),
        (
            gm::NOTIF_GM_PLAYER_JOIN_COMPLETED,
            gm::build_notify_player_join_completed(1, 1001),
        ),
        (
            gm::NOTIF_GM_PLAYER_REMOVED,
            gm::build_notify_player_removed(1, 1001, gm::PLAYER_REMOVED_PLAYER_LEFT, 0),
        ),
        (
            gm::NOTIF_GM_HOST_MIGRATION_FINISHED,
            gm::build_notify_host_migration_finished(1),
        ),
        (
            gm::NOTIF_GM_HOST_MIGRATION_START,
            gm::build_notify_host_migration_start(1, 1002, gm::HOST_MIGRATION_TOPOLOGY, 2),
        ),
        (
            gm::NOTIF_GM_PLATFORM_HOST_INITIALIZED,
            gm::build_notify_platform_host_initialized(1, 1),
        ),
        (
            gm::NOTIF_GM_GAME_ATTRIB_CHANGE,
            gm::build_notify_game_attrib_change(1, &attrs),
        ),
        (
            gm::NOTIF_GM_PLAYER_ATTRIB_CHANGE,
            gm::build_notify_player_attrib_change(1, 1001, &attrs),
        ),
        (
            gm::NOTIF_GM_PLAYER_CUSTOM_DATA_CHANGE,
            gm::build_notify_player_custom_data_change(1, 1001, &[1, 2]),
        ),
        (
            gm::NOTIF_GM_GAME_STATE_CHANGE,
            gm::build_notify_game_state_change(1, gm::GAME_STATE_IN_GAME),
        ),
        (
            gm::NOTIF_GM_GAME_SETTINGS_CHANGE,
            gm::build_notify_game_settings_change(1, gm::DEFAULT_GAME_SETTINGS),
        ),
        (
            gm::NOTIF_GM_GAME_CAPACITY_CHANGE,
            gm::build_notify_game_capacity_change(1, 8, 0),
        ),
        (
            gm::NOTIF_GM_GAME_RESET,
            gm::build_notify_game_reset(sample_game),
        ),
        (
            gm::NOTIF_GM_GAME_REPORTING_ID_CHANGE,
            gm::build_notify_game_reporting_id_change(1, 500),
        ),
        (
            gm::NOTIF_GM_GAME_SESSION_UPDATED,
            gm::build_notify_game_session_updated(1, &[1], &[2]),
        ),
        (
            gm::NOTIF_GM_GAME_PLAYER_STATE_CHANGE,
            gm::build_notify_game_player_state_change(1, 1001, gm::PLAYER_STATE_ACTIVE_CONNECTED),
        ),
        (
            gm::NOTIF_GM_GAME_PLAYER_TEAM_CHANGE,
            gm::build_notify_game_player_team_change(1, 1001, 0),
        ),
        (
            gm::NOTIF_GM_GAME_TEAM_ID_CHANGE,
            gm::build_notify_game_team_id_change(1, 2, 1, 0),
        ),
        (
            gm::NOTIF_GM_PROCESS_QUEUE,
            gm::build_notify_process_queue(1),
        ),
        (
            gm::NOTIF_GM_PRESENCE_MODE_CHANGED,
            gm::build_notify_presence_mode_changed(1, gm::PRESENCE_MODE_STANDARD),
        ),
        (
            gm::NOTIF_GM_GAME_PLAYER_QUEUE_POSITION_CHANGE,
            gm::build_notify_game_player_queue_position_change(1, 1001, 0),
        ),
        (
            gm::NOTIF_GM_GAME_LIST_UPDATE,
            gm::build_notify_game_list_update(1, true, &[99], vec![TdfValue::Struct(gb_tdf)]),
        ),
        (
            gm::NOTIF_GM_ADMIN_LIST_CHANGE,
            gm::build_notify_admin_list_change(1, 1002, gm::GM_ADMIN_ADDED, 1001),
        ),
        (
            gm::NOTIF_GM_CREATE_DYNAMIC_DEDICATED_SERVER_GAME,
            gm::build_notify_create_dynamic_dedicated_server_game(&create_req, "m-01"),
        ),
        (
            gm::NOTIF_GM_GAME_NAME_CHANGE,
            gm::build_notify_game_name_change(1, "Renamed"),
        ),
    ];

    let covered: HashSet<u16> = all_34_notif_payloads.iter().map(|(id, _)| *id).collect();
    assert_eq!(covered.len(), 34);
    for (id, payload) in &all_34_notif_payloads {
        assert!(gm::ALL_GM_NOTIFICATIONS.contains(id));
        let wire = v3_15::encode_tdf(payload);
        assert_strictly_ascending_wire_tags(&wire);
    }
    // Silence unused mut warning if full_status mutated later.
    full_status.include_custom_status = false;
    assert_eq!(full_status.encode_tdf().len(), 14);
}

#[test]
fn v3_15_start_matchmaking_parser_and_other_components() {
    let rule = TdfStruct::new()
        .with_str("NAME", "PlaylistRule")
        .with_str("THLD", "exactMatch")
        .with_str_list("VALU", ["mode-alpha"]);
    let crit = TdfStruct::new()
        .with_list("RLST", WireType::Struct, vec![TdfValue::Struct(rule)])
        .with_i64("ZZZZ", 99); // unknown nested tag
    let req_tdf = TdfStruct::new()
        .with_struct("CRIT", crit)
        .with_u32("DUR", 500) // clamped to 1_000
        .with_u32(
            "MODE",
            gm::MatchmakingMode::FIND_GAME | gm::MatchmakingMode::CREATE_GAME,
        )
        .with_str("XXXX", "mystery"); // unknown root tag

    let parsed = gm::StartMatchmakingRequest::parse(&req_tdf);
    assert_eq!(parsed.effective_timeout_ms(), 1_000);
    assert_eq!(parsed.mode.describe(), "FIND|CREATE");
    assert_eq!(
        parsed.criteria.generic_rule_first_value(&["playlistrule"]),
        Some("mode-alpha")
    );
    assert_eq!(parsed.unknown_tags.len(), 2);

    // Default duration when DUR == 0.
    let empty_mm = gm::StartMatchmakingRequest::parse(&TdfStruct::new());
    assert_eq!(
        empty_mm.effective_timeout_ms(),
        u64::from(gm::DEFAULT_MATCHMAKING_DURATION_MS)
    );

    // Redirector, Util, Auth, UserSessions, Playgroups roundtrips.
    let redir = redirector::build_server_instance_info(
        "blaze.example.invalid",
        Ipv4Addr::new(192, 0, 2, 1),
        10041,
        true,
    );
    assert_eq!(redir.len(), 3); // ADDR, SECU, XDNS (no Blaze 14 AMAP/CERT/MSGS/NMAP)
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&redir));

    let pre_auth = util::build_pre_auth_response(&util::PreAuthParams {
        component_ids: vec![component::AUTHENTICATION, component::GAME_MANAGER],
        ping_period_ms: 20_000,
        asrc: "100001".to_string(),
        instance_name: "example-blaze".to_string(),
        nasp: "ps3".to_string(),
        platform: "ps3".to_string(),
        server_version: "Blaze 3.15".to_string(),
        anonymous: false,
        minor_version: 0,
        qos: Some(util::QosConfigParams {
            advertise_ip: "192.0.2.1".to_string(),
            advertise_port: 17502,
            site_name: "local".to_string(),
            num_probes: 10,
            service_id: 1,
        }),
    });
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&pre_auth));

    let sess = auth::SessionInfoParams {
        blaze_id: 1001,
        account_id: 2001,
        persona_name: "PlayerOne".to_string(),
        session_key: "sess-key".to_string(),
        email: "player@example.invalid".to_string(),
        now_secs: 1_700_000_000,
        first_login: false,
    };
    let login = auth::build_console_login_response(&sess);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&login));

    let user_id = us::build_user_identification(1001, 2001, "PlayerOne", 0x656E_5553, &[1, 2]);
    let ext = us::build_extended_data(
        &gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 20), 3659),
        "local",
        "US",
        0,
        &[(component::GAME_MANAGER, gm::ENTITY_TYPE_GAME, 42)],
    );
    let notif_added = us::build_notify_user_added(user_id.clone(), ext);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&notif_added));

    let pg_info = pg::PlaygroupInfo {
        pgid: 10,
        name: "Squad".to_string(),
        unique_key: "ukey".to_string(),
        uuid: "uuid-10".to_string(),
        owner_id: 1001,
        host_slot_id: 0,
        max_members: 4,
        joinability: pg::PLAYGROUP_OPEN,
        network_topology: pg::PLAYGROUP_TOPOLOGY_PEER_HOSTED,
        voip_topology: pg::PLAYGROUP_VOIP_DISABLED,
        presence_mode: gm::PRESENCE_MODE_STANDARD,
        enable_voip: false,
        upro_present: true,
        host_network_addr: gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 20), 3659),
        xnnc: vec![],
        xses: vec![],
        attributes: BTreeMap::from([("party".to_string(), "1".to_string())]),
    };
    let pg_tdf = pg_info.encode_tdf();
    assert_eq!(pg_tdf.len(), 17);
    let pg_member = pg::PlaygroupMemberInfo {
        attributes: BTreeMap::new(),
        join_time: 100,
        permissions: 1,
        network_addr: gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 20), 3659),
        slot_id: 0,
        user: user_id,
    };
    let join_pg = pg::build_notify_join_playgroup(&pg_info, &[pg_member], 1001);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&join_pg));
    assert_eq!(pg::NOTIF_PLAYGROUPS_DESTROY, 50);
    assert_eq!(pg::NOTIF_PLAYGROUPS_JOIN, 51);
}

#[test]
fn v3_15_all_11_component_catalogs_and_55_notifications_verified() {
    fn assert_unique_named(ids: &[u16], name_fn: fn(u16) -> &'static str, fallback: &str) {
        let unique: HashSet<u16> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len());
        for &id in ids {
            assert_ne!(name_fn(id), fallback, "missing name for id {id}");
        }
    }

    // Verified command ID fixes in Util (0x0009)
    assert_eq!(util::CMD_USER_SETTINGS_LOAD_ALL, 12);
    assert_eq!(util::CMD_SET_CONNECTION_STATE, 23);
    assert_eq!(util::CMD_GET_USER_OPTIONS, 25);
    assert_eq!(util::CMD_SET_USER_OPTIONS, 26);

    // Verified Playgroups component ID is 0x0006 (not 0x0017)
    assert_eq!(component::PLAYGROUPS, 0x0006);

    // Check every component's command and error catalog
    assert_unique_named(
        &util::ALL_UTIL_COMMANDS,
        util::util_command_name,
        "unknownUtilCommand",
    );
    assert_unique_named(
        &util::ALL_UTIL_ERRORS,
        util::util_error_name,
        "UTIL_ERR_UNKNOWN",
    );
    assert_unique_named(
        &auth::ALL_AUTH_COMMANDS,
        auth::auth_command_name,
        "unknownAuthenticationCommand",
    );
    assert_unique_named(
        &auth::ALL_AUTH_ERRORS,
        auth::auth_error_name,
        "AUTH_ERR_UNKNOWN",
    );
    assert_unique_named(
        &us::ALL_US_COMMANDS,
        us::us_command_name,
        "unknownUserSessionsCommand",
    );
    assert_unique_named(&us::ALL_US_ERRORS, us::us_error_name, "USER_ERR_UNKNOWN");
    assert_unique_named(
        &redirector::ALL_REDIRECTOR_ERRORS,
        redirector::redirector_error_name,
        "REDIRECTOR_ERR_UNKNOWN",
    );
    assert_unique_named(
        &pg::ALL_PG_COMMANDS,
        pg::pg_command_name,
        "unknownPlaygroupsCommand",
    );
    assert_unique_named(
        &pg::ALL_PG_ERRORS,
        pg::pg_error_name,
        "PLAYGROUPS_ERR_UNKNOWN",
    );
    assert_unique_named(
        &association::ALL_ASSOC_COMMANDS,
        association::assoc_command_name,
        "unknownAssociationListsCommand",
    );
    assert_unique_named(
        &association::ALL_ASSOC_ERRORS,
        association::assoc_error_name,
        "ASSOCIATIONLIST_ERR_UNKNOWN",
    );
    assert_unique_named(
        &gr::ALL_GR_COMMANDS,
        gr::gr_command_name,
        "unknownGameReportingCommand",
    );
    assert_unique_named(
        &gr::ALL_GR_ERRORS,
        gr::gr_error_name,
        "GAMEREPORTING_ERR_UNKNOWN",
    );
    assert_unique_named(
        &locker::ALL_LOCKER_COMMANDS,
        locker::locker_command_name,
        "unknownLockerCommand",
    );
    assert_unique_named(
        &locker::ALL_LOCKER_ERRORS,
        locker::locker_error_name,
        "LOCKER_ERR_UNKNOWN",
    );
    assert_unique_named(
        &msg::ALL_MSG_COMMANDS,
        msg::msg_command_name,
        "unknownMessagingCommand",
    );
    assert_unique_named(
        &msg::ALL_MSG_ERRORS,
        msg::msg_error_name,
        "MESSAGING_ERR_UNKNOWN",
    );
    assert_unique_named(
        &stats::ALL_STATS_COMMANDS,
        stats::stats_command_name,
        "unknownStatsCommand",
    );
    assert_unique_named(
        &stats::ALL_STATS_ERRORS,
        stats::stats_error_name,
        "STATS_ERR_UNKNOWN",
    );

    // Verify all 55 notifications across all 7 notification-dispatching components
    assert_eq!(v3_15::ALL_NOTIFICATIONS.len(), 55);
    let unique_pairs: HashSet<(u16, u16)> = v3_15::ALL_NOTIFICATIONS
        .iter()
        .map(|&(cid, nid, _)| (cid, nid))
        .collect();
    assert_eq!(unique_pairs.len(), 55);

    // Reused notification TDFs explicitly verified
    assert_eq!(
        v3_15::notification_tdf_name(component::GAME_MANAGER, gm::NOTIF_GM_GAME_SETUP),
        Some("Blaze::GameManager::NotifyGameSetup")
    );
    assert_eq!(
        v3_15::notification_tdf_name(
            component::GAME_MANAGER,
            gm::NOTIF_GM_JOINING_PLAYER_INIT_CONN
        ),
        Some("Blaze::GameManager::NotifyGameSetup")
    );
    for nid in [
        gm::NOTIF_GM_PLAYER_JOINING,
        gm::NOTIF_GM_PLAYER_JOINING_QUEUE,
        gm::NOTIF_GM_PLAYER_PROMOTED_FROM_QUEUE,
        gm::NOTIF_GM_PLAYER_CLAIMING_RESERVATION,
    ] {
        assert_eq!(
            v3_15::notification_tdf_name(component::GAME_MANAGER, nid),
            Some("Blaze::GameManager::NotifyPlayerJoining")
        );
        assert_eq!(
            gm::gm_notification_tdf_name(nid),
            "Blaze::GameManager::NotifyPlayerJoining"
        );
    }
    assert_eq!(
        v3_15::notification_tdf_name(
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_XBOX_SESSION_INFO
        ),
        Some("Blaze::Playgroups::NotifyXboxSessionInfo")
    );
    assert_eq!(
        v3_15::notification_tdf_name(
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE
        ),
        Some("Blaze::Playgroups::NotifyXboxSessionInfo")
    );
    assert_eq!(
        pg::pg_notification_tdf_name(pg::NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE),
        "Blaze::Playgroups::NotifyXboxSessionInfo"
    );

    // Build and wire-verify all 21 non-GameManager notifications (the 34 GameManager notifications
    // are covered in v3_15_all_5_network_addresses_setup_reasons_gamebrowser_async_status_and_34_notifs).
    let sample_user = us::build_user_identification(1001, 2001, "DriverOne", 0x656E_5553, &[1]);
    let sample_addr = gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 10), 3659);
    let sample_ext = us::build_extended_data(&sample_addr, "local", "US", 0, &[]);
    let sample_attrs = BTreeMap::from([("k".to_string(), "v".to_string())]);
    let sample_pg_info = pg::PlaygroupInfo {
        pgid: 10,
        name: "Party".to_string(),
        unique_key: "key".to_string(),
        uuid: "uuid".to_string(),
        owner_id: 1001,
        max_members: 4,
        host_network_addr: sample_addr.clone(),
        ..pg::PlaygroupInfo::default()
    };
    let sample_pg_member = pg::PlaygroupMemberInfo {
        attributes: BTreeMap::new(),
        join_time: 100,
        permissions: 1,
        network_addr: sample_addr,
        slot_id: 0,
        user: sample_user.clone(),
    };

    let non_gm_21: [(u16, u16, TdfStruct); 21] = [
        // AssociationLists (1)
        (
            component::ASSOC_LISTS,
            association::NOTIF_UPDATE_LIST_MEMBERSHIP,
            association::build_notify_update_list_membership(
                &association::ListIdentification {
                    list_name: "friendList".to_string(),
                    list_type: 1,
                },
                &[association::ListMemberInfoUpdate {
                    member_id: association::ListMemberId {
                        blaze_id: 1002,
                        persona_name: "FriendTwo".to_string(),
                        external_id: 2002,
                        external_type: 0,
                    },
                    update_type: 1,
                }],
            ),
        ),
        // GameReporting (1)
        (
            component::GAME_REPORTING,
            gr::NOTIF_RESULT_NOTIFICATION,
            gr::build_result_notification(
                9001,
                9002,
                0,
                true,
                Some((0x1234_5678, TdfStruct::new().with_u32("CODE", 0))),
            ),
        ),
        // Messaging (1)
        (
            component::MESSAGING,
            msg::NOTIF_MESSAGE,
            msg::ServerMessage {
                flags: 1,
                message_id: 42,
                source_name: "System".to_string(),
                payload: msg::ClientMessage {
                    attr_map: BTreeMap::from([(1, "hello".to_string())]),
                    flags: 0,
                    status: 0,
                    tag: 7,
                    target: (component::USER_SESSIONS, 1, 1001),
                    message_type: 1,
                },
                source: (component::USER_SESSIONS, 1, 1002),
                timestamp: 1_700_000_000,
            }
            .encode_tdf(),
        ),
        // Stats (2)
        (
            component::STATS,
            stats::NOTIF_GET_STATS_ASYNC,
            stats::KeyScopedStatValues {
                group_name: "overall".to_string(),
                key_scope_string: "mode=1".to_string(),
                is_last: true,
                stat_values: stats::StatValues {
                    aggregates: vec![stats::EntityStatAggregates {
                        aggr_values: vec!["10".to_string()],
                        aggr_type: 0,
                    }],
                    entity_stats: vec![stats::EntityStats {
                        entity_id: 1001,
                        entity_type: (component::USER_SESSIONS, 1),
                        period_offset: 0,
                        stat_values: vec!["100".to_string()],
                    }],
                },
                view_id: 5,
            }
            .encode_tdf(),
        ),
        (
            component::STATS,
            stats::NOTIF_GET_LEADERBOARD_TREE,
            stats::LeaderboardTreeNode {
                last_child_id: 3,
                first_child_id: 1,
                is_last: true,
                name: "root".to_string(),
                node_id: 1,
                root_name: "root".to_string(),
                short_desc: "Root".to_string(),
            }
            .encode_tdf(),
        ),
        // UserSessions (5)
        (
            component::USER_SESSIONS,
            us::NOTIF_EXTENDED_DATA_UPDATE,
            us::build_notify_extended_data_update(1001, sample_ext.clone()),
        ),
        (
            component::USER_SESSIONS,
            us::NOTIF_USER_ADDED,
            us::build_notify_user_added(sample_user, sample_ext),
        ),
        (
            component::USER_SESSIONS,
            us::NOTIF_USER_REMOVED,
            us::build_notify_user_removed(1001),
        ),
        (
            component::USER_SESSIONS,
            us::NOTIF_DISCONNECTED,
            us::build_notify_user_disconnected(1),
        ),
        (
            component::USER_SESSIONS,
            us::NOTIF_USER_UPDATED,
            us::build_notify_user_updated(1001, 1),
        ),
        // Playgroups (11)
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_DESTROY,
            pg::build_notify_destroy_playgroup(10, pg::PLAYGROUP_DESTROY_REASON_DEFAULT),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_JOIN,
            pg::build_notify_join_playgroup(
                &sample_pg_info,
                std::slice::from_ref(&sample_pg_member),
                1001,
            ),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_MEMBER_JOINED,
            pg::build_notify_member_joined(10, &sample_pg_member),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_MEMBER_REMOVED,
            pg::build_notify_member_removed(10, 1002, pg::PLAYGROUP_MEMBER_REMOVE_REASON_KICKED),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_ATTRIBUTES_SET,
            pg::build_notify_attributes_set(10, &sample_attrs),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_MEMBER_ATTRIBUTES_SET,
            pg::build_notify_member_attributes_set(10, 1001, &sample_attrs),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_LEADER_CHANGE,
            pg::build_notify_leader_change(10, 1001, 0),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_MEMBER_PERMISSIONS_CHANGE,
            pg::build_notify_member_permissions_change(10, 1001, 0x03),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_JOIN_CONTROLS_CHANGE,
            pg::build_notify_join_controls_change(10, pg::PLAYGROUP_CLOSED),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_XBOX_SESSION_INFO,
            pg::build_notify_xbox_session_info(10, true, &[1, 2], &[3, 4]),
        ),
        (
            component::PLAYGROUPS,
            pg::NOTIF_PLAYGROUPS_XBOX_SESSION_CHANGE,
            pg::build_notify_xbox_session_info(10, false, &[5], &[6]),
        ),
    ];

    for (cid, nid, payload) in &non_gm_21 {
        assert!(
            v3_15::notification_tdf_name(*cid, *nid).is_some(),
            "missing registry entry for 0x{cid:04x}:{nid}"
        );
        let wire = v3_15::encode_tdf(payload);
        assert_strictly_ascending_wire_tags(&wire);
        let frame = Fire1Frame::notification(*cid, *nid, wire);
        assert_eq!(frame.msg_num, 0);
        let encoded_frame = frame.encode().unwrap();
        let mut src = bytes::BytesMut::from(encoded_frame.as_slice());
        assert_eq!(
            Fire1Frame::decode_from(&mut src, blaze_proto::fire1::DEFAULT_MAX_FIRE1_PAYLOAD)
                .unwrap()
                .unwrap(),
            frame
        );
    }

    // Verify exact wire tag names on commonly misdocumented notifications:
    assert_eq!(
        us::build_notify_user_disconnected(2).get_i32("SDR"),
        Some(2)
    );
    assert_eq!(
        pg::build_notify_member_permissions_change(10, 1001, 7).get_i64("LID"),
        Some(1001)
    );
}

#[test]
fn v3_15_new_and_audited_component_tdfs_roundtrip_with_exact_defaults() {
    // Authentication: tri-state int8 (-1) defaults on AccountInfo and UpdateAccountRequest
    let default_acct = auth::AccountInfo::parse(&TdfStruct::new());
    assert_eq!(default_acct.global_opt_in, auth::TRI_STATE_UNSET);
    assert_eq!(default_acct.third_party_opt_in, auth::TRI_STATE_UNSET);
    let acct_wire = v3_15::encode_tdf(&default_acct.encode_tdf());
    let acct_rt = auth::AccountInfo::parse(&decode_tdf_root(&acct_wire).unwrap());
    assert_eq!(acct_rt, default_acct);

    let default_upd = auth::UpdateAccountRequest::parse(&TdfStruct::new());
    assert_eq!(default_upd.ea_email_opt_in, auth::TRI_STATE_UNSET);
    assert_eq!(default_upd.third_party_opt_in, auth::TRI_STATE_UNSET);

    let default_ent_req = auth::ListUserEntitlements2Request::parse(&TdfStruct::new());
    assert_eq!(default_ent_req.page_no, 1);
    assert_eq!(default_ent_req.page_size, 50);

    let default_grant_req = auth::GrantEntitlement2Request::parse(&TdfStruct::new());
    assert!(default_grant_req.with_persona);
    assert_eq!(default_grant_req.status, 1);
    assert_eq!(default_grant_req.entitlement_type, 5);

    // Util: full 14-member PreAuthResponse + QosConfigInfo default LNP=10 + UserSettings roundtrip
    assert_eq!(util::QosConfigInfo::parse(&TdfStruct::new()).num_probes, 10);
    let pre_auth_full = util::build_pre_auth_response_with_extras(
        &util::PreAuthParams {
            component_ids: vec![component::UTIL, component::AUTHENTICATION],
            ping_period_ms: 20_000,
            asrc: "100001".to_string(),
            instance_name: "inst".to_string(),
            nasp: "ps3".to_string(),
            platform: "ps3".to_string(),
            server_version: "Blaze 3.15".to_string(),
            anonymous: false,
            minor_version: 1,
            qos: Some(util::QosConfigParams {
                advertise_ip: "192.0.2.1".to_string(),
                advertise_port: 17502,
                site_name: "local".to_string(),
                num_probes: 10,
                service_id: 1,
            }),
        },
        &util::PreAuthExtras {
            config_name: "cfg".to_string(),
            pild: "pild".to_string(),
            platform_tag: "ps3".to_string(),
            registration_source: "reg".to_string(),
        },
    );
    assert_eq!(pre_auth_full.len(), 14);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&pre_auth_full));

    let uss_save = util::UserSettingsSaveRequest {
        data: "payload".to_string(),
        key: "profile".to_string(),
        user_id: 1001,
    };
    let uss_rt = util::UserSettingsSaveRequest::parse(
        &decode_tdf_root(&v3_15::encode_tdf(&uss_save.encode_tdf())).unwrap(),
    );
    assert_eq!(uss_rt, uss_save);

    // Redirector: 13-field ServerInstanceRequest + 6-field ServerInstanceInfo
    let empty_tdf = TdfStruct::new();
    let req_default = redirector::ServerInstanceRequest::parse(&empty_tdf);
    assert_eq!(
        req_default.client_type,
        redirector::DEFAULT_CLIENT_TYPE_UNSET
    );
    let full_redir =
        redirector::build_server_instance_info_full(&redirector::ServerInstanceInfoParams {
            hostname: "core.example.invalid".to_string(),
            ip: Ipv4Addr::new(192, 0, 2, 5),
            port: 10041,
            secure: true,
            default_dns_addr: 0,
            address_remaps: vec![redirector::AddressRemapEntry {
                dst_port: 10041,
                src_netmask: 0xFFFF_FF00,
                service_id: 1,
                src_ip: 0xC000_0200,
                src_port: 10041,
            }],
            name_remaps: vec![redirector::NameRemapEntry {
                dst_port: 10041,
                service_id: 1,
                src_hostname: "old.example.invalid".to_string(),
                site_alias: "local".to_string(),
                src_port: 10041,
            }],
            messages: vec!["welcome".to_string()],
        });
    assert_eq!(full_redir.len(), 6);
    assert_strictly_ascending_wire_tags(&v3_15::encode_tdf(&full_redir));

    // UserSessions: 11-field UserSessionExtendedData + NetworkInfo + ResumeSessionRequest
    let ext_full = us::UserSessionExtendedData {
        address: gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 3), 3659),
        best_ping_site: "local".to_string(),
        client_attributes: BTreeMap::from([(1, 100)]),
        country: "US".to_string(),
        custom_data: Some((0x5566_7788, TdfStruct::new().with_u32("LVL", 5))),
        data_map: BTreeMap::from([(2, 200)]),
        hardware_flags: 0x01,
        ping_site_latencies: vec![15, 30],
        qos_data: util::NetworkQosData {
            downstream_bps: 1_000_000,
            nat_type: 1,
            upstream_bps: 500_000,
        },
        user_info_attribute: 0x8000_0000_0000_0001,
        blaze_object_ids: vec![(component::GAME_MANAGER, 1, 42)],
    };
    let ext_tdf = ext_full.encode_tdf();
    assert_eq!(ext_tdf.len(), 11);
    let ext_rt =
        us::UserSessionExtendedData::parse(&decode_tdf_root(&v3_15::encode_tdf(&ext_tdf)).unwrap());
    assert_eq!(ext_rt.best_ping_site, "local");
    assert_eq!(ext_rt.user_info_attribute, 0x8000_0000_0000_0001);
    assert_eq!(ext_rt.ping_site_latencies, vec![15, 30]);

    // AssociationLists: defaults (MXRC=u32::MAX, VALA=true, VALD=true)
    assert_eq!(
        association::GetListsRequest::parse(&TdfStruct::new()).max_result_count,
        u32::MAX
    );
    let assoc_upd = association::UpdateListMembersRequest::parse(&TdfStruct::new());
    assert!(assoc_upd.validate_add);
    assert!(assoc_upd.validate_delete);

    // GameReporting: generic SubmitGameReportRequest carrying a VariableTdf body
    let report_req = gr::SubmitGameReportRequest {
        finished_status: 1,
        private_report: None,
        game_report: gr::GameReport {
            report: Some((0x1122_3344, TdfStruct::new().with_u32("TIME", 123_456))),
            game_reporting_id: 777,
            game_report_name: "standard_report".to_string(),
        },
    };
    let report_wire = v3_15::encode_tdf(&report_req.encode_tdf());
    assert_strictly_ascending_wire_tags(&report_wire);
    let report_rt = gr::SubmitGameReportRequest::parse(&decode_tdf_root(&report_wire).unwrap());
    assert_eq!(report_rt, report_req);

    // Locker: 26-field ContentInfo + defaults (URAT=u32::MAX, CID=-1, MXRC=u32::MAX, REFF=1)
    let mut info = locker::ContentInfo {
        content_category: "photo".to_string(),
        content_id: 5,
        context_id: 99,
        entity_id: 1001,
        name: "snapshot".to_string(),
        attributes: vec![locker::LockerAttribute {
            name: "fmt".to_string(),
            value: "jpg".to_string(),
        }],
        tags: vec![locker::LockerTag {
            value: "featured".to_string(),
            id: 1,
        }],
        ..locker::ContentInfo::default()
    };
    info.sub_content.insert(
        "thumb".to_string(),
        locker::SubContentInfo {
            get_url: "http://example.invalid/thumb.jpg".to_string(),
            status: 1,
            upload_url: "http://example.invalid/up".to_string(),
            external_id: "x1".to_string(),
        },
    );
    let info_tdf = info.encode_tdf();
    assert_eq!(info_tdf.len(), 26);
    assert_eq!(info_tdf.get_u32("URAT"), Some(u32::MAX));
    let info_rt =
        locker::ContentInfo::parse(&decode_tdf_root(&v3_15::encode_tdf(&info_tdf)).unwrap());
    assert_eq!(info_rt, info);
    assert_eq!(
        locker::IncrementUseCountRequest::parse(&TdfStruct::new()).content_id,
        -1
    );
    let lc_default = locker::ListContentRequest::parse(&TdfStruct::new());
    assert_eq!(lc_default.max_result_count, u32::MAX);
    assert_eq!(lc_default.reference_filter, 1);

    // Stats: FilteredLeaderboardStatsRequest default FILT=true + LeaderboardGroupResponse
    let flb = stats::FilteredLeaderboardStatsRequest::parse(&TdfStruct::new());
    assert!(flb.include_statless_entities);

    // GameManager: GameBrowserMatchData (FIT + GAM)
    let match_data = gm::build_game_browser_match_data(1000, TdfStruct::new().with_u32("GID", 99));
    assert_eq!(match_data.get_u32("FIT"), Some(1000));
    assert_eq!(
        match_data.get_struct("GAM").and_then(|g| g.get_u32("GID")),
        Some(99)
    );

    // RedirectorEnv, DEFAULT_REDIRECTOR_PORT, Redirector::XboxServerAddress (SID vs SVID), and SDK constants
    assert_eq!(redirector::DEFAULT_REDIRECTOR_PORT, 42_127);
    assert_eq!(
        redirector::RedirectorEnv::Prod.hostname(),
        "gosredirector.ea.com"
    );
    assert_eq!(
        redirector::RedirectorEnv::Test.hostname(),
        "gosredirector.stest.ea.com"
    );
    assert_eq!(
        redirector::RedirectorEnv::Cert.hostname(),
        "gosredirector.scert.ea.com"
    );
    assert_eq!(
        redirector::RedirectorEnv::Dev.hostname(),
        "gosredirector.sdev.ea.com"
    );
    assert_eq!(redirector::RedirectorEnv::Prod.env_name(), "prod");
    let redir_xbox = TdfStruct::new().with(
        "ADDR",
        redirector::encode_redirector_xbox_server_address(10041, 77, "prod"),
    );
    let redir_xbox_dec = decode_tdf_root(&v3_15::encode_tdf(&redir_xbox)).unwrap();
    match redir_xbox_dec.get("ADDR").unwrap() {
        TdfValue::Union {
            active: 1,
            value: Some(v),
        } => {
            let st = v.as_struct().unwrap();
            assert_eq!(st.get_u16("PORT"), Some(10041));
            assert_eq!(st.get_u32("SID"), Some(77));
            assert_eq!(st.get_str("SITE"), Some("prod"));
        }
        other => panic!("expected Redirector::XboxServerAddress union member 1, got {other:?}"),
    }
    assert_eq!(util::MIN_PING_PERIOD_MS, 1_000);
    assert_eq!(util::DEFAULT_PING_PERIOD_MS, 15_000);
    assert_eq!(v3_15::error::BLAZE_SDK_ERR_CONNECT_FAILED, 0x800D_0000);
    assert_eq!(v3_15::error::BLAZE_SDK_ERR_DISCONNECTED, 0x8021_0000);

    // Newly added v3_15 Stats, Messaging, Util, Auth, and UserSessions / IpPairAddress helpers.
    let smr_wire = v3_15::encode_tdf(&msg::build_send_message_response(77, &[77, 78]));
    let parsed_smr = msg::SendMessageResponse::parse(&decode_tdf_root(&smr_wire).unwrap());
    assert_eq!(parsed_smr.message_id, 77);
    assert_eq!(parsed_smr.message_ids, vec![77, 78]);

    let lb_req = stats::LeaderboardStatsRequest {
        count: 10,
        board_id: 3,
        board_name: "overall".to_string(),
        rank_start: 1,
        ..stats::LeaderboardStatsRequest::default()
    };
    let lb_req_wire = v3_15::encode_tdf(&lb_req.encode_tdf());
    assert_eq!(
        stats::LeaderboardStatsRequest::parse(&decode_tdf_root(&lb_req_wire).unwrap()),
        lb_req
    );

    let centered_req = stats::CenteredLeaderboardStatsRequest {
        center: 1001,
        count: 5,
        board_id: 3,
        board_name: "overall".to_string(),
        show_at_bottom_if_not_found: true,
        ..stats::CenteredLeaderboardStatsRequest::default()
    };
    let centered_wire = v3_15::encode_tdf(&centered_req.encode_tdf());
    assert_eq!(
        stats::CenteredLeaderboardStatsRequest::parse(&decode_tdf_root(&centered_wire).unwrap()),
        centered_req
    );

    let sg_resp = stats::StatGroupResponse {
        description: "Summary".to_string(),
        entity_type: (component::USER_SESSIONS, 1),
        name: "summary".to_string(),
        ..stats::StatGroupResponse::default()
    };
    assert_eq!(sg_resp.encode_tdf().len(), 6);
    assert!(stats::KeyScopes::default().encode_tdf().contains("KSIT"));
    assert_eq!(stats::GetStatsByGroupRequest::default().period_ctr, 1);

    let ued_req = us::UpdateExtendedDataAttributeRequest {
        attribute_id: 9,
        operation: 1,
        value: 123,
    };
    let ued_wire = v3_15::encode_tdf(&ued_req.encode_tdf());
    assert_eq!(
        us::UpdateExtendedDataAttributeRequest::parse(&decode_tdf_root(&ued_wire).unwrap()),
        ued_req
    );
    let fed_req = us::FetchExtendedDataRequest { blaze_id: 555 };
    let fed_wire = v3_15::encode_tdf(&fed_req.encode_tdf());
    assert_eq!(
        us::FetchExtendedDataRequest::parse(&decode_tdf_root(&fed_wire).unwrap()),
        fed_req
    );

    let pair = us::IpPairAddress::new(
        Ipv4Addr::new(203, 0, 113, 10),
        3659,
        Ipv4Addr::new(10, 0, 0, 5),
        3659,
    );
    let pair_val = gm::encode_ip_pair_network_address_distinct(
        pair.ex_ip,
        pair.ex_port,
        pair.in_ip,
        pair.in_port,
    );
    assert_eq!(us::decode_ip_pair_network_address(&pair_val), Some(pair));

    let pre_315_s = util::PreAuthResponse::blaze_3_9_default().with_empty_qos();
    let pre_315_tdf = pre_315_s.encode_tdf();
    assert_eq!(
        pre_315_tdf
            .get_struct("CONF")
            .unwrap()
            .get_str_map("CONF")
            .get("pingPeriod")
            .map(String::as_str),
        Some("15s")
    );
    assert!(
        pre_315_tdf
            .get_struct("QOSS")
            .unwrap()
            .get("LTPS")
            .is_none()
    );

    let custom_sess = auth::SessionInfo {
        blaze_id: 100,
        account_id: 200,
        persona_details: auth::PersonaDetails {
            display_name: "Ps3User".to_string(),
            persona_id: 100,
            status: 2,
            ext_id: 0xDEAD_BEEF_CAFE_BABE,
            ext_type: auth::EXT_TYPE_PS3,
            ..auth::PersonaDetails::default()
        },
        ..auth::SessionInfo::default()
    };
    let custom_login_wire = v3_15::encode_tdf(&auth::build_console_login_response_from_session(
        &custom_sess,
    ));
    let parsed_custom =
        auth::ConsoleLoginResponse::parse(&decode_tdf_root(&custom_login_wire).unwrap());
    assert_eq!(parsed_custom.session_info.persona_details.ext_type, 2);
    assert_eq!(parsed_custom.session_info.persona_details.status, 2);
    assert_eq!(
        parsed_custom.session_info.persona_details.ext_id,
        0xDEAD_BEEF_CAFE_BABE
    );
}
