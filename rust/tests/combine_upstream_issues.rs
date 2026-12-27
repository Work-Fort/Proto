//! Bodies of Combine's upstream issue endpoints.

use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::combine::v1::{
    CloseUpstreamIssueRequest, CommentUpstreamIssueRequest, ListUpstreamIssuesResponse,
    ReopenUpstreamIssueRequest, UpstreamIssue, UpstreamIssueComment,
};

macro_rules! assert_round_trip {
    ($name:expr, $ty:ty) => {{
        let raw = sample($name);
        let msg: $ty = from_wire_json(&raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(got, serde_json::from_str::<Value>(&raw).unwrap());
    }};
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/combine/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!("list_upstream_issues_response", ListUpstreamIssuesResponse);
    assert_round_trip!("upstream_issue", UpstreamIssue);
    assert_round_trip!("upstream_issue_comment", UpstreamIssueComment);
    assert_round_trip!(
        "comment_upstream_issue_request",
        CommentUpstreamIssueRequest
    );
    assert_round_trip!("close_upstream_issue_request", CloseUpstreamIssueRequest);
    assert_round_trip!("reopen_upstream_issue_request", ReopenUpstreamIssueRequest);
}

#[test]
fn reads_issue_numbers_sent_as_json_numbers() {
    let got: UpstreamIssue = from_wire_json(r#"{"number":7,"state":"open"}"#).unwrap();
    assert_eq!(got.number, 7);
    assert!(got.closed_at.is_none());
}
