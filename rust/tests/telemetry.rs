//! Usage telemetry, the ranges its producers answer with, and update notices.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::common::v1::{FlowActivityBucket, SmallCountBucket};
use workfort_proto::workfort::flow::v1::{GetFlowUsageActivityRequest, GetFlowUsageActivityResponse};
use workfort_proto::workfort::hive::v1::GetHiveUsageSnapshotResponse;
use workfort_proto::workfort::pylon::v1::*;
use workfort_proto::workfort::sharkfin::v1::{
    GetSharkfinUsageActivityRequest, GetSharkfinUsageActivityResponse,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let got: Value = serde_json::from_str(&got).unwrap();
    assert_eq!(got, serde_json::from_str::<Value>(&raw).unwrap(), "{name}");
    msg
}

#[test]
fn producers() {
    let hive: GetHiveUsageSnapshotResponse = sample("hive/v1/get_hive_usage_snapshot_response");
    assert_eq!(hive.configured_agents(), SmallCountBucket::SixToTwenty);
    let chat: GetSharkfinUsageActivityResponse =
        sample("sharkfin/v1/get_sharkfin_usage_activity_response");
    assert_eq!(chat.chat_people_sending(), SmallCountBucket::OneToFive);
    assert_eq!(chat.chat_agents_sending(), SmallCountBucket::Zero);
    let flow: GetFlowUsageActivityResponse = sample("flow/v1/get_flow_usage_activity_response");
    assert_eq!(flow.flow_items_worked_on(), FlowActivityBucket::TwentyOneToHundred);
    assert_eq!(flow.flow_step_changes(), FlowActivityBucket::OneHundredOnePlus);

    let a: GetSharkfinUsageActivityRequest = sample("sharkfin/v1/get_sharkfin_usage_activity_request");
    let b: GetFlowUsageActivityRequest = sample("flow/v1/get_flow_usage_activity_request");
    assert_eq!((a.window_start, a.window_end), (b.window_start, b.window_end));
}

#[test]
fn unavailable_is_not_zero() {
    let full: TelemetryReport = sample("pylon/v1/telemetry_report");
    assert_eq!(full.chat_agents_sending, Some(SmallCountBucket::Zero as i32));
    assert_eq!(
        full.connected_services,
        [CanonicalService::Flow as i32, CanonicalService::Hive as i32, CanonicalService::Sharkfin as i32]
    );
    let partial: TelemetryReport = sample("pylon/v1/telemetry_report_unavailable");
    assert_eq!(partial.bundle_version, None);
    assert_eq!(
        (partial.configured_agents, partial.chat_people_sending, partial.chat_agents_sending),
        (None, None, None)
    );
    assert_eq!(
        (partial.flow_items_created, partial.flow_items_worked_on, partial.flow_step_changes),
        (None, None, None)
    );
    let json = to_wire_json(&partial).unwrap();
    for word in ["ZERO", "UNSPECIFIED", "null"] {
        assert!(!json.contains(word), "{json}");
    }
}

#[test]
fn settings() {
    let off: GetTelemetrySettingsResponse = sample("pylon/v1/get_telemetry_settings_response_off");
    let off = off.settings.unwrap();
    assert!(!off.enabled && off.preview_is_example);
    assert_eq!((off.consented_at, off.last_sent_report), (None, None));
    assert_eq!(off.preview.unwrap().install_id, "");
    assert_eq!(off.destination_origin, "https://telemetry.example.com");
    assert!(!off.destination_revision.is_empty());

    let sent: GetTelemetrySettingsResponse = sample("pylon/v1/get_telemetry_settings_response_sent");
    let sent = sent.settings.unwrap();
    assert!(sent.enabled && !sent.preview_is_example);
    assert_eq!(sent.preview, Some(sample("pylon/v1/telemetry_report")));
    assert_eq!(sent.last_sent_report, Some(sample("pylon/v1/telemetry_report_unavailable")));

    let on: PatchTelemetrySettingsRequest = sample("pylon/v1/patch_telemetry_settings_request_on");
    assert_eq!((on.enabled, on.consent_version), (Some(true), Some(1)));
    assert_eq!(on.expected_destination_revision, Some(off.destination_revision));
    let stop: PatchTelemetrySettingsRequest = sample("pylon/v1/patch_telemetry_settings_request_off");
    assert_eq!((stop.enabled, stop.consent_version), (Some(false), None));
    assert_eq!(stop.expected_destination_revision, None);
    sample::<PatchTelemetrySettingsResponse>("pylon/v1/patch_telemetry_settings_response_on");
}

