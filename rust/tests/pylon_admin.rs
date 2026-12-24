//! Bodies of Pylon's admin API, its health and the fort theme.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::common::v1::ThemePayload;
use workfort_proto::workfort::pylon::v1::*;

fn round_trip<T: Serialize + DeserializeOwned>(name: &str) {
    let path = format!("{}/../samples/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let got: serde_json::Value = serde_json::from_str(&got).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(got, want, "{name}");
}

#[test]
fn samples_round_trip() {
    round_trip::<ServiceSpec>("pylon/v1/service_spec");
    round_trip::<ServiceSpec>("pylon/v1/service_spec_minimal");
    round_trip::<ServiceRecord>("pylon/v1/service_record");
    round_trip::<ListServiceRecordsResponse>("pylon/v1/list_service_records_response");
    round_trip::<ProbeServiceRequest>("pylon/v1/probe_service_request");
    round_trip::<ProbeServiceResponse>("pylon/v1/probe_service_response");
    round_trip::<ProbeServiceResponse>("pylon/v1/probe_service_response_failed");
    round_trip::<ListPolicyGrantsResponse>("pylon/v1/list_policy_grants_response");
    round_trip::<CreatePolicyGrantRequest>("pylon/v1/create_policy_grant_request");
    round_trip::<PolicyGrant>("pylon/v1/policy_grant");
    round_trip::<ListPolicyGroupMembersResponse>("pylon/v1/list_policy_group_members_response");
    round_trip::<AddPolicyGroupMemberRequest>("pylon/v1/add_policy_group_member_request");
    round_trip::<PolicyGroupMember>("pylon/v1/policy_group_member");
    round_trip::<AdminEndpoint>("pylon/v1/create_admin_endpoint_request");
    round_trip::<AdminEndpoint>("pylon/v1/admin_endpoint");
    round_trip::<ListAdminEndpointsResponse>("pylon/v1/list_admin_endpoints_response");
    round_trip::<AdminError>("pylon/v1/admin_error");
    round_trip::<AdminError>("pylon/v1/admin_error_sign_in");
    round_trip::<PylonHealth>("pylon/v1/pylon_health");
    round_trip::<PylonHealth>("pylon/v1/pylon_health_minimal");
}

/// Rust writes the numbers in knobs as floats (`250.0`), so compare messages.
#[test]
fn theme_round_trips() {
    let raw = include_str!("../../samples/common/v1/theme_payload.json");
    let theme: ThemePayload = from_wire_json(raw).unwrap();
    assert_eq!(theme.theme.as_deref(), Some("void"));
    assert_eq!(theme.knobs.as_ref().unwrap().fields["accent-hue"], 250.0.into());
    let again: ThemePayload = from_wire_json(&to_wire_json(&theme).unwrap()).unwrap();
    assert_eq!(again, theme);

    let null: ThemePayload = from_wire_json(r#"{"theme":"void","skin":null}"#).unwrap();
    assert_eq!(null.skin, None);
    assert!(from_wire_json::<ThemePayload>(r#"{"theme":"a","theme":"b"}"#).is_err());
}

/// Pylon writes empty fields today.
#[test]
fn reads_todays_empty_fields() {
    let grants: ListPolicyGrantsResponse =
        from_wire_json(r#"{"grants":[],"bootstrap_admins":[]}"#).unwrap();
    assert!(grants.grants.is_empty() && grants.bootstrap_admins.is_empty());

    let health: PylonHealth = from_wire_json(
        r#"{"status":"healthy","checks":[],"services":{"total":0,"connected":0}}"#,
    )
    .unwrap();
    assert_eq!(health.services.unwrap().total, 0);
}

/// A service that names no WebSocket paths gives `"ws_paths": null` today, which
/// the Rust bindings refuse (service_admin.proto says so).
#[test]
fn refuses_a_probe_with_null_ws_paths() {
    let probe = |body| from_wire_json::<ProbeServiceResponse>(body);
    assert!(probe(r#"{"manifest":{"name":"a","ws_paths":null}}"#).is_err());
    assert!(probe(r#"{"manifest":{"name":"a","ws_paths":[]}}"#).is_ok());
}
