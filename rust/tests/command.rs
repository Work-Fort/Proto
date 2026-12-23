//! Slash-command manifests and answers: the JSON samples survive a round trip.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::common::v1::{SlashCommandAnswer, SlashCommandManifest};

fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/common/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn samples_round_trip() {
    let manifest: SlashCommandManifest = sample("slash_command_manifest.json");
    let action = manifest.commands[0].action.as_ref().unwrap();
    assert_eq!(
        (action.kind.as_str(), action.endpoint.as_str()),
        ("markdown", "/v1/commands/cluster")
    );
    assert_eq!(manifest.commands[1].shareable, Some(false));
    let all: SlashCommandManifest = sample("slash_command_manifest_all_fields.json");
    assert_eq!(all.commands[0].shareable, None);
    let _: SlashCommandAnswer = sample("slash_command_answer.json");
    let empty: SlashCommandAnswer = sample("slash_command_answer_empty.json");
    assert_eq!(
        (empty.body.as_deref(), empty.shareable),
        (Some(""), Some(false))
    );
}
