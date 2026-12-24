//! Bodies of Nexus's job, queue, state and usage endpoints.

use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{
    ImportServerStatesRequest, ListJobsResponse, MachineUsageReport, QueueState,
    ReserveQueueRequest, ResolveEngineStateRequest, SetJobPriorityRequest,
};

/// Rust writes a double as `24.0`, the samples as `24`: compare the values.
fn numbers_as_f64(v: Value) -> Value {
    match v {
        Value::Number(n) => Value::from(n.as_f64().unwrap()),
        Value::Array(a) => a.into_iter().map(numbers_as_f64).collect(),
        Value::Object(o) => o.into_iter().map(|(k, v)| (k, numbers_as_f64(v))).collect(),
        other => other,
    }
}

macro_rules! assert_round_trip {
    ($raw:expr, $ty:ty) => {{
        let raw: &str = $raw;
        let msg: $ty = from_wire_json(raw).unwrap();
        let got: Value = serde_json::from_str(&to_wire_json(&msg).unwrap()).unwrap();
        let want: Value = serde_json::from_str(raw).unwrap();
        assert_eq!(numbers_as_f64(got), numbers_as_f64(want));
    }};
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/nexus/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(&sample("list_jobs_response"), ListJobsResponse);
    assert_round_trip!(&sample("queue_state"), QueueState);
    assert_round_trip!(&sample("set_job_priority_request"), SetJobPriorityRequest);
    assert_round_trip!(&sample("reserve_queue_request"), ReserveQueueRequest);
    assert_round_trip!(
        &sample("import_server_states_request"),
        ImportServerStatesRequest
    );
    assert_round_trip!(&sample("machine_usage_report"), MachineUsageReport);
}

#[test]
fn reads_todays_numeric_change_counter() {
    let queue: QueueState = from_wire_json(r#"{"seq":42}"#).unwrap();
    assert_eq!(queue.seq, 42);
}

#[test]
fn null_that_removes_a_flag_stays() {
    assert_round_trip!(r#"{"flags":{"--ctx":null}}"#, ResolveEngineStateRequest);
}
