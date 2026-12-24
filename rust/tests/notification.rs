//! The `critical` urgency tier of the shared notification frame.

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::common::v1::Notification;

#[test]
fn critical_sample_round_trips() {
    let path = format!(
        "{}/../samples/common/v1/notification_critical.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: Notification = from_wire_json(&raw).unwrap();
    assert_eq!(msg.urgency, "critical");
    assert_eq!(msg.sound.as_deref(), Some("critical"));
    // Rust writes timestamps with +00:00 instead of Z (see wire.rs).
    let want: serde_json::Value = serde_json::from_str(&raw.replace("Z\"", "+00:00\"")).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want);
}
