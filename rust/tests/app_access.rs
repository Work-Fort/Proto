//! Bodies for opening an app through a Pylon route with access mode ticket.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::pylon::v1::*;

/// Reads a sample and checks that it survives a round trip.
fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let mut got = to_wire_value(&msg).unwrap();
    // pbjson-types writes "+00:00" instead of "Z".
    if let Some(serde_json::Value::String(at)) = got.get_mut("ticket_expires_at") {
        *at = at.replace("+00:00", "Z");
    }
    assert_eq!(got, want, "{name}");
    msg
}

#[test]
fn launch() {
    let by_route: CreateAppLaunchRequest = sample("pylon/v1/create_app_launch_request_route.json");
    assert_eq!(by_route.route_id, "rte_7f3a");
    assert!(by_route.app_id.is_empty() && by_route.digest.is_empty());
    let by_app: CreateAppLaunchRequest = sample("pylon/v1/create_app_launch_request_app.json");
    assert!(by_app.route_id.is_empty());
    assert_eq!(by_app.digest.len(), 64);
    // A build that isn't live, of the same app.
    let test_build: CreateAppLaunchRequest = sample("pylon/v1/create_app_launch_request_test_build.json");
    assert_eq!(test_build.app_id, by_app.app_id);
    assert_eq!(test_build.digest.len(), 64);
    assert_ne!(test_build.digest, by_app.digest);
    // The app reads and writes the named app state slot; empty means none.
    let with_slot: CreateAppLaunchRequest = sample("pylon/v1/create_app_launch_request_slot.json");
    assert_eq!(with_slot.slot_id, "slot_1");
    assert!(by_route.slot_id.is_empty() && by_app.slot_id.is_empty());
    // A user named in the body is dropped.
    let req: CreateAppLaunchRequest =
        from_wire_json(r#"{"route_id":"r","user_id":"sub-2"}"#).unwrap();
    assert_eq!(to_wire_json(&req).unwrap(), r#"{"route_id":"r"}"#);

    let resp: CreateAppLaunchResponse = sample("pylon/v1/create_app_launch_response.json");
    let redeem: RedeemAppTicketRequest = sample("pylon/v1/redeem_app_ticket_request.json");
    let (address, fragment) = resp.launch_url.split_once('#').unwrap();
    assert_eq!(fragment, redeem.ticket);
    assert!(address.starts_with("https://"));
    assert!(address.ends_with(&format!(
        ".{}/.well-known/workfort/app-launch/",
        resp.app_domain
    )));
    // A reloaded launch page sends an empty ticket with the session cookie.
    let reload: RedeemAppTicketRequest = sample("pylon/v1/redeem_app_ticket_request_reload.json");
    assert!(reload.ticket.is_empty());
    assert!(resp.ticket_expires_at.is_some());
}

#[test]
fn redeem_and_errors() {
    let resp: RedeemAppTicketResponse = sample("pylon/v1/redeem_app_ticket_response.json");
    assert_eq!(resp.entry_point, "index.html");
    assert_eq!(resp.controls[1].action, "Jump");
    assert!(resp.slot_id.is_empty());
    let with_slot: RedeemAppTicketResponse = sample("pylon/v1/redeem_app_ticket_response_slot.json");
    assert_eq!(with_slot.slot_id, "slot_1");
    let service: RedeemAppTicketResponse =
        sample("pylon/v1/redeem_app_ticket_response_service.json");
    assert!(service.entry_point.is_empty() && service.controls.is_empty());
    let err: AppAccessError = sample("pylon/v1/app_access_error_ticket_invalid.json");
    assert_eq!(err.code, "ticket_invalid");
    let err: AppAccessError = sample("pylon/v1/app_access_error_people_only.json");
    assert_eq!(err.code, "people_only");
}
