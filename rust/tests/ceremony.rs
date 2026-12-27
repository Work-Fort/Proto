//! Hardware-key ceremonies (Flow) and their registered origins (Pylon).

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::{
    ActionSummary, CancelCeremonyRequest, CeremonyBinding, CeremonyError, CeremonyErrorCode,
    CeremonyHandoff, CeremonyRequest, CeremonyState, CeremonyStatusChanged, ClaimCeremonyRequest,
    CreateCeremonyRequest, ListCeremoniesResponse, RecordCeremonyReceiptRequest,
};
use workfort_proto::workfort::pylon::v1::{
    CeremonyOriginError, CreateCeremonyOriginRequest, CreateCeremonyOriginResponse,
    DeleteCeremonyOriginRequest, GetCeremonyOriginResponse, ListCeremonyOriginsResponse,
    ServiceList, UpdateCeremonyOriginRequest, UpdateCeremonyOriginResponse,
};

fn text(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let raw = text(&format!("samples/{name}"));
    let msg: T = from_wire_json(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let (got, want): (Value, Value) = (
        serde_json::from_str(&got).unwrap(),
        serde_json::from_str(&raw).unwrap(),
    );
    assert_eq!(got, want, "{name}");
    msg
}

/// The canonical form that ceremony.proto documents.
fn canonical(b: &CeremonyBinding) -> String {
    let revision = b.ceremony_registration_revision.to_string();
    let expires_at = b.expires_at.as_ref().map_or(0, |t| t.seconds).to_string();
    [
        "workfort.flow.ceremony-binding.v1",
        &b.fort_id,
        &b.request_id,
        &b.ceremony_origin_id,
        &revision,
        &b.delivery_service_id,
        &b.target_node_id,
        &b.recipient_id,
        &b.recipient_key_fingerprint,
        &b.action,
        &b.source_revision_digest,
        &b.operator_issuer,
        &b.operator_subject,
        &expires_at,
        &b.linked_work_item_id,
        &b.linked_gate_step_id,
        &b.linked_gate_revision,
    ]
    .iter()
    .map(|v| format!("{}:{v}\n", v.len()))
    .collect()
}

fn digest(b: &CeremonyBinding) -> String {
    let sum = Sha256::digest(canonical(b).as_bytes());
    let hex: String = sum.iter().map(|b| format!("{b:02x}")).collect();
    format!("v1:sha256:{hex}")
}

#[test]
fn subject_digests() {
    let doc: Value = serde_json::from_str(&text("contract-tests/ceremonies.json")).unwrap();
    let examples = doc["subject_digests"].as_array().unwrap();
    assert!(examples.len() >= 3);
    for e in examples {
        let binding: CeremonyBinding = from_wire_json(&e["binding"].to_string()).unwrap();
        assert_eq!(canonical(&binding), e["canonical"].as_str().unwrap());
        assert_eq!(digest(&binding), e["digest"].as_str().unwrap());
    }
}

#[test]
fn flow_samples() {
    let binding: CeremonyBinding = sample("flow/v1/ceremony_binding.json");
    assert_eq!(
        canonical(&binding),
        text("samples/flow/v1/ceremony_binding_canonical.txt")
    );
    let pending: CeremonyRequest = sample("flow/v1/ceremony_request_pending.json");
    assert_eq!(pending.subject_digest, digest(&binding));
    assert_eq!(pending.state(), CeremonyState::Pending);
    assert_eq!(pending.handoff.unwrap().transaction_id, binding.request_id);
    let ready: CeremonyRequest = sample("flow/v1/ceremony_request_ready.json");
    assert!(ready.handoff.is_none() && ready.claim.is_some());
    assert_eq!(
        ready.receipt.unwrap().installed_revision,
        binding.source_revision_digest
    );
    let failed: CeremonyRequest = sample("flow/v1/ceremony_request_failed.json");
    assert_eq!(failed.error_code(), CeremonyErrorCode::PrfUnsupported);
    assert!(failed.claim.is_none());
    let _: CeremonyHandoff = sample("flow/v1/ceremony_handoff.json");
    let _: CreateCeremonyRequest = sample("flow/v1/create_ceremony_request.json");
    let _: ListCeremoniesResponse = sample("flow/v1/list_ceremonies_response.json");
    let _: CancelCeremonyRequest = sample("flow/v1/cancel_ceremony_request.json");
    let _: ClaimCeremonyRequest = sample("flow/v1/claim_ceremony_request.json");
    let _: RecordCeremonyReceiptRequest = sample("flow/v1/record_ceremony_receipt_request.json");
    let refused: CeremonyError = sample("flow/v1/ceremony_error.json");
    assert_eq!(refused.code(), CeremonyErrorCode::ClaimConflict);
    let frame: CeremonyStatusChanged = sample("flow/v1/ceremony_status_changed.json");
    assert_eq!(frame.r#type, "ceremony_status");
}

#[test]
fn ceremony_count() {
    let one: ActionSummary = sample("flow/v1/action_summary_ceremonies.json");
    assert_eq!(one.ceremony_count, Some(1));
    let older: ActionSummary = sample("flow/v1/action_summary.json");
    assert_eq!(older.ceremony_count, None);
}

#[test]
fn pylon_samples() {
    let list: ServiceList = sample("pylon/v1/service_list_ceremony_origins.json");
    assert_eq!(list.ceremony_origins[0].revision, 7);
    let older: ServiceList = sample("pylon/v1/service_list_route.json");
    assert!(older.ceremony_origins.is_empty());
    let _: ListCeremonyOriginsResponse = sample("pylon/v1/list_ceremony_origins_response.json");
    let _: GetCeremonyOriginResponse = sample("pylon/v1/get_ceremony_origin_response.json");
    let _: CreateCeremonyOriginRequest = sample("pylon/v1/create_ceremony_origin_request.json");
    let _: CreateCeremonyOriginResponse = sample("pylon/v1/create_ceremony_origin_response.json");
    let _: UpdateCeremonyOriginRequest = sample("pylon/v1/update_ceremony_origin_request.json");
    let _: UpdateCeremonyOriginResponse = sample("pylon/v1/update_ceremony_origin_response.json");
    let _: DeleteCeremonyOriginRequest = sample("pylon/v1/delete_ceremony_origin_request.json");
    let _: CeremonyOriginError = sample("pylon/v1/ceremony_origin_error.json");
}
