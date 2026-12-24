//! Hive's list of agents with auto switch on: the JSON samples survive a round
//! trip.

use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::ListAutoSwitchAgentsResponse;

fn sample(name: &str) -> ListAutoSwitchAgentsResponse {
    let path = format!("{}/../samples/hive/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let msg: ListAutoSwitchAgentsResponse =
        from_wire_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let again: ListAutoSwitchAgentsResponse = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    msg
}

#[test]
fn samples_round_trip() {
    let list = sample("list_auto_switch_agents_response.json");
    let [listed, moved] = list.agents.as_slice() else {
        panic!("want two agents, got {list:?}");
    };
    assert!(listed.switching && !listed.off_list);
    assert_eq!(listed.accounts[0].usable, Some(true));
    // A usable account can have a reason too.
    assert_eq!(listed.accounts[0].reason, "already on main with model-a");
    assert_eq!(listed.accounts[1].usable, Some(false));
    assert!(!listed.accounts[1].reason.is_empty());
    assert!(moved.off_list && !moved.switching);

    assert!(sample("list_auto_switch_agents_response_empty.json")
        .agents
        .is_empty());
}

#[test]
fn usable_false_is_written_and_missing_stays_unset() {
    let list = sample("list_auto_switch_agents_response.json");
    let json = to_wire_json(&list).unwrap();
    assert!(json.contains(r#""usable":false"#), "{json}");

    // An older Hive.
    let old: ListAutoSwitchAgentsResponse =
        from_wire_json(r#"{"agents":[{"id":"agt_1","accounts":[{"account":"main"}]}]}"#).unwrap();
    assert_eq!(old.agents[0].accounts[0].usable, None);
    assert!(!to_wire_json(&old).unwrap().contains("usable"));
}
