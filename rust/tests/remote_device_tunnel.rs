//! The control frames of Nexus's remote device tunnel.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::nexus::v1::{
    RegisterRemoteDevicesFrame, RemoteDeviceLeaseUpdatedFrame, RemoteDeviceStreamCloseFrame,
    RemoteDeviceStreamOpenFrame, RemoteDeviceStreamReadyFrame, RemoteDeviceTunnelErrorFrame,
    RemoteDevicesRegisteredFrame,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/nexus/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn registration() {
    let register: RegisterRemoteDevicesFrame = sample("remote_device_register.json");
    assert_eq!(register.r#type, "register");
    assert!(register.devices[0].busy && !register.devices[1].busy);
    let registered: RemoteDevicesRegisteredFrame = sample("remote_device_registered.json");
    assert_eq!(registered.r#type, "registered");
    assert_eq!(registered.devices[0].id, "rdev_1");
}

#[test]
fn lease_updated() {
    let granted: RemoteDeviceLeaseUpdatedFrame = sample("remote_device_lease_updated.json");
    let lease = granted.lease.unwrap();
    assert_eq!(lease.lent_by, "u-1");
    assert_eq!(lease.last_stream_close.unwrap().reason, "busy");
    let ended: RemoteDeviceLeaseUpdatedFrame = sample("remote_device_lease_ended.json");
    assert!(ended.lease.is_none());
    // What Nexus writes by hand.
    let null: RemoteDeviceLeaseUpdatedFrame =
        from_wire_json(r#"{"type":"lease_updated","device_id":"rdev_1","lease":null}"#).unwrap();
    assert_eq!(null, ended);
}

#[test]
fn streams() {
    let open: RemoteDeviceStreamOpenFrame = sample("remote_device_stream_open.json");
    assert_eq!((open.stream_id, open.device_id.as_str()), (1, "rdev_1"));
    let ready: RemoteDeviceStreamReadyFrame = sample("remote_device_stream_ready.json");
    assert_eq!(ready.stream_id, 1);
    let close: RemoteDeviceStreamCloseFrame = sample("remote_device_stream_close.json");
    assert_eq!((close.stream_id, close.reason.as_str()), (1, "busy"));
}

#[test]
fn error() {
    let error: RemoteDeviceTunnelErrorFrame = sample("remote_device_tunnel_error.json");
    assert_eq!(error.code, "frame_too_large");
}
