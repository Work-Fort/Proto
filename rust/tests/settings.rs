//! Pylon runtime settings bodies.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::pylon::v1::*;

fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned,
{
    let path = format!("{}/../samples/pylon/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let got: serde_json::Value = serde_json::from_str(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(got, want, "{name}");
    msg
}

#[test]
fn settings() {
    let settings = sample::<Settings>("settings.json");
    assert_eq!(settings.fort_name, "Example Fort");
    assert_eq!(settings.route_private_addresses, ["10.20.0.5", "fd00:20::5"]);
    assert_eq!(settings.app_domain, "apps.example");
    assert_eq!(settings.public_url, "https://fort.example");

    let minimal = sample::<Settings>("settings_minimal.json");
    assert_eq!(minimal.poll_interval, "10s");
    assert!(minimal.route_private_addresses.is_empty());
    assert!(minimal.app_domain.is_empty());
    assert!(minimal.public_url.is_empty());
}

#[test]
fn patch() {
    let patch: PatchSettingsRequest = sample("patch_settings_request.json");
    assert_eq!(patch.poll_interval.as_deref(), Some("1m30s"));
    assert_eq!(patch.route_private_addresses.unwrap().addresses, ["10.20.0.6"]);
    assert_eq!((patch.fort_name, patch.probe_timeout, patch.app_domain), (None, None, None));
    assert_eq!(patch.public_url, None);

    let clear: PatchSettingsRequest = sample("patch_settings_request_clear.json");
    assert_eq!(clear.fort_name.as_deref(), Some(""));
    assert_eq!(clear.app_domain.as_deref(), Some(""));
    assert_eq!(clear.public_url.as_deref(), Some(""));
    assert!(clear.route_private_addresses.unwrap().addresses.is_empty());
    assert_eq!((clear.poll_interval, clear.probe_timeout), (None, None));
}
