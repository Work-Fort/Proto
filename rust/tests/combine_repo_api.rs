//! Bodies of Combine's repository, pull request, CI, forge, upstream and webhook
//! endpoints.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::combine::v1::{
    CleanUpWebBundlesResponse, CompareRefsResponse, DispatchCiWorkflowRequest,
    ForgeDesiredSettings, ForgeDiff, ImportRepoResponse, ListPullRequestsResponse,
    PatchUpstreamPullRequestRequest, RepoWebhook, SetForgeDesiredRequest,
    SubmitPullRequestReviewRequest, UpdateRepoUpstreamRequest, UpdateRepoWebhookRequest,
};

macro_rules! assert_round_trip {
    ($raw:expr, $ty:ty) => {{
        let raw: &str = $raw;
        let msg: $ty = from_wire_json(raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(numbers(got), numbers(serde_json::from_str(raw).unwrap()));
    }};
}

/// Open values hold every number as a double, so 1 comes back as 1.0.
fn numbers(v: Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => a.into_iter().map(numbers).collect(),
        Value::Object(o) => o.into_iter().map(|(k, v)| (k, numbers(v))).collect(),
        v => v,
    }
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/combine/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(&sample("import_repo_response"), ImportRepoResponse);
    assert_round_trip!(
        &sample("update_repo_upstream_request"),
        UpdateRepoUpstreamRequest
    );
    assert_round_trip!(
        &sample("patch_upstream_pull_request_request"),
        PatchUpstreamPullRequestRequest
    );
    assert_round_trip!(&sample("compare_refs_response"), CompareRefsResponse);
    assert_round_trip!(
        &sample("list_pull_requests_response"),
        ListPullRequestsResponse
    );
    assert_round_trip!(
        &sample("submit_pull_request_review_request"),
        SubmitPullRequestReviewRequest
    );
    assert_round_trip!(
        &sample("dispatch_ci_workflow_request"),
        DispatchCiWorkflowRequest
    );
    assert_round_trip!(&sample("set_forge_desired_request"), SetForgeDesiredRequest);
    assert_round_trip!(&sample("forge_diff"), ForgeDiff);
    assert_round_trip!(&sample("repo_webhook"), RepoWebhook);
    assert_round_trip!(
        &sample("clean_up_web_bundles_response"),
        CleanUpWebBundlesResponse
    );
}

#[test]
fn empty_values_that_mean_something_stay() {
    assert_round_trip!("{}", UpdateRepoWebhookRequest);
    assert_round_trip!(
        r#"{"url":"","events":[],"active":false}"#,
        UpdateRepoWebhookRequest
    );
    assert_round_trip!(r#"{"branch_rules":[]}"#, ForgeDesiredSettings);
    let unmanaged: ForgeDesiredSettings = from_wire_json(r#"{"branch_rules":null}"#).unwrap();
    assert!(unmanaged.branch_rules.is_none());
}

#[test]
fn reads_todays_number_ids() {
    let got: RepoWebhook = from_wire_json(r#"{"id":5,"url":"u"}"#).unwrap();
    assert_eq!(got.id, 5);
}
