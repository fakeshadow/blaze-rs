use super::*;
use blaze_proto::Fire2Frame;
use bytes::Bytes;

#[test]
fn hub_register_reconnect_safety_and_fanout() {
    let hub: SessionHub<Fire2Frame, String> = SessionHub::new();

    let (tx1, mut rx1) = mpsc::channel(8);
    let sid1 = hub.alloc_session_id();
    hub.register_with_session_key(
        sid1,
        1001,
        "skey-old",
        "conn1".into(),
        NotifSender::bounded(tx1),
    );
    assert_eq!(hub.online_count(), 1);
    assert_eq!(hub.get_by_blaze_id(1001).as_deref(), Some("conn1"));
    assert_eq!(hub.get_by_session_key("skey-old").as_deref(), Some("conn1"));
    assert_eq!(hub.resolve_session_key("skey-old"), Some((sid1, 1001)));

    // Reconnect for same blaze_id replaces active session without stale disconnect clobbering it.
    let (tx2, mut rx2) = mpsc::unbounded_channel();
    let sid2 = hub.alloc_session_id();
    hub.register_with_session_key(
        sid2,
        1001,
        "skey-new",
        "conn2".into(),
        NotifSender::unbounded(tx2),
    );
    assert_eq!(hub.online_count(), 1);
    assert!(hub.get_by_session_key("skey-old").is_none());
    assert_eq!(hub.get_by_session_key("skey-new").as_deref(), Some("conn2"));
    assert_eq!(hub.resolve_session_key("skey-new"), Some((sid2, 1001)));
    assert!(!hub.remove_if_session_matches(1001, sid1));
    assert_eq!(hub.get_by_blaze_id(1001).as_deref(), Some("conn2"));

    let notif = Fire2Frame::notification(0x7802, 1, Bytes::from_static(b"hi"));
    assert!(hub.send_to_blaze_id(1001, notif.clone()));
    assert!(rx1.try_recv().is_err());
    assert_eq!(rx2.try_recv().unwrap(), notif);

    let ordered_a = Fire2Frame::notification(0x7802, 2, Bytes::from_static(b"add"));
    let ordered_b = Fire2Frame::notification(0x7802, 5, Bytes::from_static(b"upd"));
    assert!(hub.update_and_send_by_blaze_id(1001, |st| {
        st.push_str(":sub");
        [ordered_a.clone(), ordered_b.clone()]
    }));
    assert!(!hub.update_and_send_by_blaze_id(9999, |_| Vec::<Fire2Frame>::new()));
    assert_eq!(hub.get_by_blaze_id(1001).as_deref(), Some("conn2:sub"));
    assert_eq!(rx2.try_recv().unwrap(), ordered_a);
    assert_eq!(rx2.try_recv().unwrap(), ordered_b);

    assert!(hub.remove_if_session_matches(1001, sid2));
    assert_eq!(hub.online_count(), 0);
    assert!(hub.get_by_session_key("skey-new").is_none());
}
