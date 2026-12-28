//! The vectors of Starport's API (contract-tests/starport_app.json), read as the
//! types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::starport::v1::*;

fn document() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/starport_app.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn vectors(kind: &str) -> Vec<Value> {
    let list = document()[kind].as_array().unwrap().to_vec();
    assert!(!list.is_empty());
    list
}

fn body(kind: &str, id: &str) -> Value {
    let v = vectors(kind).into_iter().find(|v| v["id"] == id).unwrap();
    v["body"].clone()
}

/// `pbjson-types` writes times with `+00:00` instead of `Z`.
fn normalize(v: &mut Value) {
    match v {
        Value::Object(o) => {
            for (key, value) in o {
                match value {
                    Value::String(s)
                        if key.ends_with("_at")
                            || ["keep_until", "not_before", "not_after"]
                                .contains(&key.as_str()) =>
                    {
                        *s = s.replace("+00:00", "Z")
                    }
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

fn check_type(name: &Value, body: &Value) {
    let name = name.as_str().unwrap();
    macro_rules! check_any {
        ($($t:ident),* $(,)?) => {
            match name.strip_prefix("workfort.starport.v1.").unwrap() {
                $(stringify!($t) => drop(check::<$t>(body)),)*
                other => panic!("no type for {other}"),
            }
        };
    }
    check_any!(
        Installation,
        InstallationStatus,
        ListDatabaseBackupsResponse,
        ListInstallationsResponse,
        ListOneShotJobRunsResponse,
        ListOperationsResponse,
        ListReleaseRevisionsResponse,
        OneShotJobRun,
        Operation,
        ReleaseRevision,
        CreateDatabaseBackupRequest,
        CreateInstallationRequest,
        RestoreDatabaseRequest,
        RollbackRequest,
        RolloutRequest,
        RotateDatabaseCredentialsRequest,
        RunOneShotJobRequest,
        StartInstallationRequest,
        StopInstallationRequest,
        UninstallInstallationRequest,
        SignUpstreamTlsEnrollmentCsrRequest,
        SignUpstreamTlsEnrollmentCsrResponse,
        RenewUpstreamTlsCertificateRequest,
        RenewUpstreamTlsCertificateResponse,
    );
}

#[test]
fn messages_and_requests() {
    for v in vectors("messages").iter().chain(&vectors("requests")) {
        check_type(&v["type"], &v["body"]);
    }
}

/// prost renames TLS and CSR to Tls and Csr.
#[test]
fn upstream_tls() {
    for v in vectors("upstream_tls") {
        let name = v["type"].as_str().unwrap();
        check_type(
            &name.replace("TLS", "Tls").replace("CSR", "Csr").into(),
            &v["body"],
        );
    }
}

/// Every refused value can be read: it is a rule that refuses it, not the parser.
#[test]
fn refusals_can_be_read() {
    let rollout = body("requests", "rollout");
    for v in vectors("refusals") {
        assert_eq!(v["base"], "rollout");
        let mut changed = rollout.clone();
        let (last, parents) = v["path"].as_array().unwrap().split_last().unwrap();
        let parent = parents.iter().fold(&mut changed, |node, key| match key {
            Value::String(s) => &mut node[s.as_str()],
            index => &mut node[index.as_u64().unwrap() as usize],
        });
        let object = parent.as_object_mut().unwrap();
        match v.get("value") {
            Some(value) => object.insert(last.as_str().unwrap().into(), value.clone()),
            None => object.remove(last.as_str().unwrap()),
        };
        assert_ne!(changed, rollout, "{}", v["id"]);
        check::<RolloutRequest>(&changed);
    }
}

#[test]
fn errors() {
    for v in vectors("errors") {
        let err: StarportError = check(&v["body"]);
        assert_ne!(err.code(), StarportErrorCode::Unspecified);
    }
}

#[test]
fn intents_bindings_and_migrations() {
    for v in vectors("ingress_readbacks") {
        check::<IngressIntent>(&v["intent"]);
        let binding: IngressBinding = check(&v["binding"]);
        let bound = binding.state() == IngressBindingState::Bound;
        assert_eq!(bound, v.get("error").is_none(), "{}", v["id"]);
        assert_eq!(bound, !binding.revision_id.is_empty(), "{}", v["id"]);
        if let Some(endpoint) = v.get("endpoint") {
            assert_eq!(
                endpoint["revision"],
                binding.pylon_endpoint_revision.to_string()
            );
            assert_ne!(
                binding.pylon_endpoint_revision,
                binding.pylon_route_revision
            );
        }
    }
    for v in vectors("ingress_switches") {
        let state = IngressBindingState::from_str_name(v["state"].as_str().unwrap()).unwrap();
        let bound = state == IngressBindingState::Bound;
        assert_eq!(bound, v.get("error").is_none(), "{}", v["id"]);
        // Never pointed back to the old revision through a route that doesn't fit.
        let calls = v["calls"].as_array().unwrap();
        let back = calls
            .iter()
            .any(|c| c.as_str().unwrap().contains(" to spr_2 "));
        assert!(bound || !back, "{}", v["id"]);
    }
    for v in vectors("migrations") {
        let rollout: MigrationBinding = check(&v["rollout"]);
        let known = v
            .get("recorded")
            .map(|r| check::<MigrationBinding>(&r["migration"]));
        let kind = OperationKind::from_str_name(v["kind"].as_str().unwrap()).unwrap();
        let runs = kind == OperationKind::Rollout
            && known.as_ref() != Some(&rollout)
            && v["approval"] == "approved";
        assert_eq!(v["action"] == "run", runs, "{}", v["id"]);
    }
}

#[test]
fn an_uninstall_keeps_the_database() {
    let running: Installation = check(&body("messages", "installation"));
    let gone: Installation = check(&body("messages", "installation-uninstalled"));
    assert!(gone.uninstall_requested && gone.uninstalled_at.is_some());
    assert_eq!(
        gone.lifecycle_state(),
        InstallationLifecycleState::Uninstalled
    );
    let (before, after) = (
        running.managed_database.unwrap(),
        gone.managed_database.unwrap(),
    );
    assert_eq!(after.database_id, before.database_id);
    assert_eq!(after.drive_ref, before.drive_ref);
    assert_eq!(after.state(), DatabaseState::Retained);
    assert_eq!(after.retention_policy(), DatabaseRetentionPolicy::Retain);
}

#[test]
fn exit_code_zero_is_not_unknown() {
    let done: OneShotJobRun = check(&body("messages", "job-run-migration"));
    assert_eq!(done.exit_code, Some(0));
    let unknown: OneShotJobRun = check(&body("messages", "job-run-unknown"));
    assert_eq!(unknown.exit_code, None);
    assert_eq!(unknown.state(), OneShotJobState::OutcomeUnknown);
}
