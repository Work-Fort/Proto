//! Hive's tool accounts, grants and bindings: the JSON samples survive a round
//! trip.

use serde::de::DeserializeOwned;
use serde::Serialize;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::*;

fn sample<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(name: &str) -> T {
    let path = format!("{}/../samples/hive/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let msg: T = from_wire_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    // Compared as messages: Rust writes timestamps with +00:00 instead of Z.
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    msg
}

#[test]
fn samples_round_trip() {
    let request: ToolAccount = sample("create_tool_account_request.json");
    assert_eq!((request.id.as_str(), request.created_at), ("", None));

    let account: ToolAccount = sample("tool_account.json");
    assert!(account.created_at.is_some() && account.updated_at.is_some());
    let source = account.credential_source.clone().unwrap();
    assert_eq!(
        (source.kind.as_str(), source.r#ref.as_str()),
        ("file", "research-search")
    );

    let grant: ToolGrant = sample("tool_grant.json");
    assert_eq!(grant.tool_account_id, account.id);
    assert_eq!(grant.granted_by, "kaz");

    let list: ListToolBindingsResponse = sample("list_tool_bindings_response.json");
    assert_eq!(list.bindings.len(), 2);
    assert_eq!(list.bindings[1].tool_account_id, account.id);
    assert_eq!(list.bindings[1].credential_source, Some(source));

    let none: ListToolBindingsResponse = sample("list_tool_bindings_response_empty.json");
    assert!(none.bindings.is_empty());
}
