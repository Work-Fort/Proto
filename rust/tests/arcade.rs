//! Player save bodies of workfort.arcade.v1.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::arcade::v1::*;

/// Reads a sample and checks that it survives a round trip unchanged.
fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!(
        "{}/../samples/arcade/v1/{name}.json",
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
    let req: ListSaveSlotsRequest = sample("list_save_slots_request");
    assert!(req.conflicts_only);
    let list: ListSaveSlotsResponse = sample("list_save_slots_response");
    let shared = &list.slots[0];
    assert_eq!(shared.shared_by.as_ref().unwrap().display_name, "Robin");
    // The sender's slot ID is never shown.
    assert_eq!(shared.forked_from.as_ref().unwrap().slot_id, "");
    assert!(list.slots[2].shared_by.is_none() && list.slots[2].forked_from.is_none());

    let history: ListSaveSnapshotsResponse = sample("list_save_snapshots_response");
    assert!(history.snapshots[0].conflict && history.snapshots[0].revision == 0);
    assert!(!history.snapshots[1].conflict && history.snapshots[1].revision == 2);

    let fork: ForkSaveSnapshotRequest = sample("fork_save_snapshot_request");
    let forked: ForkSaveSnapshotResponse = sample("fork_save_snapshot_response");
    assert_eq!(forked.slot.unwrap().build, fork.destination);
}

#[test]
fn load_and_save() {
    let load: LoadSaveRequest = sample("load_save_request");
    assert_eq!(load.grant.unwrap().slot_id, "slot_1");
    let loaded: LoadSaveResponse = sample("load_save_response");
    let done: CompleteSaveResponse = sample("complete_save_response");
    assert_eq!(loaded.snapshot, done.snapshot);
    let empty: LoadSaveResponse = sample("load_save_response_empty");
    assert!(empty.snapshot.is_none());

    let begin: BeginSaveRequest = sample("begin_save_request");
    assert_eq!(begin.expected_revision, Some(1));
    let first: BeginSaveRequest = sample("begin_save_request_first");
    assert_eq!(first.expected_revision, Some(0));
    let missing: BeginSaveRequest = from_wire_json(r#"{"idempotency_key":"k"}"#).unwrap();
    assert_eq!(missing.expected_revision, None);
    let next: BeginSaveResponse = sample("begin_save_response");
    assert_eq!(next.missing_sha256, [begin.files[1].sha256.clone()]);
}

#[test]
fn sharing() {
    let share: ShareSaveSnapshotRequest = sample("share_save_snapshot_request");
    assert_eq!(share.recipient_user_ids, ["usr_2", "usr_3"]);
    let list: ListSaveInvitationsResponse = sample("list_save_invitations_response");
    let pending = &list.invitations[0];
    assert_eq!(pending.state, "pending");
    assert!(pending.sender.is_some() && pending.expires_at.is_some());
    assert_ne!(pending.source_build, pending.destination_build);
    let accept: AcceptSaveInvitationRequest = sample("accept_save_invitation_request");
    assert_eq!(accept.idempotency_key, "accept-1");
    let accepted: AcceptSaveInvitationResponse = sample("accept_save_invitation_response");
    assert_eq!(accepted.slot.unwrap().shared_by, pending.sender);
    let declined: DeclineSaveInvitationResponse = sample("decline_save_invitation_response");
    assert_eq!(declined.invitation.unwrap().state, "declined");
}

#[test]
fn errors() {
    for code in [
        "not_found",
        "stale_revision",
        "wrong_game",
        "too_large",
        "too_many_requests",
    ] {
        let err: SaveError = sample(&format!("save_error_{code}"));
        assert_eq!(err.code, code);
        assert_eq!(err.conflict.is_some(), code == "stale_revision");
        assert_eq!(err.retry_after_seconds > 0, code == "too_many_requests");
    }
    let stale: SaveError = sample("save_error_stale_revision");
    let conflict = stale.conflict.unwrap();
    assert_eq!(conflict.snapshot_id, "snap_3");
    assert_eq!(conflict.current_revision, 2);
}
