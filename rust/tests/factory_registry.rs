//! The vectors of Factory's control API (contract-tests/factory_registry.json),
//! read as the types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::factory::v1::*;

fn vectors(kind: &str) -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/factory_registry.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let list = doc[kind].as_array().unwrap().clone();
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

fn check_type(v: &Value) {
    let body = &v["body"];
    let name = v["type"].as_str().unwrap();
    match name.strip_prefix("workfort.factory.v1.").unwrap() {
        "Namespace" => drop(check::<Namespace>(body)),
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

/// An unknown mode is an error or no mode, never a sweep or a dry run.
#[test]
fn unknown_gc_mode_is_no_mode() {
    if let Ok(req) = from_wire_json::<RunGcRequest>(r#"{"mode":"GC_MODE_FROM_THE_FUTURE"}"#) {
        assert_eq!(req.mode(), GcMode::Unspecified);
    }
}
