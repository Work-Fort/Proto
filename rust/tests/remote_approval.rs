//! Signed remote approvals, the socket messages that sign them, and the
//! signatures Flow passes on.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::{
    ApproveWorkItemRequest, InstanceItemEvent, ItemGate, ListWorkItemApprovalsResponse,
    RejectWorkItemRequest, TemplateStep,
};
use workfort_proto::workfort::scope::v1::{
    RemoteApprovalRequest, RemoteApprovalStatement, SudoApprovalDeviceKeyFrame,
    SudoApprovalErrorFrame, SudoApprovalRequestFrame, SudoApprovalSignFrame,
    SudoApprovalSignedFrame,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let got: serde_json::Value = serde_json::from_str(&got).unwrap();
    assert_eq!(got, want, "{name}");
    msg
}

fn parse<T: DeserializeOwned>(bytes: &[u8]) -> T {
    from_wire_json(std::str::from_utf8(bytes).unwrap()).unwrap()
}

#[test]
fn sign_and_signed() {
    let key: SudoApprovalDeviceKeyFrame = sample("scope/v1/sudo_approval_device_key.json");
    let sign: SudoApprovalSignFrame = sample("scope/v1/sudo_approval_sign.json");
    let signed: SudoApprovalSignedFrame = sample("scope/v1/sudo_approval_signed.json");
    assert_eq!(key.r#type, "device_key");
    assert_eq!(
        (sign.r#type.as_str(), sign.decision.as_str()),
        ("sign", "approve")
    );
    assert_eq!(signed.r#type, "signed");
    assert_eq!(
        (&signed.key_id, &signed.algorithm),
        (&key.key_id, &key.algorithm)
    );

    let request: RemoteApprovalRequest = parse(&sign.request);
    let statement: RemoteApprovalStatement = parse(&signed.statement);
    assert_eq!(request, sample("scope/v1/remote_approval_request.json"));
    assert_eq!(statement, sample("scope/v1/remote_approval_statement.json"));
    assert_eq!(request.argv, ["bash", "setup.sh", ""]);
    assert_eq!(statement.request_id, request.id);
    assert_eq!(signed.id, request.id);
    assert_eq!(statement.machine_id, request.machine_id);
    assert_eq!(statement.purpose, "workfort-remote-approval");

    let error: SudoApprovalErrorFrame = sample("scope/v1/sudo_approval_error_unparsed.json");
    assert_eq!(error.id, "");
}

#[test]
fn preparation_output() {
    let remote: RemoteApprovalRequest = sample("scope/v1/remote_approval_request_details.json");
    let local: SudoApprovalRequestFrame = sample("scope/v1/sudo_approval_request_details.json");
    let want = Some("Changes:\n\t~ web: v1 -> v2 <b>\n1 to update\n");
    assert_eq!(remote.details.as_deref(), want);
    assert_eq!(local.details.as_deref(), want);
    assert!(!remote.inline_approve && !local.inline_approve);
    let without: RemoteApprovalRequest = sample("scope/v1/remote_approval_request.json");
    assert_eq!(without.details, None);
}

#[test]
fn signed_decisions() {
    let approve: ApproveWorkItemRequest = sample("flow/v1/approve_work_item_request_signed.json");
    let signature = approve.signature.unwrap();
    assert_eq!(signature.statement, [0x00, 0xff, 0xfe, 0xfb, 0xef, 0xbe]);
    let reject: RejectWorkItemRequest = sample("flow/v1/reject_work_item_request_signed.json");
    assert_eq!(reject.signature.as_ref(), Some(&signature));
    let list: ListWorkItemApprovalsResponse =
        sample("flow/v1/list_work_item_approvals_response.json");
    assert_eq!(list.approvals[0].signature.as_ref(), Some(&signature));
    assert_eq!(list.approvals[1].signature, None);

    let step: TemplateStep = sample("flow/v1/template_step_signed_gate.json");
    let approval = step.approval.unwrap();
    assert!(approval.require_signature && approval.allow_non_approver_close);
    let gate: ItemGate = sample("flow/v1/item_gate_signed.json");
    assert!(gate.require_signature);
    let gate: ItemGate = sample("flow/v1/item_gate_container_image.json");
    assert!(!gate.require_signature);
    let event: InstanceItemEvent = sample("flow/v1/instance_item_event.json");
    assert_eq!(event.event, "gate.approved");
}
