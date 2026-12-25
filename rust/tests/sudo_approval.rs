//! The messages of the local sudo approval socket.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::scope::v1::{
    SudoApprovalAnswerFrame, SudoApprovalErrorFrame, SudoApprovalRequestFrame,
    SudoApprovalResolvedFrame,
};

/// Reads a sample and checks that it is written as one line that reads back
/// the same.
fn sample<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(name: &str) -> T {
    let path = format!("{}/../samples/scope/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let line = to_wire_json(&msg).unwrap();
    assert!(!line.contains(['\r', '\n']), "{name}: {line}");
    assert_eq!(from_wire_json::<T>(&line).unwrap(), msg, "{name}");
    msg
}

#[test]
fn request() {
    let command: SudoApprovalRequestFrame = sample("sudo_approval_request.json");
    assert_eq!(command.r#type, "request");
    assert_eq!(command.argv, ["systemctl", "restart", "nginx"]);
    assert!(command.inline_approve && command.script.is_none());
    assert_eq!(command.expires_at.unwrap().seconds, 1_798_171_800);

    let script: SudoApprovalRequestFrame = sample("sudo_approval_request_script.json");
    assert_eq!(script.argv, ["bash", "setup.sh", ""]);
    assert_eq!(
        script.script.as_deref(),
        Some("#!/bin/bash\nset -eu\necho \"héllo\"\n")
    );
    assert_eq!(script.warnings.len(), 2);
    assert!(!script.inline_approve);
}

#[test]
fn empty_script_is_not_absent() {
    let raw = r#"{"id":"req-1","script":"","type":"request"}"#;
    let msg: SudoApprovalRequestFrame = from_wire_json(raw).unwrap();
    assert_eq!(msg.script.as_deref(), Some(""));
    assert_eq!(to_wire_json(&msg).unwrap(), raw);
}

#[test]
fn answer() {
    let answer: SudoApprovalAnswerFrame = sample("sudo_approval_answer.json");
    assert_eq!(answer.r#type, "answer");
    assert_eq!(answer.decision, "approve");
    let missing: SudoApprovalAnswerFrame =
        from_wire_json(r#"{"type":"answer","id":"req-1"}"#).unwrap();
    assert_eq!(missing.decision, "");
    for raw in [
        r#"{"type":"answer","id":"req-1","decision":true}"#,
        r#"{"type":"answer","id":"req-1","decision":"approve""#,
    ] {
        assert!(from_wire_json::<SudoApprovalAnswerFrame>(raw).is_err());
    }
}

#[test]
fn resolved_and_error() {
    let approved: SudoApprovalResolvedFrame = sample("sudo_approval_resolved.json");
    assert_eq!(approved.r#type, "resolved");
    assert_eq!(
        (approved.outcome.as_str(), approved.resolved_by.as_str()),
        ("approved", "admin")
    );
    let expired: SudoApprovalResolvedFrame = sample("sudo_approval_expired.json");
    assert_eq!(
        (expired.outcome.as_str(), expired.resolved_by.as_str()),
        ("expired", "")
    );
    let error: SudoApprovalErrorFrame = sample("sudo_approval_error.json");
    assert_eq!(error.r#type, "error");
    assert_eq!(error.code, "already_resolved");
}
