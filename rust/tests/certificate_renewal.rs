//! Entry digests and reading rules of certificate renewals (issuer). The other
//! vectors are read in project_provisioning.rs.

use serde_json::Value;
use sha2::{Digest, Sha256};
use workfort_proto::wire::from_wire_json;
use workfort_proto::workfort::issuer::v1::{
    CertificateRenewalEntry, CertificateRenewalOperation, CertificateRenewalState,
    CertificateRenewalStatus,
};

/// The canonical form that certificate_renewal.proto documents.
fn canonical(op: &CertificateRenewalOperation, e: &CertificateRenewalEntry) -> Vec<u8> {
    let operator = op.operator.clone().unwrap_or_default();
    let key = e.expected_key.clone().unwrap_or_default();
    let seconds = |t: &Option<pbjson_types::Timestamp>| t.as_ref().map_or(0, |t| t.seconds);
    let fields: [&[u8]; 15] = [
        b"workfort.issuer.certificate-renewal-entry.v1",
        op.operation_id.as_bytes(),
        op.issuer.as_bytes(),
        &op.generation.to_string().into_bytes(),
        operator.identity_issuer.as_bytes(),
        operator.subject.as_bytes(),
        &seconds(&op.issued_at).to_string().into_bytes(),
        &seconds(&op.expires_at).to_string().into_bytes(),
        e.entry_id.as_bytes(),
        e.profile.as_bytes(),
        key.key_id.as_bytes(),
        key.public_key_fingerprint.as_bytes(),
        &e.csr_der,
        &e.tbs_der,
        e.expected_prior_version.as_bytes(),
    ];
    let mut out = Vec::new();
    for f in fields {
        out.extend_from_slice(format!("{}:", f.len()).as_bytes());
        out.extend_from_slice(f);
        out.push(b'\n');
    }
    out
}

#[test]
fn entry_digests() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/certificate_renewals.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let examples = doc["entry_digests"].as_array().unwrap();
    assert!(examples.len() >= 3);
    for x in examples {
        let op: CertificateRenewalOperation = from_wire_json(&x["operation"].to_string()).unwrap();
        let entry = op.entries.iter().find(|e| x["entry_id"] == e.entry_id);
        let sum = Sha256::digest(canonical(&op, entry.unwrap()));
        let hex: String = sum.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(x["digest"], format!("v1:sha256:{hex}"), "{}", x["id"]);
        assert_eq!(x["digest"], entry.unwrap().entry_digest);
    }
}

/// A state from a newer issuer is unknown, never PENDING or COMPLETED.
#[test]
fn unknown_state() {
    let body = r#"{"state":"CERTIFICATE_RENEWAL_STATE_FROM_THE_FUTURE"}"#;
    if let Ok(status) = from_wire_json::<CertificateRenewalStatus>(body) {
        assert_eq!(status.state(), CertificateRenewalState::Unspecified);
    }
}
