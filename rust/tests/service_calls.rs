//! Bodies services send today with other key styles decode in Rust too.

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::{adjutant, allot, hive, nexus, sharkfin};

#[test]
fn reads_pascal_case_agent() {
    let agent: hive::v1::AgentRecord =
        from_wire_json(r#"{"ID":"agt_1","TeamID":"t1","NexusVMID":"vm-1"}"#).unwrap();
    assert_eq!(
        to_wire_value(&agent).unwrap(),
        serde_json::json!({"id": "agt_1", "team_id": "t1", "nexus_vm_id": "vm-1"})
    );
}

#[test]
fn reads_camel_case_pools() {
    let pools: allot::v1::ListPoolsResponse = from_wire_json(
        r#"{"at":1797809994014,"freshForSeconds":21600,"pools":[{"account":"a","headroom":0,"windows":[{"resetsAt":null}]}]}"#,
    )
    .unwrap();
    assert_eq!(pools.at, 1797809994014);
    assert_eq!(pools.pools[0].headroom, Some(0.0));
}

#[test]
fn select_writes_snake_case_avoid_cold_start() {
    let body = serde_json::json!({"avoid_cold_start": true});
    let request: allot::v1::SelectAccountRequest = from_wire_json(&body.to_string()).unwrap();
    assert_eq!(request.avoid_cold_start, Some(true));
    assert_eq!(to_wire_value(&request).unwrap(), body);
    // Without the wire helpers too: Allot's hub reads only this key.
    assert_eq!(serde_json::to_value(&request).unwrap(), body);
}

#[test]
fn drain_status_keeps_false_and_zero() {
    let body = serde_json::json!({
        "state": "running", "profile_revision": 0, "ready": false, "healthy": false,
        "background_task_count": 0
    });
    let status: adjutant::v1::DrainStatus = from_wire_json(&body.to_string()).unwrap();
    assert_eq!(to_wire_value(&status).unwrap(), body);
}

#[test]
fn round_trips_job_unions_and_explicit_defaults() {
    let spec = serde_json::json!({
        "owner": "flow", "server": "baseline", "gpu_clocks": {"level": "auto"},
        "tolerations": ["*", {"key": "a"}], "guards": {"min_mem_available_gib": 0.0},
        "notify": {"spans": false}, "gpu_settle_s": 0, "quiet": false
    });
    let request: nexus::v1::SubmitJobRequest = from_wire_json(&spec.to_string()).unwrap();
    assert_eq!(to_wire_value(&request).unwrap(), spec);

    let body = serde_json::json!({
        "id": "j1", "state": "done", "spec": spec,
        "spans": [{"step": "s", "name": "n", "data": ["a"]}]
    });
    let job: nexus::v1::Job = from_wire_json(&body.to_string()).unwrap();
    assert_eq!(to_wire_value(&job).unwrap(), body);
}

#[test]
fn reads_ingest_and_session() {
    let batch: allot::v1::IngestRequest = from_wire_json(
        r#"{"messages":[{"ts":1797809994014,"cw5m":1,"cw1h":2}],"readings":[{"percent":0,"resetsAt":1797998400000}]}"#,
    )
    .unwrap();
    assert_eq!((batch.messages[0].cw5m, batch.messages[0].cw1h), (1, 2));
    assert_eq!(batch.readings[0].percent, Some(0.0));
    assert_eq!(batch.readings[0].resets_at, 1797998400000);

    // Scope reads this one.
    let session: sharkfin::v1::GetSessionResponse = from_wire_json(
        r#"{"auth_method":"session","expires_at":"2026-12-24T10:00:00Z","identity":{"id":"u-1","groups":[]}}"#,
    )
    .unwrap();
    assert_eq!(session.expires_at, "2026-12-24T10:00:00Z");
    assert_eq!(session.identity.unwrap().id, "u-1");
}

#[test]
fn round_trips_remote_device_bodies() {
    let body = serde_json::json!({"devices": [
        {"id": "rdev_1", "busy": true, "lease": {
            "lease_id": "l1", "lent_by": "u-1",
            "last_stream_close": {
                "reason": "busy", "side": "client", "closed_at": "2026-12-24T04:30:00Z"
            }
        }},
        {"id": "rdev_2"}
    ]});
    let list: nexus::v1::RemoteDeviceList = from_wire_json(&body.to_string()).unwrap();
    assert_eq!(to_wire_value(&list).unwrap(), body);

    let body = serde_json::json!({"vm_id": "vm-1", "ttl_sec": 3600});
    let lease: nexus::v1::LeaseRemoteDeviceRequest = from_wire_json(&body.to_string()).unwrap();
    assert_eq!(to_wire_value(&lease).unwrap(), body);

    let body = serde_json::json!({"lease_id": "l1", "expires_at": "2026-12-25T04:00:00Z"});
    let extend: nexus::v1::ExtendRemoteDeviceLeaseRequest =
        from_wire_json(&body.to_string()).unwrap();
    assert_eq!(to_wire_value(&extend).unwrap(), body);
}

#[test]
fn round_trips_ingest_attribution_per_record() {
    let body = serde_json::json!({
        "messages": [
            {"id": "r1", "attribution": {"agent_id": "agt_1", "flow_worker_run_id": "run_1"}},
            {"id": "r2", "attribution": {"runtime": "adjutant-acp"}},
            {"id": "r3"}
        ],
        "limits": [{"code": "429", "attribution": {"turn_id": "turn_1"}}, {"code": "429"}]
    });
    let batch: allot::v1::IngestRequest = from_wire_json(&body.to_string()).unwrap();
    assert!(batch.messages[2].attribution.is_none());
    assert_eq!(to_wire_value(&batch).unwrap(), body);
}
