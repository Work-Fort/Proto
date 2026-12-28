//! The vectors of VmHealthCheck.observe_only
//! (contract-tests/nexus_health_observe_only.json), read as the types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{CreateVmRequest, SetVmHealthCheckRequest, Vm};

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/nexus_health_observe_only.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
    assert!(!list.is_empty());
    list
}

/// Reads a body and checks what is written after a trip through the binary format.
fn check<T: Message + Default + Serialize + DeserializeOwned>(body: &Value, written: &Value) -> T {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let got: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
    assert_eq!(&got, written);
    copy
}

/// Returns observe_only and max_restarts of a request.
fn request(ty: &Value, body: &Value, written: &Value) -> (bool, i32) {
    match ty.as_str().unwrap() {
        "workfort.nexus.v1.CreateVmRequest" => {
            let check = check::<CreateVmRequest>(body, written)
                .health_check
                .unwrap();
            (check.observe_only, check.max_restarts)
        }
        "workfort.nexus.v1.SetVmHealthCheckRequest" => {
            let check = check::<SetVmHealthCheckRequest>(body, written);
            (check.observe_only, check.max_restarts)
        }
        other => panic!("unknown type {other}"),
    }
}

#[test]
fn requests() {
    for v in vectors("requests") {
        let (observe_only, max_restarts) = request(&v["type"], &v["body"], &v["body"]);
        assert_eq!(observe_only, v["observe_only"], "{}", v["id"]);
        let accepted = !observe_only || max_restarts == 0;
        assert_eq!(accepted, v["accepted"], "{}", v["id"]);
    }
}

#[test]
fn read_back() {
    for v in vectors("vms") {
        let vm: Vm = check(&v["body"], &v["body"]);
        let observe_only = vm.health_check.is_some_and(|c| c.observe_only);
        assert_eq!(observe_only, v["may_start"], "{}", v["id"]);
    }
}

#[test]
fn false_is_omitted() {
    for v in vectors("explicit_false") {
        let (observe_only, _) = request(&v["type"], &v["body"], &v["written"]);
        assert!(!observe_only, "{}", v["id"]);
    }
}
