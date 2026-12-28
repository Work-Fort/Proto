//! The vectors of the isolated placement contract
//! (contract-tests/nexus_isolated_placement.json), read as the types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::*;

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/nexus_isolated_placement.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
    assert!(!list.is_empty());
    list
}

/// Reads a body as a strict reader. The generated types drop unknown fields and
/// enum names, so anything that isn't written back unchanged is refused. That is
/// enough for the vectors, which have no explicit default values.
fn read<T: Message + Default + Serialize + DeserializeOwned>(body: &Value) -> Result<T, String> {
    let msg: T = from_wire_json(&body.to_string()).map_err(|e| e.to_string())?;
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let got: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
    if &got == body {
        Ok(msg)
    } else {
        Err(format!("got {got}\nwant {body}"))
    }
}

/// Reads a vector as the type that it names.
fn read_vector(v: &Value) -> Result<(), String> {
    let body = &v["body"];
    let name = v["type"].as_str().unwrap();
    match name.strip_prefix("workfort.nexus.v1.").unwrap() {
        "IsolatedCapability" => read::<IsolatedCapability>(body).map(drop),
        "ListIsolatedCapabilitiesResponse" => {
            read::<ListIsolatedCapabilitiesResponse>(body).map(drop)
        }
        "AdmitIsolatedPlacementRequest" => read::<AdmitIsolatedPlacementRequest>(body).map(drop),
        "AdmitIsolatedPlacementResponse" => read::<AdmitIsolatedPlacementResponse>(body).map(drop),
        "ResolveOrFenceIsolatedAttemptRequest" => {
            read::<ResolveOrFenceIsolatedAttemptRequest>(body).map(drop)
        }
        "ResolveOrFenceIsolatedAttemptResponse" => {
            read::<ResolveOrFenceIsolatedAttemptResponse>(body).map(drop)
        }
        "CancelIsolatedPlacementRequest" => read::<CancelIsolatedPlacementRequest>(body).map(drop),
        "CancelIsolatedPlacementResponse" => {
            read::<CancelIsolatedPlacementResponse>(body).map(drop)
        }
        other => panic!("no type for {other}"),
    }
}

#[test]
fn messages_and_decisions() {
    for v in vectors("messages").iter().chain(&vectors("decisions")) {
        read_vector(v).unwrap_or_else(|e| panic!("{}: {e}", v["id"]));
    }
}

#[test]
fn unknown_fields_and_names_are_refused() {
    for v in vectors("refused") {
        assert!(read_vector(&v).is_err(), "{}", v["id"]);
    }
}

/// The generated types refuse an enum number that isn't defined.
#[test]
fn unknown_enum_numbers_are_refused() {
    for v in vectors("unknown_numbers") {
        assert!(read_vector(&v).is_err(), "{}", v["id"]);
    }
}

#[test]
fn capability_lists() {
    for v in vectors("capabilities") {
        read::<ListIsolatedCapabilitiesResponse>(&v["body"])
            .unwrap_or_else(|e| panic!("{}: {e}", v["id"]));
    }
}

/// What in raw_job doesn't match the binding.
fn admission_mismatch(body: &Value) -> Vec<&'static str> {
    let req: AdmitIsolatedPlacementRequest = read(body).unwrap();
    let binding = req.binding.unwrap();
    let job: SubmitJobRequest = read(&serde_json::from_slice(&req.raw_job).unwrap()).unwrap();
    let mut bad = Vec::new();
    if job.id.is_empty() || job.id != binding.member_job_id {
        bad.push("id");
    }
    if binding.job_digest != format!("sha256:{:x}", Sha256::digest(&req.raw_job)) {
        bad.push("digest");
    }
    if job.isolation.is_none() || job.isolation != binding.isolation {
        bad.push("isolation");
    }
    bad
}

#[test]
fn the_id_the_digest_and_the_isolation_are_those_of_raw_job() {
    let mut admissions = 0;
    for v in vectors("messages") {
        if v["type"] == "workfort.nexus.v1.AdmitIsolatedPlacementRequest" {
            admissions += 1;
            assert!(admission_mismatch(&v["body"]).is_empty(), "{}", v["id"]);
        }
    }
    assert!(admissions > 0);
    for v in vectors("invalid_admissions") {
        let bad = admission_mismatch(&v["body"]);
        assert!(!bad.is_empty(), "{}", v["id"]);
        assert_eq!(serde_json::json!(bad), v["mismatch"], "{}", v["id"]);
    }
}

#[test]
fn outcomes_other_attempts_and_failed_pre_execution() {
    let decisions = vectors("decisions");
    let resolve = |id: &str| -> ResolveOrFenceIsolatedAttemptResponse {
        read(&decisions.iter().find(|v| v["id"] == id).unwrap()["body"]).unwrap()
    };
    let fenced = resolve("resolve-fenced-prior-active");
    assert_eq!(
        fenced.outcome(),
        ResolveIsolatedOutcome::FencedNeverAdmitted
    );
    assert_eq!(fenced.other_attempts.len(), 1);
    assert_eq!(
        fenced.other_attempts[0].status(),
        IsolatedAttemptStatus::Admitted
    );
    assert_eq!(
        fenced.attempt.unwrap().status(),
        IsolatedAttemptStatus::FencedNeverAdmitted
    );
    let failed = |id: &str| resolve(id).attempt.unwrap().failed_pre_execution;
    assert!(failed("resolve-failed-pre-execution"));
    assert!(!failed("resolve-failed-mid-execution"));
}
