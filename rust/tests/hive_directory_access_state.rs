//! The vectors of agent access (contract-tests/hive_directory_access_state.json).

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::{
    AgentAccessState, AgentRecord, PrincipalDirectory, SetAgentAccessRequest,
    SetAgentAccessResponse,
};

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/hive_directory_access_state.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
    assert!(!list.is_empty());
    list
}

/// Reads a body that must not change on the wire, also after a binary trip. Rust
/// writes UTC as "+00:00", which is the same time as "Z".
fn check<T: Message + Default + Serialize + DeserializeOwned>(body: &Value) -> T {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let json = to_wire_json(&copy).unwrap().replace("+00:00", "Z");
    let got: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(&got, body);
    copy
}

fn state(directory: &PrincipalDirectory, principal: &str) -> AgentAccessState {
    directory
        .principals
        .iter()
        .find(|p| p.principal == principal)
        .map_or(AgentAccessState::Unspecified, |p| p.agent_access_state())
}

/// The access check of an agent as agent_api.proto documents it.
fn allowed(directory: &PrincipalDirectory, principal: &str) -> bool {
    directory.principals.iter().any(|p| {
        p.kind == "agent"
            && p.principal == principal
            && p.agent_access_state() == AgentAccessState::Active
    })
}

/// The check Hive must make on a request.
fn valid_write(state: AgentAccessState) -> bool {
    matches!(state, AgentAccessState::Active | AgentAccessState::Disabled)
}

#[test]
fn directories() {
    for v in vectors("directories") {
        let directory: PrincipalDirectory = check(&v["body"]);
        let states = v["states"].as_object().unwrap();
        let pass = v["allowed"].as_array().unwrap();
        for (principal, want) in states {
            let id = &v["id"];
            assert_eq!(want, state(&directory, principal).as_str_name(), "{id}");
            let expected = pass.iter().any(|p| p == principal.as_str());
            assert_eq!(allowed(&directory, principal), expected, "{id}");
        }
        for p in &directory.principals {
            assert!(states.contains_key(&p.principal), "{}", v["id"]);
        }
    }
}

/// Rust refuses a body with an unknown state in ProtoJSON. In the binary format
/// the number is kept and reads as unspecified.
#[test]
fn unknown_states_are_not_active() {
    for v in vectors("unknown_directories") {
        let read = from_wire_json::<PrincipalDirectory>(&v["body"].to_string());
        assert!(read.is_err(), "{}", v["id"]);
    }
    let mut directory: PrincipalDirectory = check(&vectors("directories")[0]["body"]);
    let principal = directory.principals[0].principal.clone();
    assert!(allowed(&directory, &principal));
    directory.principals[0].agent_access_state = 99;
    let copy = PrincipalDirectory::decode(directory.encode_to_vec().as_slice()).unwrap();
    assert!(!allowed(&copy, &principal));
}

#[test]
fn records() {
    for v in vectors("records") {
        let record: AgentRecord = check(&v["body"]);
        let got = record.access_state().as_str_name();
        assert_eq!(v["access_state"], got, "{}", v["id"]);
    }
}

#[test]
fn requests() {
    for v in vectors("requests") {
        let read = from_wire_json::<SetAgentAccessRequest>(&v["body"].to_string());
        let valid = read.is_ok_and(|r| valid_write(r.access_state()));
        assert_eq!(v["valid"], valid, "{}", v["id"]);
        if valid {
            let request: SetAgentAccessRequest = check(&v["body"]);
            let got = request.access_state().as_str_name();
            assert_eq!(v["access_state"], got, "{}", v["id"]);
        }
    }
}

#[test]
fn transitions() {
    for v in vectors("transitions") {
        let id = &v["id"];
        let before: PrincipalDirectory = check(&v["before"]);
        let after: PrincipalDirectory = check(&v["after"]);
        let record_before: AgentRecord = check(&v["record_before"]);
        let record_after: AgentRecord = check(&v["record_after"]);
        let request: SetAgentAccessRequest = check(&v["request"]);
        let response: SetAgentAccessResponse = check(&v["response"]);

        let (agent, wanted) = (response.agent_id.as_str(), request.access_state());
        assert!(valid_write(wanted), "{id}");
        assert_eq!(response.access_state(), wanted, "{id}");
        assert_eq!(response.reason, request.reason, "{id}");
        assert!(!response.changed_by.is_empty(), "{id}");
        assert!(response.changed_at.is_some(), "{id}");

        assert_ne!(before.etag, after.etag, "{id}");
        assert_eq!(state(&before, agent), record_before.access_state(), "{id}");
        assert_ne!(record_before.access_state(), wanted, "{id}");
        assert_eq!(state(&after, agent), wanted, "{id}");
        assert_eq!(record_after.access_state(), wanted, "{id}");
        assert_eq!(record_before.switch, record_after.switch, "{id}");
    }
}
