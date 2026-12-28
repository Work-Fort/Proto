//! The vectors of Combine's build receipts (contract-tests/build_receipts.json),
//! read as the types they name.

use std::collections::{HashMap, HashSet};

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::combine::v1::*;

fn document() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/build_receipts.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn list(v: &Value) -> &[Value] {
    let list = v.as_array().unwrap();
    assert!(!list.is_empty());
    list
}

/// `pbjson-types` writes times with `+00:00` instead of `Z`.
fn normalize(v: &mut Value) {
    match v {
        Value::Object(o) => {
            for (key, value) in o {
                match value {
                    Value::String(s) if key.ends_with("_at") => *s = s.replace("+00:00", "Z"),
                    _ => normalize(value),
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(normalize),
        _ => {}
    }
}

/// Reads a body and checks that it survives JSON and the binary format unchanged.
fn check<T: Message + Default + Serialize + DeserializeOwned>(body: &Value) -> T {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let mut got: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
    normalize(&mut got);
    assert_eq!(&got, body);
    msg
}

/// Checks a body and returns the receipts in it.
fn receipts(v: &Value) -> Vec<BuildReceipt> {
    let body = &v["body"];
    let name = v["type"].as_str().unwrap();
    match name.strip_prefix("workfort.combine.v1.").unwrap() {
        "BuildReceipt" => vec![check(body)],
        "ListBuildReceiptsResponse" => check::<ListBuildReceiptsResponse>(body).receipts,
        "VerifyBuildReceiptRequest" => {
            check::<VerifyBuildReceiptRequest>(body);
            Vec::new()
        }
        "BuildReceiptError" => {
            assert_ne!(
                check::<BuildReceiptError>(body).code(),
                BuildReceiptErrorCode::Unspecified
            );
            Vec::new()
        }
        other => panic!("no type for {other}"),
    }
}

#[test]
fn messages_and_requests() {
    let doc = document();
    for v in list(&doc["messages"]).iter().chain(list(&doc["requests"])) {
        receipts(v);
    }
}

#[test]
fn errors() {
    for v in list(&document()["errors"]) {
        let err: BuildReceiptError = check(&v["body"]);
        assert_ne!(err.code(), BuildReceiptErrorCode::Unspecified);
    }
}

/// Every receipt in an answer needs repo:read and the caller's own registry:read,
/// also in a replay. There is one receipt for each output, and it never changes.
#[test]
fn sequences() {
    for sequence in list(&document()["sequences"]) {
        let id = &sequence["id"];
        let mut seen: HashMap<_, BuildReceipt> = HashMap::new();
        for call in list(&sequence["calls"]) {
            let has = |key: &str, entry: String| {
                call[key]
                    .as_array()
                    .is_some_and(|a| a.contains(&Value::from(entry)))
            };
            let verifies = !call["request"].is_null();
            for r in receipts(call) {
                assert!(
                    has("combine_grants", format!("repo:read:{}", r.repo_id)),
                    "{id}"
                );
                assert!(
                    !verifies
                        || has(
                            "combine_grants",
                            format!("build_receipt:verify:{}", r.repo_id)
                        ),
                    "{id}"
                );
                // The other IDs are only unique within one Factory.
                let repository = format!("{}/{}", r.factory_id, r.image_repo_id);
                let namespace = format!("{}/{}", r.factory_id, r.namespace_id);
                let deleted = has("deleted_image_repositories", repository.clone());
                assert!(
                    has("factory_grants", format!("namespace:{namespace}"))
                        || !deleted
                            && has("factory_grants", format!("repository:{repository}")),
                    "{id}"
                );
                let output = (
                    r.repo_id.clone(),
                    r.build_job_id.clone(),
                    r.attempt,
                    r.output_key.clone(),
                );
                assert_eq!(seen.entry(output).or_insert_with(|| r.clone()), &r, "{id}");
            }
            if call["factory_grants"] == "unavailable" {
                assert_eq!(call["status"], 503, "{id}");
            }
        }
    }
}

/// A new receipt needs the Nexus of the dispatch record, which proves that it is
/// that one, and the job that was asked for. Another Nexus never counts.
#[test]
fn new_receipts_are_from_the_dispatched_nexus() {
    let doc = document();
    let world = &doc["world"];
    for sequence in list(&doc["sequences"]) {
        let id = &sequence["id"];
        let mut seen = HashSet::new();
        for call in list(&sequence["calls"]) {
            for r in receipts(call) {
                if !seen.insert(r.receipt_id.clone()) {
                    continue;
                }
                let record = list(&world["dispatches"])
                    .iter()
                    .find(|d| {
                        d["repo_id"] == r.repo_id
                            && d["build_job_id"] == r.build_job_id
                            && d["output_key"] == r.output_key
                    })
                    .unwrap();
                let configured = call
                    .get("nexus_authorities")
                    .unwrap_or(&world["nexus_authorities"]);
                let authority = record["nexus_authority"].as_str().unwrap();
                assert_eq!(configured[authority], authority, "{id}");
                let job = &world["jobs"][call["nexus_job"].as_str().unwrap()];
                assert_eq!(job["id"], r.build_job_id, "{id}");
            }
        }
    }
}

/// Hidden and missing can't be told apart.
#[test]
fn hidden_is_like_missing() {
    let doc = document();
    let last = |id: &Value| {
        let sequences = list(&doc["sequences"]);
        let found = sequences.iter().find(|s| &s["id"] == id).unwrap();
        let call = list(&found["calls"]).last().unwrap().clone();
        (
            call["status"].as_u64().unwrap(),
            call["type"].clone(),
            call["body"].clone(),
        )
    };
    for pair in list(&doc["same_answer"]) {
        assert_eq!(last(&pair[0]), last(&pair[1]), "{pair}");
        assert!(last(&pair[0]).0 >= 400, "{pair}");
    }
}
