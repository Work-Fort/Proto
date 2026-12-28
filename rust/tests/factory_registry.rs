//! The vectors of Factory's control API (contract-tests/factory_registry.json),
//! read as the types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::factory::v1::*;

fn document() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/factory_registry.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn vectors(kind: &str) -> Vec<Value> {
    let list = list(&document()[kind]).to_vec();
    assert!(!list.is_empty());
    list
}

fn list(v: &Value) -> &[Value] {
    v.as_array().unwrap()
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

fn check_type(v: &Value) {
    let body = &v["body"];
    let name = v["type"].as_str().unwrap();
    match name.strip_prefix("workfort.factory.v1.").unwrap() {
        "Namespace" => drop(check::<Namespace>(body)),
        "ListNamespacesResponse" => drop(check::<ListNamespacesResponse>(body)),
        "ListImageRepositoriesResponse" => drop(check::<ListImageRepositoriesResponse>(body)),
        "FactoryError" => drop(check::<FactoryError>(body)),
        "ImageRepository" => drop(check::<ImageRepository>(body)),
        "ImageManifest" => drop(check::<ImageManifest>(body)),
        "ListImagesResponse" => drop(check::<ListImagesResponse>(body)),
        "ImagePin" => drop(check::<ImagePin>(body)),
        "ListPinsResponse" => drop(check::<ListPinsResponse>(body)),
        "DeletePinResponse" => drop(check::<DeletePinResponse>(body)),
        "TagPolicy" => drop(check::<TagPolicy>(body)),
        "RunGCResponse" => drop(check::<RunGcResponse>(body)),
        "CreateNamespaceRequest" => drop(check::<CreateNamespaceRequest>(body)),
        "CreateImageRepositoryRequest" => drop(check::<CreateImageRepositoryRequest>(body)),
        "CreatePinRequest" => drop(check::<CreatePinRequest>(body)),
        "UpdatePinRequest" => drop(check::<UpdatePinRequest>(body)),
        "DeletePinRequest" => drop(check::<DeletePinRequest>(body)),
        "UpdateTagPolicyRequest" => drop(check::<UpdateTagPolicyRequest>(body)),
        "RunGCRequest" => drop(check::<RunGcRequest>(body)),
        other => panic!("no type for {other}"),
    }
}

#[test]
fn messages_and_requests() {
    for v in vectors("messages").iter().chain(&vectors("requests")) {
        check_type(v);
    }
}

#[test]
fn errors() {
    for v in vectors("errors") {
        let err: FactoryError = check(&v["body"]);
        assert_ne!(err.code(), FactoryErrorCode::Unspecified);
    }
}

#[test]
fn missing_project_is_not_empty() {
    let find = |kind: &str, id: &str| {
        let v = vectors(kind).into_iter().find(|v| v["id"] == id).unwrap();
        v["body"].clone()
    };
    let shared: Namespace = check(&find("messages", "namespace-explicit-grants"));
    assert_eq!(shared.project_id, None);
    let empty: CreateNamespaceRequest = check(&find("requests", "namespace-empty-project"));
    assert_eq!(empty.project_id.as_deref(), Some(""));
}

/// Every entry of a list is one the caller may see with the grants of that call,
/// and a namespace without a grant of its own has only what is needed to navigate.
#[test]
fn discovery_shows_only_what_is_granted() {
    let discovery = &document()["discovery"];
    let repositories = list(&discovery["repositories"]);
    for sequence in list(&discovery["sequences"]) {
        for call in list(&sequence["calls"]) {
            check_type(call);
            let granted = |kind: &str, id: &Value| {
                let grant = Value::from(format!("{kind}:{}", id.as_str().unwrap()));
                list(&call["grants"]).contains(&grant)
            };
            let readable = |repo: &Value| {
                granted("namespace", &repo["namespace_id"])
                    || granted("repository", &repo["image_repo_id"])
            };
            let body = &call["body"];
            let empty = Vec::new();
            for repo in body["repositories"].as_array().unwrap_or(&empty) {
                assert!(readable(repo), "{}: {repo}", sequence["id"]);
            }
            for entry in body["namespaces"].as_array().unwrap_or(&empty) {
                let ns: Namespace = check(entry);
                if !granted("namespace", &entry["namespace_id"]) {
                    assert_eq!((ns.project_id, ns.created_at), (None, None));
                    assert!(repositories
                        .iter()
                        .any(|r| r["namespace_id"] == entry["namespace_id"] && readable(r)));
                }
            }
        }
    }
}

/// Hidden and missing resources can't be told apart.
#[test]
fn inaccessible_is_like_missing() {
    let doc = document();
    let calls = |id: &str| {
        let sequences = list(&doc["discovery"]["sequences"]);
        let found = sequences.iter().find(|s| s["id"] == id).unwrap();
        found["calls"].clone()
    };
    for (hidden, missing) in [
        (
            "repositories-inaccessible",
            "repositories-missing-namespace",
        ),
        ("repository-inaccessible", "repository-missing"),
    ] {
        assert_eq!(calls(hidden), calls(missing));
        assert_eq!(calls(hidden)[0]["status"], 404);
    }
}

/// During garbage collection a change is refused, or succeeds only if everything
/// it needs outlives the sweep.
#[test]
fn gc_barrier() {
    for change in list(&document()["gc_barrier"]["changes"]) {
        let kept = list(&change["kept"]);
        let complete = list(&change["needs"]).iter().all(|n| kept.contains(n));
        let mut outcomes = list(&change["outcomes"]);
        if change["arrives"] != "before_mark" {
            let refused = &outcomes[0];
            if change["route"].as_str().unwrap().contains(" /api/v1/") {
                let code = refused["error"]
                    .as_str()
                    .and_then(FactoryErrorCode::from_str_name);
                assert_eq!(code, Some(FactoryErrorCode::GcInProgress));
                assert_eq!(refused["status"], 409);
            } else {
                assert_eq!(refused["status"], 503);
            }
            outcomes = &outcomes[1..];
        }
        assert_eq!(outcomes.len(), 1, "{}", change["id"]);
        let success = outcomes[0]["status"] == 200 || outcomes[0]["status"] == 201;
        assert_eq!(success, complete, "{}", change["id"]);
    }
}

/// An unknown mode is an error or no mode, never a sweep or a dry run.
#[test]
fn unknown_gc_mode_is_no_mode() {
    if let Ok(req) = from_wire_json::<RunGcRequest>(r#"{"mode":"GC_MODE_FROM_THE_FUTURE"}"#) {
        assert_eq!(req.mode(), GcMode::Unspecified);
    }
}
