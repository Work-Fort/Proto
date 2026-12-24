//! Output of Adjutant's `websearch` command.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::adjutant::v1::{WebSearchProviders, WebSearchResponse};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn responses() {
    let found: WebSearchResponse = sample("adjutant/v1/web_search_response.json");
    assert_eq!(found.results.len(), 2);
    assert_eq!(found.results[1].title.as_deref(), Some(""));
    assert!(found.error.is_none());

    let empty: WebSearchResponse = sample("adjutant/v1/web_search_response_empty.json");
    assert!(empty.results.is_empty() && empty.error.is_none());

    let failed: WebSearchResponse = sample("adjutant/v1/web_search_response_error.json");
    assert_eq!(failed.query.as_deref(), Some(""));
    assert_eq!(failed.error.unwrap().code, "usage");
}

#[test]
fn providers() {
    let list: WebSearchProviders = sample("adjutant/v1/web_search_providers.json");
    assert_eq!(list.providers[0].default, Some(true));
    assert_eq!(list.providers[1].default, Some(false));
    assert_eq!(list.providers[1].ready, Some(false));
}
