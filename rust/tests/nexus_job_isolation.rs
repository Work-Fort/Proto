//! The vectors of the job isolation contract
//! (contract-tests/nexus_job_isolation.json), read as the types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{
    IsolationChannelMode, IsolationEvidence, IsolationProfile, Job, SubmitJobRequest,
};

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/nexus_job_isolation.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
    assert!(!list.is_empty());
    list
}

/// Reads a body and checks that it survives JSON and the binary format unchanged.
fn check<T: Message + Default + Serialize + DeserializeOwned>(body: &Value) -> T {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let got: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
    assert_eq!(&got, body);
    msg
}

#[test]
fn requests() {
    for v in vectors("requests") {
        let req: SubmitJobRequest = check(&v["body"]);
        assert_eq!(req.isolation.is_none(), v["id"] == "omitted", "{}", v["id"]);
    }
}

/// An unknown profile is an error or no profile, never a job without isolation.
#[test]
fn unknown_profile_is_not_dropped() {
    let body = r#"{"isolation":{"profile":"ISOLATION_PROFILE_FROM_THE_FUTURE"}}"#;
    if let Ok(req) = from_wire_json::<SubmitJobRequest>(body) {
        assert_eq!(
            req.isolation.unwrap().profile(),
            IsolationProfile::Unspecified
        );
    }
}

#[test]
fn jobs() {
    for v in vectors("jobs") {
        check::<Job>(&v["body"]);
    }
}

fn evidence(id: &str) -> IsolationEvidence {
    let vectors = vectors("jobs");
    let v = vectors.iter().find(|v| v["id"] == id).unwrap();
    check::<Job>(&v["body"]).isolation_evidence.remove(0)
}

#[test]
fn not_observed_is_not_empty() {
    let empty = evidence("offline-passed").guest_routes.unwrap();
    assert!(empty.values.is_empty());
    let missing = evidence("not-observed");
    assert_eq!(missing.guest_routes, None);
    assert_eq!(missing.kvm_vm_active, None);
    assert_eq!(missing.channel_mode(), IsolationChannelMode::Unspecified);
    assert_eq!(evidence("wrong-vmm").kvm_vm_active, Some(false));

    let routes = |body: &str| {
        from_wire_json::<IsolationEvidence>(body)
            .unwrap()
            .guest_routes
    };
    assert_eq!(routes(r#"{"guest_routes":{"values":[]}}"#), Some(empty));
    assert_eq!(routes(r#"{"guest_routes":null}"#), None);
}

fn is_image_digest(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// The digest that qualifies a step's output if nothing else says which sandbox
/// generation produced it.
fn qualified_image_digest<'a>(job: &'a Job, step: &str) -> Option<&'a str> {
    let mut current = job
        .isolation_evidence
        .iter()
        .filter(|e| e.job_id == job.id && e.attempt == job.attempt && e.step == step);
    match (current.next(), current.next()) {
        (Some(e), None) => {
            Some(e.resolved_image_digest.as_str()).filter(|digest| is_image_digest(digest))
        }
        _ => None,
    }
}

#[test]
fn image_digests() {
    for v in vectors("jobs") {
        let job: Job = check(&v["body"]);
        let want = v["qualified_image_digest"].as_str();
        assert_eq!(qualified_image_digest(&job, "s1"), want, "{}", v["id"]);
    }
    for v in vectors("image_digests") {
        let value = v["value"].as_str().unwrap();
        assert_eq!(Value::from(is_image_digest(value)), v["valid"], "{}", v["id"]);
    }
    // Unknown is written as no key, and read the same with or without one.
    for body in ["{}", r#"{"resolved_image_digest":""}"#] {
        let e: IsolationEvidence = from_wire_json(body).unwrap();
        assert_eq!(e.resolved_image_digest, "");
        assert!(!to_wire_json(&e).unwrap().contains("resolved_image_digest"));
    }
}
