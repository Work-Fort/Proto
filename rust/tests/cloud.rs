//! Nexus cloud runtime bodies: pools, pool check, usage, remote status and
//! the cloud fields on job events.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::nexus::v1::*;

fn raw(name: &str) -> String {
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let msg: T = from_wire_json(&raw(name)).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    let want: serde_json::Value = serde_json::from_str(&raw(name)).unwrap();
    // Timestamps and whole doubles format differently in serde, so compare
    // the keys, as tests/web_bundle.rs does; the round trip above checks values.
    let got = to_wire_value(&msg).unwrap();
    let keys = |v: &serde_json::Value| -> Vec<String> {
        v.as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(keys(&got), keys(&want), "{name}");
    msg
}

#[test]
fn pools_and_checks() {
    let list: ListCloudPoolsResponse = sample("nexus/v1/list_cloud_pools_response.json");
    let pool = &list.pools[0];
    assert_eq!(pool.name, "burst");
    assert_eq!(pool.limits.as_ref().unwrap().memory_gib, 64);
    assert!(pool.account.is_empty() && pool.last_check.is_none());

    let detail: CloudPool = sample("nexus/v1/cloud_pool_detail.json");
    let check = detail.last_check.unwrap();
    assert!(!check.healthy);
    let check2: CloudPoolCheck = sample("nexus/v1/cloud_pool_check.json");
    assert_eq!(check, check2);
}

#[test]
fn usage_and_remote_status() {
    let usage: CloudUsageResponse = sample("nexus/v1/cloud_usage_response.json");
    assert_eq!(usage.rows[0].billed_seconds, 600);
    assert_eq!(usage.totals[0].tasks, 1);
    let row: CloudUsageRow = from_wire_json(r#"{"job_id":"job_1","billed_seconds":600}"#).unwrap();
    assert_eq!(row.billed_seconds, 600);

    let remote: JobRemoteStatus = sample("nexus/v1/job_remote_status.json");
    assert_eq!(remote.state, "running");
    assert_eq!(remote.queued_seconds, 42);
}

#[test]
fn job_event_cloud_fields() {
    let started: JobStarted = sample("nexus/v1/job_started_cloud.json");
    assert_eq!((started.runtime.as_str(), started.cloud_pool.as_str()), ("cloud:burst", "burst"));
    let finished: JobFinished = sample("nexus/v1/job_finished_cloud.json");
    assert_eq!(finished.cloud_pool, "burst");
    let local: JobFinished = from_wire_json(r#"{"job_id":"job_1"}"#).unwrap();
    let v = to_wire_value(&local).unwrap();
    assert!(v.get("runtime").is_none() && v.get("cloud_pool").is_none());
}
