//! The messages between Nexus nodes that lease a device to another node's VM.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::nexus::v1::{
    peer_remote_device_target::Target, PeerAttachRemoteDeviceRequest,
    PeerAttachRemoteDeviceResponse, PeerRemoteDeviceTarget,
    ClaimRemoteDeviceOwnershipRequest, ClaimRemoteDeviceOwnershipResponse, ClusterStateSnapshot,
    ConfirmRemoteDevicePeerLeaseRequest, ConfirmRemoteDevicePeerLeaseResponse,
    CreateRemoteDevicePeerBridgeRequest, CreateRemoteDevicePeerBridgeResponse,
    DeleteRemoteDevicePeerBridgeRequest, NotifyRemoteDevicePeerLeaseEndedRequest,
    PeerExtendRemoteDeviceLeaseRequest, PeerLeaseRemoteDeviceRequest,
    PeerUnleaseRemoteDeviceRequest, QueryLocalRemoteDevicesRequest,
    QueryLocalRemoteDevicesResponse, RecordRemoteDeviceCoverageRequest,
    RecordRemoteDeviceCoverageResponse, ReleaseRemoteDeviceOwnershipRequest,
    ReleaseRemoteDeviceOwnershipResponse, RemoteDevicePeerError, RemoteDevicePeerErrorCode,
    RemoteDevicePeerStreamCloseFrame, RemoteDevicePeerStreamOpenRequest,
    RemoteDevicePeerStreamOpenResponse, RenewRemoteDeviceOwnershipRequest,
    RenewRemoteDeviceOwnershipResponse, ResolveRemoteDevicePeerVmRequest,
    ResolveRemoteDevicePeerVmResponse, SyncRemoteDeviceLeaseProjectionRequest,
    SyncRemoteDeviceLeaseProjectionResponse, UpdateRemoteDevicePeerBridgeRequest,
    UpdateRemoteDevicePeerBridgeResponse,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    sample_file(&format!("remote_device_peer_{name}"))
}

