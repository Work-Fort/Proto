//! Bodies of Combine's settings API.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::combine::v1::*;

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
    round_trip::<ListSettingsResponse>("combine/v1/list_settings_response");
    round_trip::<Setting>("combine/v1/setting_empty_value");
    round_trip::<UpdateSettingRequest>("combine/v1/update_setting_request");
    round_trip::<UpdateSettingRequest>("combine/v1/update_setting_request_clear");
    round_trip::<SettingChange>("combine/v1/setting_change");
    round_trip::<ListSettingChangesResponse>("combine/v1/list_setting_changes_response");
    round_trip::<ApiError>("combine/v1/setting_error_invalid");
}

#[test]
fn an_empty_value_is_not_a_missing_one() {
    let clear: UpdateSettingRequest = from_wire_json(r#"{"value":""}"#).unwrap();
    assert_eq!(clear.value.as_deref(), Some(""));
    let missing: UpdateSettingRequest = from_wire_json("{}").unwrap();
    assert_eq!(missing.value, None);
}
