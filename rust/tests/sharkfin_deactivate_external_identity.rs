//! The vectors of DeactivateExternalIdentityRequest
//! (contract-tests/sharkfin_deactivate_external_identity.json).

use prost::Message;
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::sharkfin::v1::DeactivateExternalIdentityRequest;

#[test]
fn issuer_and_subject_are_kept_exactly() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/sharkfin_deactivate_external_identity.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let requests = doc["requests"].as_array().unwrap();
    assert!(!requests.is_empty());
    for v in requests {
        let (id, body) = (&v["id"], &v["body"]);
        let msg: DeactivateExternalIdentityRequest = from_wire_json(&body.to_string()).unwrap();
        let binary = msg.encode_to_vec();
        let hex: String = binary.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(v["binary_hex"], hex, "{id}");

        let copy = DeactivateExternalIdentityRequest::decode(binary.as_slice()).unwrap();
        assert_eq!(body["issuer"], copy.issuer, "{id}");
        assert_eq!(body["subject"], copy.subject, "{id}");
        let written: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
        assert_eq!(&written, body, "{id}");
    }
}
