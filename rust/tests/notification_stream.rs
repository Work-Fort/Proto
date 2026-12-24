//! The badge and keepalive frames of Flow's notification stream.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::flow::v1::{NotificationBadge, NotificationKeepalive};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn badge() {
    let some: NotificationBadge = sample("flow/v1/notification_badge.json");
    assert_eq!((some.r#type.as_str(), some.count), ("badge", Some(3)));
    let zero: NotificationBadge = sample("flow/v1/notification_badge_zero.json");
    assert_eq!(zero.count, Some(0));
    let missing: NotificationBadge = from_wire_json(r#"{"type":"badge"}"#).unwrap();
    assert_eq!(missing.count, None);
}

#[test]
fn keepalive() {
    let ping: NotificationKeepalive = sample("flow/v1/notification_keepalive_ping.json");
    assert_eq!(ping.r#type, "ping");
    let pong: NotificationKeepalive = sample("flow/v1/notification_keepalive_pong.json");
    assert_eq!(pong.r#type, "pong");
}
