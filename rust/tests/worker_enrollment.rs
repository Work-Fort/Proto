//! The vectors of worker attempt enrollment and its lease check
//! (contract-tests/worker_enrollment.json), read as the types they name.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::{common::v1 as common, flow::v1 as flow, hive::v1 as hive, nexus::v1 as nexus};

/// Reads a body and checks that it is written back unchanged, so that a field
/// that is unknown here fails.
fn check<T: Serialize + DeserializeOwned>(body: &Value) {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    // Rust writes UTC timestamps as "+00:00", the vectors as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    assert_eq!(&serde_json::from_str::<Value>(&got).unwrap(), body);
}

macro_rules! check_as {
    ($name:expr, $body:expr, { $($pkg:ident: $($typ:ident),+;)+ }) => {
        match $name {
            $($(concat!("workfort.", stringify!($pkg), ".v1.", stringify!($typ)) => {
                check::<$pkg::$typ>($body)
            })+)+
            // Rust names it SignAgentEnrollmentCsr...
            "workfort.hive.v1.SignAgentEnrollmentCSRRequest" => {
                check::<hive::SignAgentEnrollmentCsrRequest>($body)
            }
            "workfort.hive.v1.SignAgentEnrollmentCSRResponse" => {
                check::<hive::SignAgentEnrollmentCsrResponse>($body)
            }
            other => panic!("{other} is missing in this test"),
        }
    };
}

#[test]
fn bodies() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/worker_enrollment.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut bodies = 0;
    for vector in doc["vectors"].as_array().unwrap() {
        for step in vector["steps"].as_array().unwrap() {
            let expect = &step["expect"];
            for (typ, body) in [
                (&step["request_type"], &step["request"]),
                (&expect["response_type"], &expect["response"]),
            ] {
                let Some(typ) = typ.as_str() else { continue };
                check_as!(typ, body, {
                    common: ProvisioningError;
                    flow: WorkerAttemptLease;
                    hive: BeginWorkerAttemptEnrollmentRequest, BeginWorkerAttemptEnrollmentResponse, GetWorkerAttemptEnrollmentRequest, GetWorkerAttemptEnrollmentResponse, RenewAgentCertificateRequest, RetireWorkerAttemptEnrollmentRequest, RetireWorkerAttemptEnrollmentResponse, SetWorkerPoolEligibilityRequest, WorkerPoolEligibility;
                    nexus: GetDriveCredentialStatusResponse, RetireDriveCredentialRequest, RetireDriveCredentialResponse;
                });
                bodies += 1;
            }
        }
    }
    assert!(bodies > 150, "only {bodies} bodies");
}

#[test]
fn a_missing_active_is_false() {
    let lease: flow::WorkerAttemptLease = from_wire_json(r#"{"attempt_id":"att-a"}"#).unwrap();
    assert_eq!((lease.active, lease.lease_generation), (false, 0));
}

#[test]
fn a_negative_generation_is_refused() {
    let body = r#"{"lease_generation":"-1"}"#;
    assert!(from_wire_json::<hive::BeginWorkerAttemptEnrollmentRequest>(body).is_err());
}
