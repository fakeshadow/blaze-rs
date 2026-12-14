use std::collections::BTreeMap;
use std::net::Ipv4Addr;

use super::auth::{
    ConsoleLoginResponse, EXT_TYPE_PS3, LoginResponse, PersonaDetails, Ps3LoginRequest, SessionInfo,
};
use super::user_sessions::{
    IpPairAddress, LookupUsersResponse, NetworkQosData, UserData, UserIdentification,
    UserSessionExtendedData, UserSessionExtendedDataUpdate, encode_sce_np_id,
};
use super::util::{PostAuthResponse, TelemetryServer, TickerServer};
use super::{TdfMessage, decode_tdf, encode_tdf, tags};

#[test]
fn auth_schemas_match_blaze_2_4_field_counts() {
    let req = Ps3LoginRequest {
        ticket: vec![0xDE, 0xAD, 0xBE, 0xEF],
    };
    let req_s = req.to_heat2();
    assert_eq!(req_s.fields.len(), 1);
    assert!(req_s.get(tags::TCKT).is_some());
    assert_eq!(
        Ps3LoginRequest::from_heat2(&decode_tdf(&encode_tdf(&req_s)).unwrap()).unwrap(),
        req
    );

    let sess = SessionInfo {
        blaze_user_id: 1001,
        session_key: "sess-key-24".to_owned(),
        email: "player@example.invalid".to_owned(),
        persona_details: PersonaDetails {
            display_name: "PlayerOne".to_owned(),
            last_authenticated: 1_700_000_000,
            persona_id: 1001,
            ext_id: 42,
            ext_type: EXT_TYPE_PS3,
        },
        user_id: 9001,
    };
    let sess_s = sess.to_heat2();
    assert_eq!(sess_s.fields.len(), 5);
    assert!(sess_s.get(tags::FRST).is_none());
    assert!(sess_s.get(tags::LLOG).is_none());

    let console_resp = ConsoleLoginResponse {
        session_info: sess.clone(),
        tos_host: String::new(),
        tos_uri: String::new(),
    };
    let console_s = console_resp.to_heat2();
    assert_eq!(console_s.fields.len(), 3);
    assert!(console_s.get(tags::AGUP).is_none());
    assert!(console_s.get(tags::PRIV).is_none());
    assert!(console_s.get(tags::SPAM).is_none());
    assert_eq!(
        ConsoleLoginResponse::from_heat2(&decode_tdf(&encode_tdf(&console_s)).unwrap()).unwrap(),
        console_resp
    );

    let full_resp = LoginResponse {
        auth_token: "auth-tok".to_owned(),
        session_info: sess,
        tos_host: "tos.example.invalid".to_owned(),
        tos_uri: "/legalapp/tos".to_owned(),
    };
    let full_s = full_resp.to_heat2();
    assert_eq!(full_s.fields.len(), 4);
    assert_eq!(
        LoginResponse::from_heat2(&decode_tdf(&encode_tdf(&full_s)).unwrap()).unwrap(),
        full_resp
    );
}

#[test]
fn util_telemetry_and_post_auth_match_blaze_2_4() {
    let tele = TelemetryServer::disabled();
    let tele_s = tele.to_heat2();
    assert_eq!(tele_s.fields.len(), 8);
    assert!(tele_s.get(tags::ANON).is_none());
    assert!(tele_s.get(tags::LOC).is_none());

    let resp = PostAuthResponse {
        telemetry: tele,
        ticker: TickerServer::disabled(),
    };
    let wire = encode_tdf(&resp.to_heat2());
    let roundtrip = PostAuthResponse::from_heat2(&decode_tdf(&wire).unwrap()).unwrap();
    assert_eq!(roundtrip, resp);
}

#[test]
fn user_sessions_schemas_match_blaze_2_4_field_counts() {
    let uid = UserIdentification {
        account_locale: 0x656E_5553,
        external_blob: encode_sce_np_id("PlayerOne").to_vec(),
        external_id: 777,
        blaze_id: 1001,
        name: "PlayerOne".to_owned(),
        persona_namespace: "ps3".to_owned(),
    };
    let uid_s = uid.to_heat2();
    assert_eq!(uid_s.fields.len(), 6);
    assert!(uid_s.get(tags::AID).is_none());
    assert!(uid_s.get(tags::ONLN).is_none());

    let edat = UserSessionExtendedData {
        ip_pair: Some(IpPairAddress::new(
            Ipv4Addr::new(198, 51, 100, 10),
            3658,
            Ipv4Addr::new(192, 168, 1, 10),
            3658,
        )),
        best_ping_site_alias: "iad".to_owned(),
        client_attributes: BTreeMap::from([(1, 10)]),
        data_map: BTreeMap::from([(2, 20)]),
        hardware_flags: 0,
        latency_list: vec![25],
        qos_data: NetworkQosData {
            downstream_bps: 1_000_000,
            nat_type: 1,
            upstream_bps: 500_000,
        },
        blaze_object_id_list: vec![1001],
    };
    let edat_s = edat.to_heat2();
    assert_eq!(edat_s.fields.len(), 8);
    assert!(edat_s.get(tags::CTY).is_none());
    assert!(edat_s.get(tags::UATT).is_none());

    let upd = UserSessionExtendedDataUpdate {
        extended_data: edat.clone(),
        user_id: 1001,
    };
    let upd_wire = encode_tdf(&upd.to_heat2());
    assert_eq!(
        UserSessionExtendedDataUpdate::from_heat2(&decode_tdf(&upd_wire).unwrap()).unwrap(),
        upd
    );

    let lookup = LookupUsersResponse {
        users: vec![UserData {
            extended_data: edat,
            status_flags: 1,
            user: uid,
        }],
    };
    let lookup_wire = encode_tdf(&lookup.to_heat2());
    assert_eq!(
        LookupUsersResponse::from_heat2(&decode_tdf(&lookup_wire).unwrap()).unwrap(),
        lookup
    );
}
