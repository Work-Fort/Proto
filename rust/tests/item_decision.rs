//! Approving and rejecting a Flow work item, and the item both answer.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::{
    ApproveWorkItemRequest, ItemGate, RejectWorkItemRequest, WorkItem,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/flow/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let got: serde_json::Value = serde_json::from_str(&got).unwrap();
    assert_eq!(got, want, "{name}");
    msg
}

#[test]
fn approve_and_reject() {
    let subject: ApproveWorkItemRequest = sample("approve_work_item_request_subject.json");
    let gate: ItemGate = sample("item_gate_container_image.json");
    assert_eq!(subject.subject_digest, gate.subject.unwrap().digest);
    assert_eq!(subject.commit, None);
    // The null that deletes a key is kept.
    assert!(subject
        .fields_patch
        .unwrap()
        .fields
        .contains_key("last_error"));

    let commit: ApproveWorkItemRequest = sample("approve_work_item_request_commit.json");
    assert_eq!(commit.commit.unwrap().len(), 40);
    assert!(commit.fields_patch.is_none() && commit.transition_id.is_empty());

    let reject: RejectWorkItemRequest = sample("reject_work_item_request.json");
    assert!(!reject.comment.is_empty());
}

#[test]
fn work_item() {
    let item: WorkItem = sample("work_item.json");
    assert_eq!(item.rank, 2048);
    assert_eq!(
        (item.can_write, item.can_comment),
        (Some(true), Some(false))
    );
    assert_eq!(item.external_links.len(), 2);
    assert_eq!(item.sharkfin.unwrap().seq, 1234);

    // Flow's hand-written answer sends rank as a number.
    let item: WorkItem = from_wire_json(r#"{"id":"wi_1","rank":1024}"#).unwrap();
    assert_eq!(item.rank, 1024);
    assert!(item.can_write.is_none() && item.sharkfin.is_none());
}