fn sample_file<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!(
        "{}/../samples/nexus/v1/{name}.json",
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
    assert_eq!(request.expected_registration_epoch, 3);
    assert_eq!(request.caller.unwrap().credential_scopes, ["device:use"]);
    let response: QueryLocalRemoteDevicesResponse = sample("query_response");
    assert_eq!(response.devices[0].active_lease_generation, 7);
    assert_eq!(response.devices[1].active_lease_generation, 0);
    assert_eq!(response.devices[0].registration_epoch, 3);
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
fn attach() {
    let vm: PeerAttachRemoteDeviceRequest = sample("attach_request_vm");
    let Some(Target::Vm(run)) = vm.target.unwrap().target else {
        panic!("want a VM target");
    };
    assert_eq!(run.vm_instance_id, "run-1");
    let job: PeerAttachRemoteDeviceRequest = sample("attach_request_job");
    let caller = job.caller.unwrap();
    assert_ne!(job.worker_principal, caller.subject);
    assert_eq!(caller.origin_node_id, job.target_node_id);
    assert_job(job.target);
    let attached: PeerAttachRemoteDeviceResponse = sample("attach_response");
    assert_eq!(attached.lease_generation, 7);
    let conflict: RemoteDevicePeerError = sample("error_request_id_conflict");
    assert_eq!(conflict.code(), RemoteDevicePeerErrorCode::RequestIdConflict);
}

fn assert_job(target: Option<PeerRemoteDeviceTarget>) {
    let Some(Target::Job(job)) = target.unwrap().target else {
        panic!("want a job target");
    };
    assert_eq!(job.attempt_id, "attempt-2");
}

#[test]
fn bridges_of_a_job() {
    let create: CreateRemoteDevicePeerBridgeRequest = sample("bridge_create_request_job");
    assert!(create.vm_id.is_empty() && create.vm_instance_id.is_empty());
    assert_job(create.target);
    let update: UpdateRemoteDevicePeerBridgeRequest = sample("bridge_update_request_job");
    assert_job(update.target);
    let delete: DeleteRemoteDevicePeerBridgeRequest = sample("bridge_delete_request_job");
    assert_job(delete.target);
    let confirm: ConfirmRemoteDevicePeerLeaseRequest = sample("confirm_request_job");
    assert_job(confirm.target);
    let ended: NotifyRemoteDevicePeerLeaseEndedRequest = sample("lease_ended_request_job");
    assert_job(ended.target);
}

#[test]
fn committed_or_pending() {
    let pending: ConfirmRemoteDevicePeerLeaseResponse = sample("confirm_response");
    assert!(pending.active && !pending.committed);
    let committed: ConfirmRemoteDevicePeerLeaseResponse = sample("confirm_response_committed");
    assert!(committed.active && committed.committed);
    let open: RemoteDevicePeerStreamOpenRequest = sample("stream_open_request_job");
    assert!(open.vm_id.is_empty() && open.vm_instance_id.is_empty());
}

#[test]
fn target_is_a_vm_or_a_job() {
    let both = r#"{"target":{"vm":{"vm_id":"vm-1"},"job":{"job_id":"job-1"}}}"#;
    assert!(from_wire_json::<DeleteRemoteDevicePeerBridgeRequest>(both).is_err());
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
    assert_eq!(delete.registration_epoch, create.registration_epoch);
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
    let stale: RemoteDevicePeerError = sample("error_stale_epoch");
    assert_eq!(stale.code(), RemoteDevicePeerErrorCode::StaleRegistrationEpoch);
    assert_eq!(stale.registration_epoch, 3);
}

#[test]
fn ownership() {
    let claim: ClaimRemoteDeviceOwnershipRequest = sample("ownership_claim_request");
    let claimed: ClaimRemoteDeviceOwnershipResponse = sample("ownership_claim_response");
    assert_eq!(claimed.registration_epoch, claim.expected_prev_epoch + 1);
    assert_eq!(claimed.projection_revision, 0);
    let renew: RenewRemoteDeviceOwnershipRequest = sample("ownership_renew_request");
    assert_eq!(renew.expected_registration_epoch, claimed.registration_epoch);
    let renewed: RenewRemoteDeviceOwnershipResponse = sample("ownership_renew_response");
    assert_eq!(renewed.registration_epoch, claimed.registration_epoch);
    let release: ReleaseRemoteDeviceOwnershipRequest = sample("ownership_release_request");
    assert_eq!(release.session_id, claim.session_id);
    let released: ReleaseRemoteDeviceOwnershipResponse = sample("ownership_release_response");
    assert!(released.released);
    let coverage: RecordRemoteDeviceCoverageRequest = sample("ownership_coverage_request");
    let covered: RecordRemoteDeviceCoverageResponse = sample("ownership_coverage_response");
    assert_eq!(covered.covered_at_index, coverage.covered_at_index);
}

#[test]
fn lease_projection() {
    let grant: SyncRemoteDeviceLeaseProjectionRequest =
        sample("ownership_lease_projection_request");
    assert_eq!(grant.lease.unwrap().lease_id, "l1");
    let synced: SyncRemoteDeviceLeaseProjectionResponse =
        sample("ownership_lease_projection_response");
    assert_eq!(synced.projection_revision, grant.expected_projection_revision + 1);
    let clear: SyncRemoteDeviceLeaseProjectionRequest =
        sample("ownership_lease_projection_clear_request");
    assert!(clear.lease.is_none());
    assert_eq!(clear.expected_projection_revision, synced.projection_revision);
}

#[test]
fn snapshot_keeps_tombstones() {
    let snapshot: ClusterStateSnapshot = sample_file("cluster_state_snapshot_remote_devices");
    let [owned, tombstone] = &snapshot.remote_devices[..] else {
        panic!("want two rows");
    };
    assert!(owned.active && owned.lease.is_some());
    assert!(!tombstone.active && tombstone.lease.is_none());
    assert_eq!(tombstone.registration_epoch, 5);
}
