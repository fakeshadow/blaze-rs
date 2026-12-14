use std::collections::{BTreeMap, HashSet};
use std::net::Ipv4Addr;

use blaze_proto::fire1::Fire1Frame;
use blaze_proto::heat2::{
    Heat2EncodeOptions, Tag, TdfStruct, TdfValue, decode_tdf_root, encode_tdf_root_with_options,
};
use blaze_proto::v3_19::{
    self, ClientPlatformType, association, auth, component, error, gamemanager as gm,
    gamereporting as gr, gps_content, locker, messaging as msg, playgroups as pg, redirector,
    stats, user_sessions as us, util,
};

fn assert_strictly_ascending_wire_tags(bytes: &[u8]) {
    let decoded = decode_tdf_root(bytes).expect("Heat2 payload must decode");
    let reencoded = encode_tdf_root_with_options(&decoded, Heat2EncodeOptions::blaze_3_19())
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

#[test]
fn v3_19_component_ids_error_expansion_and_notification_registry() {
    assert_eq!(component::AUTHENTICATION, 1);
    assert_eq!(component::AUTH, 1);
    assert_eq!(component::GAME_MANAGER, 4);
    assert_eq!(component::GAMEMANAGER, 4);
    assert_eq!(component::REDIRECTOR, 5);
    assert_eq!(component::PLAYGROUPS, 6);
    assert_eq!(component::STATS, 7);
    assert_eq!(component::UTIL, 9);
    assert_eq!(component::MESSAGING, 15);
    assert_eq!(component::LOCKER, 20);
    assert_eq!(component::ASSOC_LISTS, 25);
    assert_eq!(component::ASSOCIATION_LISTS, 25);
    assert_eq!(component::GPS_CONTENT_CONTROLLER, 27);
    assert_eq!(component::GAME_REPORTING, 28);
    assert_eq!(component::GAMEREPORTING, 28);
    assert_eq!(component::USER_SESSIONS, 30_722);

    // Blaze 3.19 client SDK error expansion formula.
    assert_eq!(error::expand_sdk_error(component::GAME_MANAGER, 0), 0);
    assert_eq!(
        error::expand_sdk_error(
            component::GAME_MANAGER,
            error::ERR_GAMEMANAGER_NO_DEDICATED_SERVER_FOUND
        ),
        0x012D_0004
    );
    assert_eq!(
        error::expand_sdk_error(component::UTIL, error::ERR_UTIL_USS_RECORD_NOT_FOUND),
        0x00C8_0009
    );
    assert_eq!(
        error::expand_sdk_error(component::AUTHENTICATION, error::BLAZE_ERR_SYSTEM),
        0x4001_0000
    );
    assert_eq!(
        error::expand_sdk_error(
            component::USER_SESSIONS,
            error::BLAZE_ERR_AUTHENTICATION_REQUIRED
        ),
        0x4004_0000
    );

    // Complete 58-notification registry across all 7 notification-dispatching components.
    assert_eq!(v3_19::ALL_NOTIFICATIONS.len(), 58);
    let unique: HashSet<(u16, u16)> = v3_19::ALL_NOTIFICATIONS
        .iter()
        .map(|&(c, n, _)| (c, n))
        .collect();
    assert_eq!(unique.len(), 58);
    assert_eq!(
        v3_19::notification_tdf_name(component::USER_SESSIONS, us::NOTIF_USER_AUTHENTICATED),
        Some("Blaze::UserSessionLoginInfo")
    );
    assert_eq!(
        v3_19::notification_tdf_name(component::USER_SESSIONS, us::NOTIF_USER_UNAUTHENTICATED),
        Some("Blaze::UserSessionLogoutInfo")
    );
    assert_eq!(
        v3_19::notification_tdf_name(component::GAME_MANAGER, gm::NOTIF_GM_QUEUE_CHANGED),
        Some("Blaze::GameManager::NotifyQueueChanged")
    );
    assert_eq!(
        v3_19::notification_tdf_name(
            component::GAME_MANAGER,
            gm::NOTIF_GM_GAME_RECREATE_REQUESTED
        ),
        Some("Blaze::GameManager::NotifyGameRecreateRequested")
    );
    assert_eq!(
        v3_19::notification_tdf_name(component::GAME_MANAGER, gm::NOTIF_GM_ADMIN_LIST_CHANGE),
        Some("Blaze::GameManager::NotifyAdminListChange")
    );
}

#[test]
fn v3_19_redirector_request_and_7_field_info_roundtrip() {
    assert_eq!(redirector::ALL_REDIRECTOR_COMMANDS.len(), 4);
    assert_eq!(redirector::RedirectorEnv::Dev.env_name(), "sdev");
    assert_eq!(
        redirector::RedirectorEnv::Dev.hostname(),
        "gosredirector.online.ea.com"
    );
    assert_eq!(redirector::RedirectorEnv::Test.env_name(), "stest");
    assert_eq!(redirector::RedirectorEnv::Cert.env_name(), "scert");
    assert_eq!(redirector::RedirectorEnv::Prod.env_name(), "prod");

    let req = redirector::ServerInstanceRequest {
        blaze_sdk_version: "3.19.06.0".into(),
        blaze_sdk_build_date: "Oct 31 2012".into(),
        client_name: "SampleClient".into(),
        client_type: 0,
        client_platform: ClientPlatformType::Ps3.as_i32(),
        client_sku_id: "NA".into(),
        client_version: "1.0".into(),
        dirty_sdk_version: "8.18.7.0".into(),
        environment: "stest".into(),
        first_party_id: std::borrow::Cow::Owned(TdfValue::Union {
            active: 0,
            value: Some(Box::new(TdfValue::Blob(vec![0xAA, 0xBB, 0xCC]))),
        }),
        client_locale: 0x656E_5553,
        service_name: "sample-service-ps3".into(),
        platform: "PS3".into(),
        connection_profile: "standardSecure_v3".into(),
    };
    let req_tdf = req.encode_tdf();
    assert_eq!(req_tdf.len(), 14);
    assert_eq!(
        req_tdf.get_i32("CPLT"),
        Some(ClientPlatformType::Ps3.as_i32())
    );
    let wire = v3_19::encode_tdf(&req_tdf);
    assert_strictly_ascending_wire_tags(&wire);
    let parsed_tdf = decode_tdf_root(&wire).unwrap();
    let parsed = redirector::ServerInstanceRequest::parse(&parsed_tdf);
    assert_eq!(parsed, req);

    let info = redirector::ServerInstanceInfo {
        hostname: "core.example.invalid".into(),
        ip: Ipv4Addr::new(192, 0, 2, 42),
        port: 10041,
        secure: false,
        default_dns_addr: 0xC000_0201,
        address_remaps: vec![redirector::AddressRemapEntry {
            dst_port: 10041,
            src_netmask: 0xFFFF_FF00,
            service_id: 1,
            src_ip: 0xC000_0200,
            src_port: 10041,
        }],
        certificates: vec![vec![0x30, 0x82, 0x01, 0x0A]],
        messages: vec!["welcome".into()],
        name_remaps: vec![redirector::NameRemapEntry {
            dst_port: 10041,
            service_id: 1,
            src_hostname: "alias.example.invalid".into(),
            site_alias: "local".into(),
            src_port: 10041,
        }],
    };
    let info_tdf = redirector::build_server_instance_info_full(&info);
    assert_eq!(info_tdf.len(), 7);
    assert!(info_tdf.get("CERT").is_some());
    let wire = v3_19::encode_tdf(&info_tdf);
    assert_strictly_ascending_wire_tags(&wire);
    let parsed_info = redirector::ServerInstanceInfo::parse(&decode_tdf_root(&wire).unwrap());
    assert_eq!(parsed_info, info);
}

#[test]
fn v3_19_util_microsecond_preauth_timers_and_all_structs() {
    assert_eq!(util::ALL_UTIL_COMMANDS.len(), 20);

    // Default PreAuthTimersMs must encode in MICROSECONDS (ms * 1000).
    let timers = util::PreAuthTimersMs::default();
    assert_eq!(timers.ping_period_ms, 15_000);
    assert_eq!(timers.default_request_timeout_ms, 20_000);
    assert_eq!(timers.conn_idle_timeout_ms, 90_000);
    let wire_map = timers.to_wire_microsecond_map();
    assert_eq!(
        wire_map.get("pingPeriod").map(String::as_str),
        Some("15000000")
    );
    assert_eq!(
        wire_map.get("defaultRequestTimeout").map(String::as_str),
        Some("20000000")
    );
    assert_eq!(
        wire_map.get("connIdleTimeout").map(String::as_str),
        Some("90000000")
    );
    assert_eq!(
        util::PreAuthTimersMs::from_wire_microsecond_map(&wire_map),
        timers
    );

    let pre_auth_req = util::PreAuthRequest {
        client_data: util::ClientData {
            ignore_inactivity_timeout: false,
            lang: 0x656E_5553,
            service_name: "sample-service-ps3".into(),
            client_type: 0,
        },
        client_info: util::ClientInfo {
            blaze_sdk_version: "3.19.06.0".into(),
            blaze_sdk_build_date: "Oct 31 2012".into(),
            client_name: "SampleClient".into(),
            client_platform: ClientPlatformType::Ps3.as_i32(),
            client_sku_id: "NA".into(),
            client_version: "1.0".into(),
            dirty_sdk_version: "8.18.7.0".into(),
            environment: "stest".into(),
            hardware_id: "HW-0001".into(),
            client_locale: 0x656E_5553,
            mac_address: "00:11:22:33:44:55".into(),
        },
        fetch_client_config: util::FetchClientConfigRequest {
            config_section: "Url".into(),
        },
    };
    let req_wire = v3_19::encode_tdf(&pre_auth_req.encode_tdf());
    assert_strictly_ascending_wire_tags(&req_wire);
    let parsed_req = util::PreAuthRequest::parse(&decode_tdf_root(&req_wire).unwrap());
    assert_eq!(parsed_req, pre_auth_req);

    let pre_auth_resp = util::PreAuthResponse {
        asrc: "sample-asrc".into(),
        component_ids: vec![1, 4, 6, 7, 9, 15, 20, 25, 27, 28, 30_722],
        timers,
        extra_config: BTreeMap::from([("customKey".into(), "customVal".into())]),
        enable_external_entitlements: true,
        entitlement_source: "sample-esrc".into(),
        instance_name: "sample-core".into(),
        underage_supported: false,
        nasp: "cem_ea_id".into(),
        pild: "sample-pild".into(),
        platform: "PS3".into(),
        qos: Some(util::QosConfigInfo::from_single_site(
            &util::QosConfigParams {
                advertise_ip: "192.0.2.10".into(),
                advertise_port: 7673,
                site_name: "local".into(),
                num_probes: 10,
                service_id: 1,
            },
        )),
        registration_source: "sample-rsrc".into(),
        server_version: "blaze-rs-3.19".into(),
    };
    let resp_tdf = util::build_pre_auth_response(&pre_auth_resp);
    assert_eq!(resp_tdf.len(), 13);
    let conf_inner = resp_tdf.get_struct("CONF").unwrap().get_str_map("CONF");
    assert_eq!(
        conf_inner.get("pingPeriod").map(String::as_str),
        Some("15000000")
    );
    assert_eq!(
        conf_inner.get("defaultRequestTimeout").map(String::as_str),
        Some("20000000")
    );
    assert_eq!(
        conf_inner.get("connIdleTimeout").map(String::as_str),
        Some("90000000")
    );
    let resp_wire = v3_19::encode_tdf(&resp_tdf);
    assert_strictly_ascending_wire_tags(&resp_wire);
    let parsed_resp = util::PreAuthResponse::parse(&decode_tdf_root(&resp_wire).unwrap());
    assert_eq!(parsed_resp, pre_auth_resp);

    // PingResponse (STIM: u32)
    let ping_wire = v3_19::encode_tdf(&util::build_ping_response(1_700_000_000));
    assert_eq!(
        util::PingResponse::parse(&decode_tdf_root(&ping_wire).unwrap()).server_time,
        1_700_000_000
    );

    // FilterUserTextRequest / Response (9:20)
    let filter_req = util::FilterUserTextRequest {
        texts: vec![util::UserText {
            text: "hello racer".into(),
        }],
    };
    let f_req_wire = v3_19::encode_tdf(&filter_req.encode_tdf());
    assert_eq!(
        util::FilterUserTextRequest::parse(&decode_tdf_root(&f_req_wire).unwrap()),
        filter_req
    );

    let filter_resp = util::FilterUserTextResponse {
        filtered_texts: vec![util::FilteredUserText {
            result: 0,
            filtered_text: "hello racer".into(),
        }],
    };
    let f_resp_wire = v3_19::encode_tdf(&filter_resp.encode_tdf());
    assert_eq!(
        util::FilterUserTextResponse::parse(&decode_tdf_root(&f_resp_wire).unwrap()),
        filter_resp
    );

    // PostAuthResponse (15-field TelemetryServer + TickerServer + PssConfig + UserOptions)
    let post = util::PostAuthResponse {
        pss: util::PssConfig {
            address: "192.0.2.10".into(),
            client_signature: vec![1, 2],
            offer_ids: vec![100],
            project_id: "proj-1".into(),
            port: 443,
            report_types: 0,
            title_id: 1,
        },
        telemetry: util::TelemetryServer {
            service_name: "sample-service-ps3".into(),
            enable_data_collection: false,
            underage: false,
            ..util::TelemetryServer::disabled("sess-123")
        },
        ticker: util::TickerServer {
            address: "192.0.2.10".into(),
            port: 8999,
            key: "tick-key".into(),
        },
        user_options: util::UserOptions {
            telemetry_opt: 1,
            user_id: 5001,
        },
    };
    let post_tdf = post.encode_tdf();
    assert_eq!(post_tdf.get_struct("TELE").unwrap().len(), 15);
    let post_wire = v3_19::encode_tdf(&post_tdf);
    assert_strictly_ascending_wire_tags(&post_wire);
    assert_eq!(
        util::PostAuthResponse::parse(&decode_tdf_root(&post_wire).unwrap()),
        post
    );

    // UserSettings & ClientMetrics
    let save = util::UserSettingsSaveRequest {
        data: "TRUE".into(),
        key: "SHARE_USAGE".into(),
        user_id: 5001,
    };
    let save_wire = v3_19::encode_tdf(&save.encode_tdf());
    assert_eq!(
        util::UserSettingsSaveRequest::parse(&decode_tdf_root(&save_wire).unwrap()),
        save
    );

    let metrics = util::SetClientMetrics {
        upnp_flags_bitfield: 1,
        upnp_device_info: "Router".into(),
        upnp_flags: 2,
        upnp_last_result_code: 0,
        upnp_nat_type: 1,
        upnp_status: 2,
        upnp_wan_ip: 0xC000_0209,
    };
    let metrics_wire = v3_19::encode_tdf(&metrics.encode_tdf());
    assert_eq!(
        util::ClientMetrics::parse(&decode_tdf_root(&metrics_wire).unwrap()),
        metrics
    );
}

#[test]
fn v3_19_auth_plat_skey_console_login_and_entitlements() {
    assert_eq!(auth::ALL_AUTH_COMMANDS.len(), 49);
    assert_eq!(auth::CMD_LIST_ENTITLEMENTS, 32);
    assert_eq!(auth::CMD_PS3_LOGIN, 200);
    assert_eq!(auth::CMD_CREATE_WAL_USER_SESSION, 230);

    // Ps3LoginRequest uses PASS (not MAIL) + TCKT.
    let ps3_req = auth::Ps3LoginRequest {
        password: String::new(),
        ticket: vec![0x21, 0x00, 0x01, 0x02],
    };
    let ps3_tdf = ps3_req.encode_tdf();
    assert!(ps3_tdf.get("PASS").is_some());
    assert!(ps3_tdf.get("MAIL").is_none());
    let ps3_wire = v3_19::encode_tdf(&ps3_tdf);
    assert_eq!(
        auth::Ps3LoginRequest::parse(&decode_tdf_root(&ps3_wire).unwrap()),
        ps3_req
    );

    // PersonaDetails uses PLAT (not XTYP), ConsoleLoginResponse has 6 fields (AGUP, ANON, NTOS, SESS, SPAM, UNDR).
    let params = auth::SessionInfoParams {
        blaze_id: 1001,
        account_id: 2002,
        persona_name: "DriverOne".into(),
        session_key: "blaze-sess-01".into(),
        email: "driver@example.invalid".into(),
        now_secs: 1_700_000_000,
        first_login: false,
        platform: ClientPlatformType::Ps3.as_i32(),
    };
    let login_tdf = auth::build_console_login_response(&params);
    assert_eq!(login_tdf.len(), 6);
    assert!(login_tdf.get("ANON").is_some());
    assert!(login_tdf.get("UNDR").is_some());
    let pdtl = login_tdf
        .get_struct("SESS")
        .unwrap()
        .get_struct("PDTL")
        .unwrap();
    assert_eq!(pdtl.get_i32("PLAT"), Some(ClientPlatformType::Ps3.as_i32()));
    assert!(pdtl.get("XTYP").is_none());

    let login_wire = v3_19::encode_tdf(&login_tdf);
    assert_strictly_ascending_wire_tags(&login_wire);
    let parsed_login = auth::ConsoleLoginResponse::parse(&decode_tdf_root(&login_wire).unwrap());
    assert_eq!(parsed_login.session_info.blaze_id, 1001);
    assert_eq!(
        parsed_login.session_info.persona_details.platform,
        ClientPlatformType::Ps3.as_i32()
    );

    // CreateWalUserSessionResponse uses tag SKEY (NOT KEY!).
    let wal_tdf = auth::build_create_wal_user_session_response("wal-token-xyz");
    assert_eq!(wal_tdf.get_str("SKEY"), Some("wal-token-xyz"));
    assert!(wal_tdf.get("KEY").is_none());
    let wal_wire = v3_19::encode_tdf(&wal_tdf);
    assert_eq!(
        auth::CreateWalUserSessionResponse::parse(&decode_tdf_root(&wal_wire).unwrap()).session_key,
        "wal-token-xyz"
    );

    // ListEntitlementsRequest & Entitlements response
    let ent_req = auth::ListEntitlementsRequest {
        blaze_id: 1001,
        page_no: 1,
        page_size: 50,
        flags: 0,
        group_name_list: vec!["ONLINE_ACCESS".into()],
        only_grantable: false,
    };
    let ent_req_wire = v3_19::encode_tdf(&ent_req.encode_tdf());
    assert_eq!(
        auth::ListEntitlementsRequest::parse(&decode_tdf_root(&ent_req_wire).unwrap()),
        ent_req
    );

    let ent = auth::Entitlement {
        group_name: "ONLINE_ACCESS".into(),
        id: 77,
        persona_id: 1001,
        project_id: "proj-01".into(),
        product_id: "prod-01".into(),
        status: 1,
        entitlement_tag: "ONLINE_PASS".into(),
        entitlement_type: 5,
        ..auth::Entitlement::default()
    };
    let ent_resp_wire = v3_19::encode_tdf(&auth::build_entitlements_response(
        std::slice::from_ref(&ent),
    ));
    let parsed_ents =
        auth::ListEntitlementsResponse::parse(&decode_tdf_root(&ent_resp_wire).unwrap());
    assert_eq!(parsed_ents.entitlements, vec![ent]);
}

#[test]
fn v3_19_user_sessions_7_notifs_and_structs() {
    assert_eq!(us::ALL_US_COMMANDS.len(), 19);
    assert_eq!(us::ALL_US_NOTIFICATIONS.len(), 7);
    assert_eq!(us::CMD_SET_USER_INFO_ATTRIBUTE, 26);
    assert_eq!(us::NOTIF_EXTENDED_DATA_UPDATE, 1);
    assert_eq!(us::NOTIF_USER_ADDED, 2);
    assert_eq!(us::NOTIF_USER_UPDATED, 5);
    assert_eq!(us::NOTIF_USER_AUTHENTICATED, 8);
    assert_eq!(us::NOTIF_USER_UNAUTHENTICATED, 9);

    let ident = us::UserIdentification {
        account_id: 2002,
        account_locale: 0x656E_5553,
        external_blob: vec![1, 2, 3, 4],
        external_id: 2002,
        blaze_id: 1001,
        name: "DriverOne".into(),
        origin_persona_id: 9009,
    };
    let ident_tdf = ident.encode_tdf();
    assert_eq!(ident_tdf.len(), 7);
    assert_eq!(ident_tdf.get_u64("ORIG"), Some(9009));
    let ident_wire = v3_19::encode_tdf(&ident_tdf);
    assert_eq!(
        us::UserIdentification::parse(&decode_tdf_root(&ident_wire).unwrap()),
        ident
    );

    let login_info = us::UserSessionLoginInfo {
        account_locale: 0x656E_5553,
        blaze_id: 1001,
        display_name: "DriverOne".into(),
        first_login: false,
        session_key: "sess-key".into(),
        last_authenticated: 1_700_000_000,
        last_login: 1_700_000_000,
        email: "driver@example.invalid".into(),
        persona_id: 1001,
        platform: ClientPlatformType::Ps3.as_i32(),
        account_id: 2002,
        ext_id: 2002,
    };
    let li_tdf = us::build_notify_user_authenticated(&login_info);
    assert_eq!(li_tdf.len(), 12);
    let li_wire = v3_19::encode_tdf(&li_tdf);
    assert_strictly_ascending_wire_tags(&li_wire);
    assert_eq!(
        us::UserSessionLoginInfo::parse(&decode_tdf_root(&li_wire).unwrap()),
        login_info
    );

    let lo_tdf = us::build_notify_user_unauthenticated(1001, 1);
    let lo_wire = v3_19::encode_tdf(&lo_tdf);
    assert_eq!(
        us::UserSessionLogoutInfo::parse(&decode_tdf_root(&lo_wire).unwrap()),
        us::UserSessionLogoutInfo {
            blaze_id: 1001,
            logout_type: 1,
        }
    );

    let ext_update = us::build_notify_extended_data_update(
        1001,
        us::UserSessionExtendedData::default().encode_tdf(),
        true,
    );
    assert_eq!(ext_update.get_bool("SUBS"), Some(true));
    assert_strictly_ascending_wire_tags(&v3_19::encode_tdf(&ext_update));

    let set_attr = us::SetUserInfoAttributeRequest {
        attribute_bits: 0x05,
        mask_bits: 0xFF,
        blaze_ids: vec![1001, 1002],
    };
    let sa_wire = v3_19::encode_tdf(&set_attr.encode_tdf());
    assert_eq!(
        us::SetUserInfoAttributeRequest::parse(&decode_tdf_root(&sa_wire).unwrap()),
        set_attr
    );

    let ued_req = us::UpdateExtendedDataAttributeRequest {
        flags: 0,
        key: 0x0001_0002,
        value: 42,
    };
    let ued_wire = v3_19::encode_tdf(&ued_req.encode_tdf());
    assert_eq!(
        us::UpdateExtendedDataAttributeRequest::parse(&decode_tdf_root(&ued_wire).unwrap()),
        ued_req
    );
}

#[test]
fn v3_19_gamemanager_enums_35_field_game_data_and_requests() {
    assert_eq!(gm::ALL_GM_COMMANDS.len(), 46);
    let unique_cmds: HashSet<u16> = gm::ALL_GM_COMMANDS.into_iter().collect();
    assert_eq!(unique_cmds.len(), 46);
    assert!(unique_cmds.contains(&gm::CMD_GM_GET_GAME_LIST_SNAPSHOT_SYNC));
    assert_eq!(gm::CMD_GM_GET_GAME_LIST_SNAPSHOT_SYNC, 152);

    assert_eq!(gm::ALL_GM_NOTIFICATIONS.len(), 35);
    let unique_notifs: HashSet<u16> = gm::ALL_GM_NOTIFICATIONS.into_iter().collect();
    assert_eq!(unique_notifs.len(), 35);
    assert_eq!(gm::NOTIF_GM_QUEUE_CHANGED, 121);
    assert_eq!(gm::NOTIF_GM_GAME_RECREATE_REQUESTED, 122);
    assert_eq!(gm::NOTIF_GM_ADMIN_LIST_CHANGE, 202);

    // Typed enums & wire values.
    assert_eq!(gm::GameState::PreGame.as_i64(), 0x82);
    assert_eq!(gm::GameState::InGame.as_i64(), 0x83);
    assert_eq!(gm::GameState::try_from(0x82), Ok(gm::GameState::PreGame));
    assert_eq!(gm::GameState::try_from(0x83), Ok(gm::GameState::InGame));
    assert_eq!(gm::GameNetworkTopology::PeerToPeerFullMesh.as_i64(), 0x82);
    assert_eq!(
        gm::GameNetworkTopology::PeerToPeerDirtycastFailover.as_i64(),
        0x84
    );
    assert_eq!(
        gm::GameNetworkTopology::try_from(0x82),
        Ok(gm::GameNetworkTopology::PeerToPeerFullMesh)
    );
    assert_eq!(gm::VoipTopology::PeerToPeer.as_i64(), 2);

    // 35-field ReplicatedGameData (includes GURL, HSES, UUID, NTOP, VOIP).
    let host_addr = gm::encode_ip_pair_network_address(Ipv4Addr::new(192, 0, 2, 10), 3659);
    let game = gm::ReplicatedGameData {
        admin_ids: vec![1001],
        attributes: BTreeMap::from([("mode".into(), "public".into())]),
        public_capacity: 8,
        private_capacity: 0,
        entry_criteria: BTreeMap::from([("minLevel".into(), "0".into())]),
        gid: 42,
        name: "Sample Session".into(),
        settings: gm::DEFAULT_GAME_SETTINGS,
        game_reporting_id: 9001,
        state: gm::GameState::PreGame.as_i64(),
        game_type: "standard".into(),
        game_url: "http://example.invalid/game/42".into(),
        host_network_addresses: vec![host_addr.clone()],
        host_session_id: 42,
        ignore_entry_criteria: false,
        mesh_attributes: BTreeMap::from([("mesh".into(), "1".into())]),
        not_resetable: true,
        topology: gm::GameNetworkTopology::PeerToPeerFullMesh.as_i64(),
        persisted_game_id: "pgid-42".into(),
        persisted_game_secret: vec![1, 2, 3],
        platform_host_id: 1001,
        platform_host_slot: 0,
        presence_mode: gm::PRESENCE_MODE_STANDARD,
        ping_site_alias: "local".into(),
        queue_capacity: 2,
        seed: 0x1234_5678,
        team_capacity: 8,
        topology_host_id: 1001,
        topology_host_slot: 0,
        team_ids: vec![0xFFFF],
        uuid: "00000000-0000-0000-0000-000000000042".into(),
        voip_topology: gm::VoipTopology::PeerToPeer.as_i64(),
        protocol_version: "match_any_protocol".into(),
        xnnc: vec![0xAA],
        xses: vec![0xBB],
    };
    let game_tdf = game.encode_tdf();
    assert_eq!(game_tdf.len(), 35);
    assert_eq!(
        game_tdf.get_str("GURL"),
        Some("http://example.invalid/game/42")
    );
    assert_eq!(game_tdf.get_u64("HSES"), Some(42));
    assert_eq!(game_tdf.get_i64("NTOP"), Some(0x82));
    assert_eq!(game_tdf.get_i64("VOIP"), Some(2));
    assert_eq!(
        game_tdf.get_str("UUID"),
        Some("00000000-0000-0000-0000-000000000042")
    );
    let game_wire = v3_19::encode_tdf(&game_tdf);
    assert_strictly_ascending_wire_tags(&game_wire);

    // CreateGameRequest round-trip with BTPL.
    let create_req = gm::CreateGameRequest {
        group_id: Some((component::PLAYGROUPS, pg::ENTITY_TYPE_PLAYGROUP, 77)),
        game_name: "Lobby".into(),
        game_url: "http://example.invalid/lobby".into(),
        network_topology: gm::GameNetworkTopology::PeerToPeerFullMesh.as_i64(),
        voip_topology: gm::VoipTopology::PeerToPeer.as_i64(),
        max_player_capacity: 8,
        slot_capacities: vec![8, 0],
        ..gm::CreateGameRequest::default()
    };
    let cr_wire = v3_19::encode_tdf(&create_req.encode_tdf());
    let parsed_cr = gm::CreateGameRequest::parse(&decode_tdf_root(&cr_wire).unwrap());
    assert!(parsed_cr.unknown_tags.is_empty());
    assert_eq!(parsed_cr.group_id, Some((6, 1, 77)));
    assert_eq!(parsed_cr.game_url, "http://example.invalid/lobby");

    // StartMatchmakingRequest with BTPL, PRES, and generic CRIT.CUST preservation.
    let cust_struct = TdfStruct::new().with_u32("MODE", 3);
    let mm_tdf = TdfStruct::new()
        .with_object_id("BTPL", 6, 1, 77)
        .with_struct(
            "CRIT",
            TdfStruct::new()
                .with_struct("CUST", cust_struct.clone())
                .with_struct("AGAM", TdfStruct::new().with_i64_list("GIDL", [10, 20])),
        )
        .with_u32("DUR", 18_000)
        .with_u32("MODE", 3)
        .with_i64("NTOP", 0x84)
        .with_i64("PRES", gm::PRESENCE_MODE_PRIVATE)
        .with_i64("VOIP", 2);
    let mm_req = gm::StartMatchmakingRequest::parse(&mm_tdf);
    assert!(mm_req.unknown_tags.is_empty());
    assert_eq!(mm_req.group_id, Some((6, 1, 77)));
    assert_eq!(mm_req.presence_mode, gm::PRESENCE_MODE_PRIVATE);
    assert_eq!(mm_req.criteria.custom_criteria, Some(cust_struct));
    assert_eq!(mm_req.criteria.avoid_games, vec![10, 20]);

    // Blaze 3.19 notifications 121 (NotifyQueueChanged) & 122 (NotifyGameRecreateRequested) & 202.
    let q_notif = gm::build_notify_queue_changed(42, &[1001, 1002]);
    assert_eq!(q_notif.get_i64_list("PIDL"), vec![1001, 1002]);
    let rec_notif = gm::build_notify_game_recreate_requested(42);
    assert_eq!(rec_notif.get_u64("GID"), Some(42));
    let adm_notif = gm::build_notify_admin_list_change(42, 1002, gm::GM_ADMIN_ADDED, 1001);
    assert_eq!(adm_notif.get_i64("ALST"), Some(1002));
}

#[test]
fn v3_19_gps_stats_playgroups_assoc_msg_locker_gamereporting() {
    // GpsContentController (27)
    assert_eq!(gps_content::COMP_GPS_CONTENT_CONTROLLER, 27);
    assert_eq!(gps_content::CMD_FILE_PETITION, 1);
    let pet_req = gps_content::FilePetitionRequest {
        attribute_map: BTreeMap::from([("reason".into(), "abuse".into())]),
        content_id: (component::LOCKER, 1, 99),
        complaint_type: "UGC".into(),
        petition_detail: "details".into(),
        subject: "subject".into(),
        time_zone: "UTC".into(),
        target_users: vec![1002],
    };
    let pet_wire = v3_19::encode_tdf(&pet_req.encode_tdf());
    assert_strictly_ascending_wire_tags(&pet_wire);
    assert_eq!(
        gps_content::FilePetitionRequest::parse(&decode_tdf_root(&pet_wire).unwrap()),
        pet_req
    );
    let pet_resp_wire = v3_19::encode_tdf(&gps_content::build_file_petition_response("pet-guid-1"));
    assert_eq!(
        gps_content::FilePetitionResponse::parse(&decode_tdf_root(&pet_resp_wire).unwrap())
            .petition_guid,
        "pet-guid-1"
    );

    // Stats (7)
    assert_eq!(stats::ALL_STATS_COMMANDS.len(), 23);
    assert_eq!(stats::CMD_GET_STAT_GROUP, 4);
    assert_eq!(stats::CMD_GET_KEY_SCOPES_MAP, 15);
    assert_eq!(stats::CMD_GET_STATS_BY_GROUP_ASYNC, 16);
    assert_eq!(stats::NOTIF_GET_STATS_ASYNC, 50);
    let ks = stats::KeyScopes {
        key_scopes: BTreeMap::from([(
            "track".into(),
            stats::KeyScopeItem {
                aggregate_key_value: -1,
                enable_aggregation: true,
                key_scope_values: BTreeMap::from([(1, 1)]),
            },
        )]),
    };
    let ks_wire = v3_19::encode_tdf(&ks.encode_tdf());
    assert_eq!(
        stats::KeyScopes::parse(&decode_tdf_root(&ks_wire).unwrap()),
        ks
    );

    // Association (25): ListMemberId uses PLAT + EXBB; UpdateListMembersRequest adds BID.
    let member_id = association::ListMemberId {
        blaze_id: 1001,
        external_blob: vec![0x01, 0x02],
        platform: ClientPlatformType::Ps3.as_i32(),
        persona_name: "DriverOne".into(),
        external_id: 2002,
    };
    let mid_tdf = member_id.encode_tdf();
    assert_eq!(
        mid_tdf.get_i32("PLAT"),
        Some(ClientPlatformType::Ps3.as_i32())
    );
    assert!(mid_tdf.get("XTYP").is_none());
    let mid_wire = v3_19::encode_tdf(&mid_tdf);
    assert_eq!(
        association::ListMemberId::parse(&decode_tdf_root(&mid_wire).unwrap()),
        member_id
    );

    // Messaging (15): ClientMessage uses TIDS + TTYP; SendMessageResponse has MGID + MIDS.
    assert_eq!(msg::ALL_MSG_COMMANDS.len(), 6);
    let cm = msg::ClientMessage {
        attr_map: BTreeMap::from([(1, "hello".into())]),
        flags: 0,
        status: 0,
        tag: 1,
        target_ids: vec![1001, 1002],
        target_type: (component::USER_SESSIONS, 1),
        message_type: 2,
    };
    let cm_wire = v3_19::encode_tdf(&cm.encode_tdf());
    assert_eq!(
        msg::ClientMessage::parse(&decode_tdf_root(&cm_wire).unwrap()),
        cm
    );
    let smr_wire = v3_19::encode_tdf(&msg::build_send_message_response(50, &[50, 51]));
    let parsed_smr = msg::SendMessageResponse::parse(&decode_tdf_root(&smr_wire).unwrap());
    assert_eq!(parsed_smr.message_id, 50);
    assert_eq!(parsed_smr.message_ids, vec![50, 51]);

    // Locker (20): 27-field ContentInfo adds HIDE + 64-bit CID.
    assert_eq!(locker::ALL_LOCKER_COMMANDS.len(), 20);
    let ci = locker::ContentInfo {
        content_id: 987_654_321,
        hidden: true,
        name: "photo".into(),
        tags: vec![locker::LockerTag {
            value: "race".into(),
            id: 77,
        }],
        ..locker::ContentInfo::default()
    };
    let ci_wire = v3_19::encode_tdf(&ci.encode_tdf());
    assert_strictly_ascending_wire_tags(&ci_wire);
    let parsed_ci = locker::ContentInfo::parse(&decode_tdf_root(&ci_wire).unwrap());
    assert_eq!(parsed_ci.content_id, 987_654_321);
    assert!(parsed_ci.hidden);

    // GameReporting (28): generic VariableTdf + PART list.
    let report = gr::SubmitGameReportRequest {
        finished_status: 1,
        private_report: None,
        game_report: gr::GameReport {
            report: Some((0x1234_5678, TdfStruct::new().with_u32("SCOR", 100))),
            game_reporting_id: 42,
            game_report_name: "genericReport".into(),
            participants: vec![1001, 1002],
        },
    };
    let gr_wire = v3_19::encode_tdf(&report.encode_tdf());
    assert_strictly_ascending_wire_tags(&gr_wire);
    let parsed_gr = gr::SubmitGameReportRequest::parse(&decode_tdf_root(&gr_wire).unwrap());
    assert_eq!(parsed_gr, report);

    // Playgroups (6) frame wrapping sanity check.
    let pg_frame = Fire1Frame::notification(
        component::PLAYGROUPS,
        pg::NOTIF_PLAYGROUPS_DESTROY,
        v3_19::encode_tdf(&pg::build_notify_destroy_playgroup(7, 0)),
    );
    assert_eq!(pg_frame.component_id, 6);
    assert_eq!(pg_frame.command_id, 50);
}
