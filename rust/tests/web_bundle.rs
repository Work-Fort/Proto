//! Web bundle bodies and the bundle digest defined in web_bundle.proto.

use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::combine::v1::*;
use workfort_proto::workfort::flow::v1::WorkItemGate;
use workfort_proto::workfort::nexus::v1::{JobFinished, JobOutputSink};

const DIGEST: &str = "0b84c0e90dccc32642f2638cfa41ba5107ccf4ba9a813545dda6809ca6bf1ef7";

fn raw(name: &str) -> String {
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

/// Reads a sample and checks that it survives a round trip.
fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let msg: T = from_wire_json(&raw(name)).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    let want: serde_json::Value = serde_json::from_str(&raw(name)).unwrap();
    let got = to_wire_value(&msg).unwrap();
    let keys = |v: &serde_json::Value| -> Vec<String> {
        v.as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(keys(&got), keys(&want), "{name}");
    msg
}

/// The canonical form defined in web_bundle.proto.
fn canonical(manifest: &WebBundleManifest) -> String {
    let mut out = String::new();
    let mut field = |v: &str| out.push_str(&format!("{}:{v}\n", v.len()));
    let launch = manifest.launch.as_ref().unwrap();
    field("workfort.combine.v1.web-bundle");
    field(&launch.entry_point);
    field(&launch.title);
    field(&launch.cover);
    field(&launch.controls.len().to_string());
    for c in &launch.controls {
        field(&c.input);
        field(&c.action);
    }
    let mut files: Vec<_> = manifest.files.iter().collect();
    files.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    field(&files.len().to_string());
    for f in files {
        field(&f.path);
        field(&f.sha256);
        field(&f.size.to_string());
        field(&f.media_type);
    }
    out
}

#[test]
fn known_digest() {
    let begin: BeginWebBundleUploadRequest =
        sample("combine/v1/begin_web_bundle_upload_request.json");
    let owner = begin.owner.as_ref().unwrap();
    assert_eq!((owner.kind.as_str(), owner.id.as_str()), ("agent", "agt_moose"));
    let own: BeginWebBundleUploadRequest = from_wire_json("{}").unwrap();
    assert!(own.owner.is_none());

    let canonical = canonical(&begin.manifest.unwrap());
    assert_eq!(canonical, raw("combine/v1/web_bundle_canonical.txt"));
    let digest: String = Sha256::digest(canonical.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(digest, DIGEST);
}

#[test]
fn upload_and_builds() {
    let begin: BeginWebBundleUploadResponse =
        sample("combine/v1/begin_web_bundle_upload_response.json");
    assert_eq!(begin.missing_sha256.len(), 1);
    assert!(begin.receipt.is_none());
    let done: CompleteWebBundleUploadResponse =
        sample("combine/v1/complete_web_bundle_upload_response.json");
    let receipt = done.receipt.unwrap();
    assert_eq!(receipt.digest, DIGEST);

    // Identical content from two commits: one digest, two receipts.
    let list: ListWebBundleBuildsResponse =
        sample("combine/v1/list_web_bundle_builds_response.json");
    let other = list.builds[0].receipt.as_ref().unwrap();
    assert_eq!(list.builds[1].receipt.as_ref(), Some(&receipt));
    assert_eq!(other.digest, receipt.digest);
    assert_ne!(other.source_sha, receipt.source_sha);
    assert!(list.builds[0].live_channels.is_empty());
    assert_eq!(list.builds[1].live_channels, ["live", "preview"]);
}

#[test]
fn promotion() {
    let req: PromoteWebBundleRequest = sample("combine/v1/promote_web_bundle_request.json");
    assert_eq!(req.target.unwrap().expected_prior_revision, Some(0));
    let missing: WebBundleReleaseTarget = from_wire_json(r#"{"channel":"live"}"#).unwrap();
    assert_eq!(missing.expected_prior_revision, None);

    let resp: PromoteWebBundleResponse = sample("combine/v1/promote_web_bundle_response.json");
    let stale: WebBundleError = sample("combine/v1/web_bundle_error_stale_revision.json");
    assert_eq!(stale.code, "stale_revision");
    assert_eq!(stale.current_promotion, resp.promotion);

    let req: ListPromotedWebBundlesRequest =
        sample("combine/v1/list_promoted_web_bundles_request.json");
    assert_eq!(req.project_ids, ["prj_moose", "prj_demo"]);
    let list: ListPromotedWebBundlesResponse =
        sample("combine/v1/list_promoted_web_bundles_response.json");
    let entry = &list.bundles[0];
    assert_eq!(entry.launch.as_ref().unwrap().cover, "cover.webp");
    assert_eq!(entry.visibility, "signed_in");
    assert_eq!(entry.project_name, "Antler Dash");
    assert_eq!(entry.team_id, "team_moose");
    assert_eq!(entry.team_display_name, "Moose Studio");

    let all: ListPromotedWebBundlesRequest =
        sample("combine/v1/list_promoted_web_bundles_request_all_projects.json");
    assert!(all.all_projects && all.project_ids.is_empty());
    assert_eq!(all.team_ids, ["team_moose", "team_elk"]);
    let old: ListPromotedWebBundlesRequest = from_wire_json("{}").unwrap();
    assert!(!old.all_projects && old.team_ids.is_empty());
}

#[test]
fn visibility() {
    let get: GetWebBundleVisibilityRequest =
        sample("combine/v1/get_web_bundle_visibility_request.json");
    assert_eq!(get.channel, "live");
    let set: SetWebBundleVisibilityRequest =
        sample("combine/v1/set_web_bundle_visibility_request.json");
    assert_eq!(set.visibility, "signed_in");

    let got: GetWebBundleVisibilityResponse =
        sample("combine/v1/get_web_bundle_visibility_response.json");
    let after: SetWebBundleVisibilityResponse =
        sample("combine/v1/set_web_bundle_visibility_response.json");
    assert_eq!(got.visibility, after.visibility);
    let setting = got.visibility.unwrap();
    assert_eq!(setting.visibility, "signed_in");
    assert_eq!(setting.updated_by.unwrap().username, "kaz");
    assert!(setting.updated_at.is_some() && setting.can_change);

    let untouched: GetWebBundleVisibilityResponse =
        sample("combine/v1/get_web_bundle_visibility_response_default.json");
    let setting = untouched.visibility.unwrap();
    assert_eq!(setting.visibility, "team");
    assert!(setting.updated_by.is_none() && setting.updated_at.is_none() && !setting.can_change);
}

#[test]
fn channel_kind() {
    let resp: PromoteWebBundleResponse = sample("combine/v1/promote_web_bundle_response.json");
    assert_eq!(resp.promotion.unwrap().kind(), WebBundleChannelKind::Release);
    let setting: GetWebBundleVisibilityResponse =
        sample("combine/v1/get_web_bundle_visibility_response_default.json");
    assert_eq!(setting.visibility.unwrap().kind(), WebBundleChannelKind::Test);
    let change: SetWebBundleVisibilityRequest =
        sample("combine/v1/set_web_bundle_visibility_request_kind.json");
    assert_eq!(change.kind(), WebBundleChannelKind::Test);

    // Missing: unspecified, never release.
    let older: SetWebBundleVisibilityRequest =
        sample("combine/v1/set_web_bundle_visibility_request.json");
    assert_eq!(older.kind(), WebBundleChannelKind::Unspecified);
    let promotion: WebBundlePromotion = from_wire_json(r#"{"channel":"live"}"#).unwrap();
    assert_eq!(promotion.kind(), WebBundleChannelKind::Unspecified);

    let refused: WebBundleError = sample("combine/v1/web_bundle_error_test_channel.json");
    assert_eq!(refused.code, "test_channel");
}

#[test]
fn job_conflict_returns_the_receipt() {
    let error: WebBundleError = sample("combine/v1/web_bundle_error_job_conflict.json");
    assert_eq!(error.code, "job_conflict");
    assert_eq!(error.existing_receipt.unwrap().digest, DIGEST);
    let other: WebBundleError = from_wire_json(r#"{"code":"too_large"}"#).unwrap();
    assert!(other.existing_receipt.is_none());
}

#[test]
fn flow_gate_and_nexus_job() {
    let gate: WorkItemGate = sample("flow/v1/work_item_gate.json");
    assert!(gate.can_approve && gate.can_reject);
    assert_eq!(gate.release_target.unwrap().digest, DIGEST);
    let none: WorkItemGate = sample("flow/v1/work_item_gate_no_target.json");
    assert!(!none.can_approve && !none.can_reject && none.release_target.is_none());

    let job: JobFinished = sample("nexus/v1/job_finished_sink_receipt.json");
    let receipt = job.sink_receipt.unwrap();
    assert_eq!((receipt.r#type.as_str(), receipt.r#ref.as_str()), ("blob-store", "upl_1"));
    assert_eq!(receipt.digest, DIGEST);
    let plain: JobFinished = from_wire_json(r#"{"job_id":"job_1"}"#).unwrap();
    assert!(plain.sink_receipt.is_none());
    let sink: JobOutputSink = sample("nexus/v1/job_output_sink.json");
    assert_eq!(sink.r#type, "blob-store");
    assert_eq!(sink.target, "store_main/builds/app_1");
}
