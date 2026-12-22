//! App state bodies of workfort.combine.v1.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::combine::v1::*;

/// Reads a sample and checks that it survives a round trip unchanged.
fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!(
        "{}/../samples/combine/v1/app_state/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    // Rust writes timestamps with +00:00 instead of Z (see wire.rs).
    let want: serde_json::Value = serde_json::from_str(&raw.replace("Z\"", "+00:00\"")).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn slots_and_snapshots() {
    let req: ListAppStateSlotsRequest = sample("list_app_state_slots_request");
    assert!(req.conflicts_only);
    let list: ListAppStateSlotsResponse = sample("list_app_state_slots_response");
    let shared = &list.slots[0];
    assert_eq!(shared.shared_by.as_ref().unwrap().display_name, "Robin");
    // The sender's slot ID is never shown.
    assert_eq!(shared.forked_from.as_ref().unwrap().slot_id, "");
    assert!(list.slots[2].shared_by.is_none() && list.slots[2].forked_from.is_none());

    let history: ListAppStateSnapshotsResponse = sample("list_app_state_snapshots_response");
    assert!(history.snapshots[0].conflict && history.snapshots[0].revision == 0);
    assert!(!history.snapshots[1].conflict && history.snapshots[1].revision == 2);

    let fork: ForkAppStateSnapshotRequest = sample("fork_app_state_snapshot_request");
    let forked: ForkAppStateSnapshotResponse = sample("fork_app_state_snapshot_response");
    assert_eq!(forked.slot.unwrap().build, fork.destination);
}

#[test]
fn load_and_write() {
    let load: LoadAppStateRequest = sample("load_app_state_request");
    assert_eq!(load.grant.unwrap().slot_id, "slot_1");
    let loaded: LoadAppStateResponse = sample("load_app_state_response");
    let done: CompleteAppStateWriteResponse = sample("complete_app_state_write_response");
    assert_eq!(loaded.snapshot, done.snapshot);
    let empty: LoadAppStateResponse = sample("load_app_state_response_empty");
    assert!(empty.snapshot.is_none());

    let begin: BeginAppStateWriteRequest = sample("begin_app_state_write_request");
    assert_eq!(begin.expected_revision, Some(1));
    let first: BeginAppStateWriteRequest = sample("begin_app_state_write_request_first");
    assert_eq!(first.expected_revision, Some(0));
    let missing: BeginAppStateWriteRequest = from_wire_json(r#"{"idempotency_key":"k"}"#).unwrap();
    assert_eq!(missing.expected_revision, None);
    let next: BeginAppStateWriteResponse = sample("begin_app_state_write_response");
    assert_eq!(next.missing_sha256, [begin.files[1].sha256.clone()]);
}

#[test]
fn sharing() {
    let share: ShareAppStateSnapshotRequest = sample("share_app_state_snapshot_request");
    assert_eq!(share.recipient_user_ids, ["usr_2", "usr_3"]);
    let list: ListAppStateInvitationsResponse = sample("list_app_state_invitations_response");
    let pending = &list.invitations[0];
    assert_eq!(pending.state, "pending");
    assert!(pending.sender.is_some() && pending.expires_at.is_some());
    assert_ne!(pending.source_build, pending.destination_build);
    let accept: AcceptAppStateInvitationRequest = sample("accept_app_state_invitation_request");
    assert_eq!(accept.idempotency_key, "accept-1");
    let accepted: AcceptAppStateInvitationResponse = sample("accept_app_state_invitation_response");
    assert_eq!(accepted.slot.unwrap().shared_by, pending.sender);
    let declined: DeclineAppStateInvitationResponse = sample("decline_app_state_invitation_response");
    assert_eq!(declined.invitation.unwrap().state, "declined");
}

#[test]
fn errors() {
    for code in [
        "not_found",
        "stale_revision",
        "wrong_app",
        "too_large",
        "too_many_requests",
    ] {
        let err: AppStateError = sample(&format!("app_state_error_{code}"));
        assert_eq!(err.code, code);
        assert_eq!(err.conflict.is_some(), code == "stale_revision");
        assert_eq!(err.retry_after_seconds > 0, code == "too_many_requests");
    }
    let stale: AppStateError = sample("app_state_error_stale_revision");
    let conflict = stale.conflict.unwrap();
    assert_eq!(conflict.snapshot_id, "snap_3");
    assert_eq!(conflict.current_revision, 2);
}
