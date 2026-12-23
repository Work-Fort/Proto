//! Hive's profile candidates: the JSON sample survives a round trip.

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::hive::v1::ResolveCandidatesResponse;

#[test]
fn sample_round_trips() {
    let raw = include_str!("../../samples/hive/v1/resolve_candidates_response.json");
    let msg: ResolveCandidatesResponse = from_wire_json(raw).unwrap();
    assert_eq!(msg.candidates.len(), 2);
    assert_eq!(msg.candidates[0].credential_share, "team-main-auth");
    assert_eq!(msg.candidates[1].credential_source, "secret");
    assert_eq!(msg.candidates[1].credential_share, "");

    let want: serde_json::Value = serde_json::from_str(raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want);
}
