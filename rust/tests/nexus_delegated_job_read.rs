//! The vectors of delegated job reads
//! (contract-tests/nexus_delegated_job_read.json).

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::common::v1::ActingPrincipalKind;
use workfort_proto::workfort::nexus::v1::{
    DelegatedJobArtifactLinkRequest, DelegatedJobArtifactLinkResponse, DelegatedJobLogRequest,
    DelegatedJobReadContext, DelegatedJobReadOperation, DelegatedJobReadRequest, Job,
    SubmitJobRequest,
};

fn vectors(kind: &str) -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/nexus_delegated_job_read.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    doc[kind].clone()
}

fn list(kind: &str) -> Vec<Value> {
    let list = vectors(kind).as_array().unwrap().clone();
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

/// The jobs that Nexus has in the vectors.
fn jobs() -> Vec<Job> {
    list("messages")
        .iter()
        .filter(|v| v["type"] == "workfort.nexus.v1.Job")
        .map(|v| check(&v["body"]))
        .collect()
}

/// Applies the checks of delegated_job_read.proto that need only the request and
/// the stored job, for a read for a work item. Returns what is refused first.
fn refused_context(
    context: Option<&DelegatedJobReadContext>,
    route: &str,
    path_id: &str,
) -> &'static str {
    let Some(c) = context else {
        return "context";
    };
    let operation = match route {
        "read" => DelegatedJobReadOperation::ReadJob,
        "log" => DelegatedJobReadOperation::ReadLog,
        "artifact" => DelegatedJobReadOperation::GetArtifactLink,
        _ => panic!("no route {route}"),
    };
    let agent = match ActingPrincipalKind::try_from(c.acting_kind) {
        Ok(ActingPrincipalKind::Human) => false,
        Ok(ActingPrincipalKind::Agent) => true,
        _ => return "acting_kind",
    };
    let agent_issuer = c.actor_issuer == "urn:workfort:hive:agents";
    if c.actor_issuer.is_empty() || c.actor_subject.is_empty() || agent != agent_issuer {
        return "actor";
    }
    if c.operation != operation as i32 {
        return "operation";
    }
    if c.job_id.is_empty() || c.job_id != path_id {
        return "job_id";
    }
    if c.work_item_id.is_empty() {
        return "work_item_id";
    }
    if c.instance_id.is_empty() {
        return "instance_id";
    }
    let job = jobs().into_iter().find(|j| j.id == path_id).unwrap();
    if c.hive_project_id.is_empty() || c.hive_project_id != job.hive_project_id {
        return "hive_project_id";
    }
    if c.attempt < 1 || c.attempt != job.attempt {
        return "attempt";
    }
    ""
}

#[test]
fn messages() {
    const PROJECT: &str = "prj_7d1e4c52-0b8f-4c57-9a34-2f6f1f0c9b11";
    for v in list("messages") {
        let project = match v["type"].as_str().unwrap() {
            "workfort.nexus.v1.SubmitJobRequest" => {
                check::<SubmitJobRequest>(&v["body"]).hive_project_id
            }
            "workfort.nexus.v1.Job" => check::<Job>(&v["body"]).hive_project_id,
            "workfort.nexus.v1.DelegatedJobReadContext" => {
                check::<DelegatedJobReadContext>(&v["body"]).hive_project_id
            }
            other => panic!("no type {other}"),
        };
        let want = match v["id"].as_str().unwrap() {
            "submit-without-project" | "job-legacy" => "",
            _ => PROJECT,
        };
        assert_eq!(project, want, "{}", v["id"]);
    }
}

#[test]
fn calls() {
    for v in list("calls") {
        let (route, path) = (v["route"].as_str().unwrap(), v["path_id"].as_str().unwrap());
        let body = &v["body"];
        let got = match v["type"].as_str().unwrap() {
            "workfort.nexus.v1.DelegatedJobReadRequest" => {
                // Rust refuses an undefined enum number while it decodes.
                let number = |f: &str| body["context"][f].is_number();
                if let Some(f) = ["acting_kind", "operation"].into_iter().find(|f| number(f)) {
                    let read = from_wire_json::<DelegatedJobReadRequest>(&body.to_string());
                    assert!(read.is_err(), "{}", v["id"]);
                    f
                } else {
                    let req: DelegatedJobReadRequest = check(body);
                    refused_context(req.context.as_ref(), route, path)
                }
            }
            "workfort.nexus.v1.DelegatedJobLogRequest" => {
                let req: DelegatedJobLogRequest = check(body);
                match refused_context(req.context.as_ref(), route, path) {
                    "" if req.step.is_empty() => "step",
                    "" if req.tail < 0 => "tail",
                    other => other,
                }
            }
            "workfort.nexus.v1.DelegatedJobArtifactLinkRequest" => {
                let req: DelegatedJobArtifactLinkRequest = check(body);
                match refused_context(req.context.as_ref(), route, path) {
                    "" if req.name.is_empty() => "name",
                    other => other,
                }
            }
            other => panic!("no type {other}"),
        };
        assert_eq!(v["refused"], got, "{}", v["id"]);
    }
}

/// In the binary format an undefined number is kept, and the checks refuse it.
#[test]
fn unknown_numbers_in_binary() {
    let context: DelegatedJobReadContext = check(&list("calls")[0]["body"]["context"]);
    assert_eq!(refused_context(Some(&context), "read", &context.job_id), "");
    let mut kind = context.clone();
    kind.acting_kind = 99;
    let mut operation = context;
    operation.operation = 99;
    for (sent, want) in [(kind, "acting_kind"), (operation, "operation")] {
        let read = DelegatedJobReadContext::decode(sent.encode_to_vec().as_slice()).unwrap();
        assert_eq!(refused_context(Some(&read), "read", &read.job_id), want);
    }
}

/// Rust refuses an enum name that isn't defined.
#[test]
fn unknown_names() {
    for v in list("unknown_names") {
        let read = from_wire_json::<DelegatedJobReadRequest>(&v["body"].to_string());
        assert!(read.is_err(), "{}", v["id"]);
    }
}

#[test]
fn links() {
    for v in list("links") {
        let link: DelegatedJobArtifactLinkResponse = check(&v["body"]);
        assert_eq!(v["bytes"], link.bytes.to_string(), "{}", v["id"]);
        let complete = !link.name.is_empty()
            && !link.sha256.is_empty()
            && !link.url.is_empty()
            && link.expires_at.is_some();
        assert_eq!(v["complete"], complete, "{}", v["id"]);
    }
    let numeric = vectors("numeric_bytes");
    let link: DelegatedJobArtifactLinkResponse =
        from_wire_json(&numeric["body"].to_string()).unwrap();
    let written: Value = serde_json::from_str(&to_wire_json(&link).unwrap()).unwrap();
    assert_eq!(written["bytes"], numeric["bytes"]);
}
