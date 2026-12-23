//! Bodies services send today with other key styles decode in Rust too.

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::{allot, hive};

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
