//! Bodies of Hive's catalog, rollout, tool set, policy and settings endpoints.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::{
    CreateAccountRolloutResponse, DeviceGrants, EvaluateHivePolicyRequest, HivePolicy,
    ListPreferencesResponse, ModelPreset, PermissionRecord, PolicyBundlesSnapshot,
    PutCredentialRefsRequest, ToolSet, UpdateModelPresetRequest, UpdateProviderAccountRequest,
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

/// Open maps hold every number as a double, so 1 comes back as 1.0.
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
    std::fs::read_to_string(format!("{dir}/../samples/hive/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(
        &sample("update_provider_account_request"),
        UpdateProviderAccountRequest
    );
    assert_round_trip!(
        &sample("put_credential_refs_request"),
        PutCredentialRefsRequest
    );
    assert_round_trip!(&sample("model_preset"), ModelPreset);
    assert_round_trip!(
        &sample("create_account_rollout_response"),
        CreateAccountRolloutResponse
    );
    assert_round_trip!(&sample("tool_set"), ToolSet);
    assert_round_trip!(&sample("hive_policy"), HivePolicy);
    assert_round_trip!(
        &sample("evaluate_hive_policy_request"),
        EvaluateHivePolicyRequest
    );
    assert_round_trip!(&sample("policy_bundles_snapshot"), PolicyBundlesSnapshot);
    assert_round_trip!(
        &sample("list_preferences_response"),
        ListPreferencesResponse
    );
    assert_round_trip!(&sample("device_grants"), DeviceGrants);
}

#[test]
fn empty_values_that_mean_something_stay() {
    assert_round_trip!("{}", UpdateModelPresetRequest);
    assert_round_trip!(
        r#"{"priority":0,"settings":{},"hidden":false,"tier":""}"#,
        UpdateModelPresetRequest
    );
}

#[test]
fn reads_todays_pascal_case_keys() {
    let got: PermissionRecord = from_wire_json(r#"{"ID":"perm_1","Name":"team:read"}"#).unwrap();
    assert_eq!(
        (got.id.as_str(), got.name.as_str()),
        ("perm_1", "team:read")
    );
}
