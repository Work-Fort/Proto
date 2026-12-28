//! The vectors of DirectoryTeamMember.role_ids
//! (contract-tests/hive_directory_role_ids.json).

use prost::Message;
use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::TeamDirectory;

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/hive_directory_role_ids.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
    assert!(!list.is_empty());
    list
}

/// Reads a body and checks what is written after a trip through the binary format.
fn check(body: &Value, written: &Value) -> TeamDirectory {
    let msg: TeamDirectory = from_wire_json(&body.to_string()).unwrap();
    let copy = TeamDirectory::decode(msg.encode_to_vec().as_slice()).unwrap();
    let got: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
    assert_eq!(&got, written);
    copy
}

#[test]
fn directories() {
    for v in vectors("directories") {
        let dir = check(&v["body"], &v["body"]);
        for member in dir.teams.iter().flat_map(|t| &t.members) {
            let want = &v["role_ids"][&member.principal];
            assert_eq!(&json!(member.role_ids), want, "{}", v["id"]);
        }
    }
}

#[test]
fn empty_is_omitted() {
    for v in vectors("explicit_empty") {
        let dir = check(&v["body"], &v["written"]);
        assert!(dir.teams[0].members[0].role_ids.is_empty(), "{}", v["id"]);
    }
}
