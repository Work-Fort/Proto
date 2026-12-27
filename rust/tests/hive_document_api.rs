//! Bodies of Hive's document, memory, role and base prompt endpoints.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::{
    DocumentRecord, ListDocumentAttachmentsResponse, ListDocumentRevisionsResponse, MemoryCounts,
    SetMemoryMarksRequest, UpdateBasePromptRequest, UpdateRoleRequest, WriteDocumentRequest,
};

macro_rules! assert_round_trip {
    ($raw:expr, $ty:ty) => {{
        let raw: &str = $raw;
        let msg: $ty = from_wire_json(raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(got, serde_json::from_str::<Value>(raw).unwrap());
    }};
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/hive/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(&sample("document_record"), DocumentRecord);
    assert_round_trip!(&sample("write_document_request"), WriteDocumentRequest);
    assert_round_trip!(
        &sample("list_document_revisions_response"),
        ListDocumentRevisionsResponse
    );
    assert_round_trip!(
        &sample("list_document_attachments_response"),
        ListDocumentAttachmentsResponse
    );
    assert_round_trip!(&sample("memory_counts"), MemoryCounts);
    assert_round_trip!(&sample("set_memory_marks_request"), SetMemoryMarksRequest);
    assert_round_trip!(
        &sample("update_base_prompt_request"),
        UpdateBasePromptRequest
    );
}

#[test]
fn empty_values_that_mean_something_stay() {
    assert_round_trip!("{}", SetMemoryMarksRequest);
    assert_round_trip!(
        r#"{"given_by":"","promoted_from":[]}"#,
        SetMemoryMarksRequest
    );
    assert_round_trip!(r#"{"name":"dev","parent_id":""}"#, UpdateRoleRequest);
}

#[test]
fn reads_todays_pascal_case_keys() {
    let doc: DocumentRecord = from_wire_json(
        r#"{"ID":"doc_1","TeamID":"tm_1","PromotedFrom":[{"document_id":"doc_2"}]}"#,
    )
    .unwrap();
    let got: Value = serde_json::from_str(&to_wire_json(&doc).unwrap()).unwrap();
    assert_eq!(
        got,
        json!({"id": "doc_1", "team_id": "tm_1", "promoted_from": [{"document_id": "doc_2"}]})
    );
}
