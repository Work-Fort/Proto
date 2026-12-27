//! The messages between Nexus nodes that lease a device to another node's VM.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::nexus::v1::{
    ConfirmRemoteDevicePeerLeaseRequest, ConfirmRemoteDevicePeerLeaseResponse,
    CreateRemoteDevicePeerBridgeRequest, CreateRemoteDevicePeerBridgeResponse,
    DeleteRemoteDevicePeerBridgeRequest, NotifyRemoteDevicePeerLeaseEndedRequest,
    PeerExtendRemoteDeviceLeaseRequest, PeerLeaseRemoteDeviceRequest,
    PeerUnleaseRemoteDeviceRequest, QueryLocalRemoteDevicesRequest,
    QueryLocalRemoteDevicesResponse, RemoteDevicePeerError, RemoteDevicePeerErrorCode,
    RemoteDevicePeerStreamCloseFrame, RemoteDevicePeerStreamOpenRequest,
    RemoteDevicePeerStreamOpenResponse, ResolveRemoteDevicePeerVmRequest,
    ResolveRemoteDevicePeerVmResponse, UpdateRemoteDevicePeerBridgeRequest,
    UpdateRemoteDevicePeerBridgeResponse,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!(
        "{}/../samples/nexus/v1/remote_device_peer_{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn query() {
    let request: QueryLocalRemoteDevicesRequest = sample("query_request");
    assert_eq!(request.caller.unwrap().credential_scopes, ["device:use"]);
    let response: QueryLocalRemoteDevicesResponse = sample("query_response");
    assert_eq!(response.devices[0].active_lease_generation, 7);
    assert_eq!(response.devices[1].active_lease_generation, 0);
}

#[test]
fn leases() {
    let lease: PeerLeaseRemoteDeviceRequest = sample("lease_request");
    assert_eq!(lease.caller.unwrap().origin_node_id, "node-c");
    let extend: PeerExtendRemoteDeviceLeaseRequest = sample("extend_request");
    assert_eq!(extend.expected_lease_generation, 7);
    let unlease: PeerUnleaseRemoteDeviceRequest = sample("unlease_request");
    assert_eq!(unlease.lease_generation, 7);
}

#[test]
fn bridges() {
    let resolve: ResolveRemoteDevicePeerVmRequest = sample("resolve_vm_request");
    assert_eq!(resolve.vm_ref, "build-vm");
    let resolved: ResolveRemoteDevicePeerVmResponse = sample("resolve_vm_response");
    let create: CreateRemoteDevicePeerBridgeRequest = sample("bridge_create_request");
    assert_eq!(create.vm_instance_id, resolved.vm_instance_id);
    let created: CreateRemoteDevicePeerBridgeResponse = sample("bridge_create_response");
    assert_eq!(created.lease_generation, create.lease_generation);
    let update: UpdateRemoteDevicePeerBridgeRequest = sample("bridge_update_request");
    assert_eq!(update.caller.unwrap().subject, "u-1");
    let updated: UpdateRemoteDevicePeerBridgeResponse = sample("bridge_update_response");
    assert_eq!(updated.expires_at, update.expires_at);
    let delete: DeleteRemoteDevicePeerBridgeRequest = sample("bridge_delete_request");
    assert_eq!(delete.lease_generation, 7);
}

#[test]
fn confirmation_and_end() {
    let confirm: ConfirmRemoteDevicePeerLeaseRequest = sample("confirm_request");
    assert_eq!(confirm.vm_node_id, "node-b");
    let confirmed: ConfirmRemoteDevicePeerLeaseResponse = sample("confirm_response");
    assert!(confirmed.active && confirmed.error.is_none());
    let stale: ConfirmRemoteDevicePeerLeaseResponse = sample("confirm_response_stale");
    assert!(!stale.active);
    assert_eq!(stale.error.unwrap().code(), RemoteDevicePeerErrorCode::StaleGeneration);
    let ended: NotifyRemoteDevicePeerLeaseEndedRequest = sample("lease_ended_request");
    assert_eq!(ended.reason, "vm stopped");
}

#[test]
fn streams_and_error() {
    let open: RemoteDevicePeerStreamOpenRequest = sample("stream_open_request");
    assert_eq!(open.lease_generation, 7);
    let accepted: RemoteDevicePeerStreamOpenResponse = sample("stream_open_response");
    assert!(accepted.ok);
    let refused: RemoteDevicePeerStreamOpenResponse = sample("stream_open_response_refused");
    assert!(!refused.ok && refused.error.is_some());
    let close: RemoteDevicePeerStreamCloseFrame = sample("stream_close");
    assert_eq!(close.side, "tcp");
    let error: RemoteDevicePeerError = sample("error");
    assert_eq!(error.code(), RemoteDevicePeerErrorCode::VmInstanceMismatch);
}
