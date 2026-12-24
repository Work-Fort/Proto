//! Files attached to a Flow work item (GET /v1/items/{id}/attachments).

use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::flow::v1::ListWorkItemAttachmentsResponse;

#[test]
fn signed_and_unsigned() {
    let path = format!(
        "{}/../samples/flow/v1/list_work_item_attachments_response.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(path).unwrap();
    let res: ListWorkItemAttachmentsResponse = from_wire_json(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&res).unwrap().replace("+00:00\"", "Z\"");
    let got: serde_json::Value = serde_json::from_str(&got).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(got, want);
    let (signed, bare) = (&res.attachments[0], &res.attachments[1]);
    assert_eq!(signed.size_bytes, 5_368_709_120);
    assert!(!signed.url.is_empty() && signed.url_expires_at.is_some());
    assert_eq!(bare.sharkfin_attachment_id, "att_sf");
    assert!(bare.url.is_empty() && bare.url_expires_at.is_none());
}
