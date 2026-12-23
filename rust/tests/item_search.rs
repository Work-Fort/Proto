//! Work item search (GET /v1/items): by gate subject, and tags on rows.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::flow::v1::{
    SearchWorkItemsRequest, SearchWorkItemsResponse, WorkItemRef,
};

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
    // Rust writes timestamps with +00:00 instead of Z (see wire.rs).
    let want: serde_json::Value = serde_json::from_str(&raw.replace("Z\"", "+00:00\"")).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn query_by_subject() {
    let req: SearchWorkItemsRequest = sample("flow/v1/search_work_items_request_subject.json");
    assert!(req.needs_my_action);
    assert_eq!(req.subject_kind, "container-image-deploy");
    assert_eq!(
        req.subject_action,
        [
            "destination:cluster-a",
            "image:ghcr.io/work-fort/sample:v1.2.3"
        ]
    );
    assert_eq!(req.include, ["subject"]);
}

#[test]
fn row_with_subject() {
    let res: SearchWorkItemsResponse = sample("flow/v1/search_work_items_response_subject.json");
    assert_eq!(res.total, Some(1));
    let subject = res.items[0].subject.as_ref().unwrap();
    assert_eq!(subject.kind, "container-image-deploy");
    assert_eq!(subject.digest.len(), 64);
}

#[test]
fn rows_with_and_without_tags() {
    let res: SearchWorkItemsResponse = sample("flow/v1/search_work_items_response_tags.json");
    assert_eq!(res.items[0].tags, ["docs", "ga", "web-ui"]);
    assert!(res.items[1].tags.is_empty());
}

#[test]
fn ref_with_and_without_tags() {
    let raw = r#"{"id":"wi_1","tags":["docs","ga"]}"#;
    let tagged: WorkItemRef = from_wire_json(raw).unwrap();
    assert_eq!(tagged.tags, ["docs", "ga"]);
    assert_eq!(to_wire_json(&tagged).unwrap(), raw);
    let bare: WorkItemRef = from_wire_json(r#"{"id":"wi_1","tags":[]}"#).unwrap();
    assert_eq!(to_wire_json(&bare).unwrap(), r#"{"id":"wi_1"}"#);
}
