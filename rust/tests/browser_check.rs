//! Pylon browser check bodies.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::pylon::v1::*;

fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!("{}/../samples/pylon/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let msg: T = from_wire_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    msg
}

#[test]
fn create() {
    let resp: CreateBrowserCheckResponse = sample("create_browser_check_response.json");
    let check = resp.check.unwrap();
    assert_eq!(check.state(), BrowserCheckState::Pending);
    assert!(check.failures.is_empty());
    assert!(check.url.starts_with("http://pylon-check-"));
    assert!(check.url.ends_with("/.well-known/workfort/browser-check/"));
    assert_eq!(check.expires_at.unwrap().seconds - check.created_at.unwrap().seconds, 60);
}

#[test]
fn results() {
    let cases: [(&str, BrowserCheckState, &[&str]); 3] = [
        ("passed", BrowserCheckState::Passed, &[]),
        ("failed", BrowserCheckState::Failed, &["cookie_dropped"]),
        ("expired", BrowserCheckState::Expired, &["not_reached"]),
    ];
    for (name, state, failures) in cases {
        let resp: GetBrowserCheckResponse = sample(&format!("get_browser_check_response_{name}.json"));
        let check = resp.check.unwrap();
        assert_eq!(check.state(), state, "{name}");
        assert_eq!(check.failures, failures, "{name}");
    }
}
