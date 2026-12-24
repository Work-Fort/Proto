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
    assert!(listed.accounts[0].usable && listed.accounts[0].reason.is_empty());
    assert!(!listed.accounts[1].usable && !listed.accounts[1].reason.is_empty());
    assert!(moved.off_list && !moved.switching);

    assert!(sample("list_auto_switch_agents_response_empty.json")
        .agents
        .is_empty());
}