#[test]
fn update_notices() {
    let off: GetUpdateNoticesResponse = sample("pylon/v1/get_update_notices_response_off");
    let off = off.settings.unwrap();
    assert!(!off.update_notices_enabled && off.last_checked_at.is_none());
    assert_eq!(off.destination_origin, "https://releases.example.com:8443");
    assert!(!off.destination_revision.is_empty());
    let found: GetUpdateNoticesResponse = sample("pylon/v1/get_update_notices_response_advisory");
    let found = found.settings.unwrap();
    assert_eq!(found.latest_available_version.as_deref(), Some("v1.0.1"));
    assert!(found.security_advisory_url.unwrap().starts_with("https://"));
    let req: PatchUpdateNoticesRequest = sample("pylon/v1/patch_update_notices_request");
    assert_eq!(req.update_notices_enabled, Some(true));
    assert_eq!(req.expected_destination_revision, Some(off.destination_revision));
    let stop: PatchUpdateNoticesRequest = sample("pylon/v1/patch_update_notices_request_off");
    assert_eq!((stop.update_notices_enabled, stop.expected_destination_revision), (Some(false), None));
    sample::<PatchUpdateNoticesResponse>("pylon/v1/patch_update_notices_response");
}

/// The vectors of contract-tests/telemetry_consent.json.
#[test]
fn consent() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../contract-tests/telemetry_consent.json");
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut zero_while_off = false;
    for v in doc["requests"].as_array().unwrap() {
        let stored: TelemetrySettings = from_wire_json(&v["before"].to_string()).unwrap();
        let req: PatchTelemetrySettingsRequest = from_wire_json(&v["body"].to_string()).unwrap();
        // Version 0 is written, so it can't pass for a missing one.
        let back: Value = serde_json::from_str(&to_wire_json(&req).unwrap()).unwrap();
        assert_eq!(back, v["body"], "{}", v["id"]);
        let refused = v["outcome"] == "refused";
        if refused || v["outcome"] == "conflict" {
            assert_eq!(v["consent_version"], stored.consent_version, "{}", v["id"]);
        }
        if req.enabled == Some(true) && req.consent_version.unwrap_or(0) == 0 {
            assert!(refused, "{}", v["id"]);
            zero_while_off |= !stored.enabled && req.consent_version == Some(0);
        }
        check_revision(v, req.enabled, &req.expected_destination_revision, &stored.destination_revision);
    }
    assert!(zero_while_off);
}

/// Turning on needs the current revision; anything else must not carry one.
fn check_revision(v: &Value, enabled: Option<bool>, expected: &Option<String>, current: &str) {
    let (id, outcome) = (&v["id"], &v["outcome"]);
    match (enabled, expected.as_deref()) {
        (Some(true), None | Some("")) => assert_eq!(outcome, "refused", "{id}"),
        (Some(true), Some(revision)) if revision != current => {
            assert!(outcome == "conflict" || outcome == "refused", "{id}")
        }
        (Some(true), Some(_)) => assert_ne!(outcome, "conflict", "{id}"),
        (_, Some(_)) => assert_eq!(outcome, "refused", "{id}"),
        (_, None) => assert_ne!(outcome, "conflict", "{id}"),
    }
}

/// The vectors of contract-tests/update_notices_destination.json.
#[test]
fn update_notices_destination() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../contract-tests/update_notices_destination.json");
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let requests = doc["requests"].as_array().unwrap();
    for v in requests {
        let stored: UpdateNoticeSettings = from_wire_json(&v["before"].to_string()).unwrap();
        let req: PatchUpdateNoticesRequest = from_wire_json(&v["body"].to_string()).unwrap();
        // An empty revision is written, so it can't pass for a missing one.
        let back: Value = serde_json::from_str(&to_wire_json(&req).unwrap()).unwrap();
        assert_eq!(back, v["body"], "{}", v["id"]);
        if v["outcome"] == "refused" || v["outcome"] == "conflict" {
            assert_eq!(v["enabled"], stored.update_notices_enabled, "{}", v["id"]);
        }
        check_revision(v, req.update_notices_enabled, &req.expected_destination_revision, &stored.destination_revision);
    }
    assert!(requests.iter().any(|v| v["outcome"] == "conflict"));
}

/// The settings show where reports go; the report itself never does.
#[test]
fn report_has_no_destination() {
    let sent: GetTelemetrySettingsResponse = sample("pylon/v1/get_telemetry_settings_response_sent");
    let sent = sent.settings.unwrap();
    for report in [sent.preview.unwrap(), sent.last_sent_report.unwrap()] {
        let json = to_wire_json(&report).unwrap();
        assert!(!json.contains("destination") && !json.contains(&sent.destination_origin), "{json}");
    }
}
