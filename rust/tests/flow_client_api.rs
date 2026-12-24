//! Bodies of Flow endpoints that only its web UI and CLI call.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::{
    FlowPolicyDocument, ItemWorker, RuleRun, UpdateWorkflowInstanceRequest, WorkflowInstance,
};

macro_rules! round_trip {
    ($name:literal, $ty:ty) => {{
        let path = format!(
            "{}/../samples/flow/v1/{}.json",
            env!("CARGO_MANIFEST_DIR"),
            $name
        );
        let raw = std::fs::read_to_string(path).unwrap();
        let msg: $ty = from_wire_json(&raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        (got, serde_json::from_str::<Value>(&raw).unwrap())
    }};
}

#[test]
fn samples_round_trip() {
    let (got, want) = round_trip!("workflow_instance", WorkflowInstance);
    assert_eq!(got, want);
    let (got, want) = round_trip!("item_worker", ItemWorker);
    assert_eq!(got, want);
    let (got, want) = round_trip!("rule_run", RuleRun);
    assert_eq!(got, want);
    let (got, want) = round_trip!("flow_policy_document", FlowPolicyDocument);
    assert_eq!(got, want);
}

/// The Rust bindings read a null `ui_config` as missing (template.proto says
/// so); empty lists stay.
#[test]
fn update_request_keeps_empty_lists_but_not_null() {
    let (got, mut want) = round_trip!(
        "update_workflow_instance_request",
        UpdateWorkflowInstanceRequest
    );
    assert_eq!(want["rules"], json!([]));
    want.as_object_mut().unwrap().remove("ui_config");
    assert_eq!(got, want);
}

#[test]
fn update_request_tells_missing_team_and_project_from_empty() {
    let missing: UpdateWorkflowInstanceRequest = from_wire_json("{}").unwrap();
    assert_eq!(missing.team_id, None);
    assert_eq!(missing.project_id, None);
    let raw = r#"{"team_id":"","project_id":""}"#;
    let empty: UpdateWorkflowInstanceRequest = from_wire_json(raw).unwrap();
    assert_eq!(empty.team_id.as_deref(), Some(""));
    assert_eq!(empty.project_id.as_deref(), Some(""));
    let got: Value = serde_json::from_str(&to_wire_json(&empty).unwrap()).unwrap();
    assert_eq!(got, serde_json::from_str::<Value>(raw).unwrap());
}

#[test]
fn reads_todays_work_save_key() {
    let w: ItemWorker =
        from_wire_json(r#"{"work_save":{"stop_id":"stop_1","pushed":true}}"#).unwrap();
    assert!(w.work_push.unwrap().pushed);
}
