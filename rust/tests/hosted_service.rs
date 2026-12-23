//! Nexus VM endpoints, project, lifecycle and log events.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{VmEvent, VmLogEvent, VmRef};

fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!("{}/../samples/nexus/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let msg: T = from_wire_json(&std::fs::read_to_string(path).unwrap()).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    msg
}

#[test]
fn endpoints_and_project() {
    let vm: VmRef = sample("vm_ref_endpoints.json");
    assert_eq!(vm.project_id, "prj_wiki");
    let (admin, stats) = (&vm.endpoints[0], &vm.endpoints[1]);
    assert_eq!((admin.port, admin.address.as_str()), (8080, "192.0.2.10:30080"));
    assert_eq!(stats.roles, ["metrics"]);
    assert_eq!(stats.path, "/metrics");
    assert!(stats.address.is_empty());
}

#[test]
fn moved_event_names_the_new_node() {
    let ev: VmEvent = sample("vm_event_moved.json");
    assert_eq!((ev.r#type.as_str(), ev.node_id.as_str()), ("moved", "node_b"));
    assert_eq!(ev.project_id, "prj_wiki");
    assert_eq!(ev.endpoints[0].address, "[2001:db8::b]:30081");
}

#[test]
fn log_events() {
    let ev: VmLogEvent = sample("vm_log_event.json");
    assert!(ev.partial && ev.time.is_some());
    assert_eq!((ev.stream.as_str(), ev.offset), ("stderr", 4096));
    let old: VmLogEvent = sample("vm_log_event_untagged.json");
    assert!(old.stream.is_empty() && old.time.is_none() && !old.partial);
}
