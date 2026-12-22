//! Bodies for starting a game from Arcade, and the projects in Hive's team
//! directory.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::hive::v1::{DirectoryTeam, TeamDirectory};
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
    let req: CreateGameLaunchRequest = sample("pylon/v1/create_game_launch_request.json");
    assert_eq!(req.project_id, "prj_moose");
    assert_eq!(req.bundle_digest.len(), 64);
    // A player named in the body is dropped.
    let req: CreateGameLaunchRequest =
        from_wire_json(r#"{"game_id":"g","player_id":"sub-2"}"#).unwrap();
    assert_eq!(to_wire_json(&req).unwrap(), r#"{"game_id":"g"}"#);

    let resp: CreateGameLaunchResponse = sample("pylon/v1/create_game_launch_response.json");
    let redeem: RedeemGameTicketRequest = sample("pylon/v1/redeem_game_ticket_request.json");
    let (address, fragment) = resp.launch_url.split_once('#').unwrap();
    assert_eq!(fragment, redeem.ticket);
    assert!(address.starts_with("https://"));
    assert!(address.ends_with(&format!(".{}/", resp.game_domain)));
    assert!(resp.ticket_expires_at.is_some());
}

#[test]
fn redeem_and_error() {
    let resp: RedeemGameTicketResponse = sample("pylon/v1/redeem_game_ticket_response.json");
    assert_eq!(resp.entry_point, "index.html");
    assert_eq!(resp.controls[1].action, "Jump");
    let err: GameLaunchError = sample("pylon/v1/game_launch_error_ticket_invalid.json");
    assert_eq!(err.code, "ticket_invalid");
}

#[test]
fn team_directory_projects() {
    let dir: TeamDirectory = sample("hive/v1/team_directory.json");
    assert_eq!(dir.teams[0].projects[0].id, "prj_moose");
    assert!(dir.teams[1].projects.is_empty());
    let empty: DirectoryTeam = from_wire_json(r#"{"id":"t","projects":[]}"#).unwrap();
    assert_eq!(to_wire_json(&empty).unwrap(), r#"{"id":"t"}"#);
}
