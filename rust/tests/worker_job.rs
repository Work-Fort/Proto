//! Bodies of Flow's worker job routes.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::{ListWorkerJobsResponse, RunWorkerJobRequest, WorkerJob};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/flow/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let got: serde_json::Value = serde_json::from_str(&got).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(got, want, "{name}");
    msg
}

#[test]
fn run_request() {
    let full: RunWorkerJobRequest = sample("run_worker_job_request.json");
    assert_eq!(full.commands, ["mise run lint", "mise run test"]);
    assert_eq!(full.env["CI"], "true");
    assert!(full.large);
    assert_eq!(full.spawn_attempt_id, "attempt_1");
    assert_eq!(full.idempotency_key, "key_1");
    let minimal: RunWorkerJobRequest = sample("run_worker_job_request_minimal.json");
    assert!(minimal.branch.is_empty() && minimal.env.is_empty() && !minimal.large);
}

#[test]
fn job() {
    let job: WorkerJob = sample("worker_job.json");
    assert!(job.ended && job.succeeded && job.artifacts_known);
    assert_eq!(job.artifacts[0].bytes, 5120);
    assert_eq!(job.profile, "go-large");
}

#[test]
fn list() {
    let list: ListWorkerJobsResponse = sample("list_worker_jobs_response.json");
    let states: Vec<_> = list.jobs.iter().map(|j| j.state.as_str()).collect();
    assert_eq!(states, ["done", "submit_failed", "submitting"]);
    assert!(list.jobs[1].ended && !list.jobs[1].succeeded);
    assert!(!list.jobs[2].ended);
}
