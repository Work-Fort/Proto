//! The generic gate subject (workfort.flow.v1.ItemGate).

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::flow::v1::ItemGate;

/// Reads a sample and checks that it survives a round trip.
fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn subjects_of_two_kinds() {
    let web: ItemGate = sample("flow/v1/item_gate_web_bundle.json");
    let image: ItemGate = sample("flow/v1/item_gate_container_image.json");
    assert!(web.can_approve && web.can_reject);
    assert!(!image.can_approve && image.can_reject);
    let web = web.subject.unwrap();
    let image = image.subject.unwrap();
    assert_eq!(web.kind, "web-bundle-release");
    assert_eq!(image.kind, "container-image-deploy");
    for s in [&web, &image] {
        assert_eq!(s.digest.len(), 64);
        assert!(!s.details.is_empty());
    }
    let none: ItemGate = sample("flow/v1/item_gate_no_subject.json");
    assert!(!none.can_approve && !none.can_reject && none.subject.is_none());
}
