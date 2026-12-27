//! The file that tells a running VM which leased devices it can reach.

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::nexus::v1::RemoteDeviceEndpointSnapshot;

/// Reads a sample and checks that it is written back unchanged.
fn sample(name: &str) -> RemoteDeviceEndpointSnapshot {
    let path = format!("{}/../samples/nexus/v1/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: RemoteDeviceEndpointSnapshot = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn first_snapshot_is_empty() {
    let empty = sample("remote_device_endpoints_empty");
    assert_eq!(empty.revision, 1);
    assert!(empty.endpoints.is_empty());
}

#[test]
fn snapshot_with_leases() {
    let snapshot = sample("remote_device_endpoints");
    assert_eq!(snapshot.vm_instance_id, "run-1");
    assert_eq!(snapshot.revision, 2);
    assert_eq!(snapshot.endpoints[0].endpoint, "10.0.0.1:5555");
    assert_eq!(snapshot.endpoints[1].expires_at, "");
}

#[test]
fn missing_revision_reads_as_zero() {
    let msg: RemoteDeviceEndpointSnapshot = from_wire_json(r#"{"vm_instance_id":"run-1"}"#).unwrap();
    assert_eq!(msg.revision, 0);
}
