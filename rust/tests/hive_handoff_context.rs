//! The vectors of handoff notes (contract-tests/hive_handoff_context.json), read
//! as the types they name.

use std::collections::HashSet;

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::{AgentHandoff, ProvisioningResponse, PutHandoffRequest};

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/hive_handoff_context.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
    assert!(!list.is_empty());
    list
}

/// Reads a body and checks what is written after a trip through the binary format.
/// Rust writes UTC as "+00:00", which is the same time as "Z".
fn check<T: Message + Default + Serialize + DeserializeOwned>(body: &Value, written: &Value) -> T {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let json = to_wire_json(&copy).unwrap().replace("+00:00", "Z");
    let got: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(&got, written);
    copy
}

/// Reads a note and checks that nothing in it is a writer proof.
fn note(body: &Value) -> AgentHandoff {
    assert!(!body.to_string().contains("context_ref"));
    check(body, body)
}

#[test]
fn provisioning() {
    for v in vectors("provisioning") {
        let msg: ProvisioningResponse = check(&v["body"], &v["body"]);
        assert_eq!(msg.handoff_context_ref, v["context_ref"], "{}", v["id"]);
        let version = msg
            .handoff
            .map(|_| note(&v["body"]["handoff"]).note_version);
        assert_eq!(
            version.unwrap_or_default(),
            v["note_version"],
            "{}",
            v["id"]
        );
    }
}

#[test]
fn puts_and_notes() {
    for v in vectors("puts") {
        let msg: PutHandoffRequest = check(&v["body"], &v["body"]);
        assert_eq!(msg.context_ref, v["context_ref"], "{}", v["id"]);
    }
    for v in vectors("notes") {
        assert_eq!(
            note(&v["body"]).note_version,
            v["note_version"],
            "{}",
            v["id"]
        );
    }
}

#[test]
fn same_session_writes_have_their_own_versions() {
    for v in vectors("same_session") {
        let writes = v["writes"].as_array().unwrap();
        let (mut proofs, mut versions) = (HashSet::new(), HashSet::new());
        for w in writes {
            proofs.insert(check::<PutHandoffRequest>(&w["request"], &w["request"]).context_ref);
            versions.insert(note(&w["answer"]).note_version);
        }
        assert!(writes.len() > 1);
        assert_eq!(proofs.len(), 1);
        assert_eq!(versions.len(), writes.len());
        assert!(!versions.contains(""));
    }
}

#[test]
fn rewrites() {
    for v in vectors("rewrites") {
        let (body, written) = (&v["body"], &v["written"]);
        match v["type"].as_str().unwrap() {
            "workfort.hive.v1.PutHandoffRequest" => {
                check::<PutHandoffRequest>(body, written);
            }
            "workfort.hive.v1.AgentHandoff" => {
                check::<AgentHandoff>(body, written);
            }
            "workfort.hive.v1.ProvisioningResponse" => {
                check::<ProvisioningResponse>(body, written);
            }
            other => panic!("unknown type {other}"),
        }
    }
}

#[test]
fn rules() {
    for v in vectors("put_rules") {
        let (current, verified) = (v["proof"] == "current", v["stored"] == "verified");
        assert_eq!(v["replaces_verified"], current && verified, "{}", v["id"]);
        assert_eq!(v["verified_after"], current || verified, "{}", v["id"]);
    }
    for v in vectors("delete_rules") {
        let exact = format!("\"{}\"", v["stored"].as_str().unwrap());
        assert_eq!(v["deleted"], v["if_match"] == exact.as_str(), "{}", v["id"]);
    }
}
