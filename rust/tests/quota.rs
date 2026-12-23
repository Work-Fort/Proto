//! Allot's quota pools: the JSON sample survives a round trip.

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::allot::v1::ListPoolsResponse;

#[test]
fn sample_round_trips() {
    let raw = include_str!("../../samples/allot/v1/list_pools_response_estimated.json");
    let msg: ListPoolsResponse = from_wire_json(raw).unwrap();
    assert!(!msg.pools[0].windows[0].estimated);
    let capped = &msg.pools[1].windows[0];
    assert!(capped.estimated);
    assert_eq!(capped.remaining, Some(75.5));
    assert_eq!(capped.tokens, Some(245000));

    let want: serde_json::Value = serde_json::from_str(raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want);
}
