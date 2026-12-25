//! The messages of the local sudo approval socket.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::scope::v1::{
    SudoApprovalAnswerFrame, SudoApprovalErrorFrame, SudoApprovalFinishedAckFrame,
    SudoApprovalFinishedFrame, SudoApprovalRequestFrame, SudoApprovalResolvedFrame,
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
    assert_eq!(command.created_at.unwrap().seconds, 1_798_171_200);
    assert!(command.expires_at.is_none());
    assert_eq!(command.notify_agent_id.as_deref(), Some("agent-1"));

    let script: SudoApprovalRequestFrame = sample("sudo_approval_request_script.json");
    assert_eq!(script.argv, ["bash", "setup.sh", ""]);
    assert_eq!(
        script.script.as_deref(),
        Some("#!/bin/bash\nset -eu\necho \"héllo\"\n")
    );
    assert_eq!(script.warnings.len(), 2);
    assert!(!script.inline_approve);
    assert_eq!(script.created_at.unwrap().seconds, 1_798_171_200);
    assert_eq!(script.expires_at.unwrap().seconds, 1_798_171_800);
    assert!(script.notify_agent_id.is_none());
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

#[test]
fn finished() {
    let completed: SudoApprovalFinishedFrame = sample("sudo_approval_finished.json");
    assert_eq!(completed.r#type, "finished");
    assert_eq!(completed.notify_agent_id, "agent-1");
    assert_eq!(completed.result, "completed");
    assert_eq!(completed.exit_code, Some(0));
    assert!(to_wire_json(&completed)
        .unwrap()
        .contains(r#""exit_code":0"#));

    let not_run: SudoApprovalFinishedFrame = sample("sudo_approval_finished_not_run.json");
    assert_eq!(not_run.result, "not_run");
    assert_eq!(not_run.exit_code, None);
    assert!(!to_wire_json(&not_run).unwrap().contains("exit_code"));

    let ack: SudoApprovalFinishedAckFrame = sample("sudo_approval_finished_ack.json");
    assert_eq!(
        (ack.r#type.as_str(), ack.id.as_str()),
        ("finished_ack", "req-1")
    );
}
