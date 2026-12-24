//! Answers of Flow's runtime agent start and stop routes.

use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::RuntimeAgentResponse;

/// Reads a sample and checks that it is written back unchanged.
fn sample(name: &str) -> RuntimeAgentResponse {
    let path = format!("{}/../samples/flow/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: RuntimeAgentResponse = from_wire_json(&raw).unwrap();
    let got: serde_json::Value = serde_json::from_str(&to_wire_json(&msg).unwrap()).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(got, want, "{name}");
    msg
}

#[test]
fn start_omits_was_running() {
    let started = sample("runtime_agent_started.json");
    assert_eq!(started.status, "started");
    assert_eq!(started.was_running, None);
}

#[test]
fn stop_reports_was_running() {
    let stopped = sample("runtime_agent_stopped.json");
    assert_eq!(stopped.status, "stopped");
    assert_eq!(stopped.was_running, Some(true));
    let idle = sample("runtime_agent_stopped_not_running.json");
    assert_eq!(idle.status, "stopped");
    assert_eq!(idle.was_running, Some(false));
}
