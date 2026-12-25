//! Pylon endpoint registry bodies, the route role condition and the project
//! of a discovered service.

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
fn entries_of_two_sources() {
    let list: ListEndpointsResponse = sample("list_endpoints_response.json");
    let (nexus, operator) = (&list.endpoints[0], &list.endpoints[1]);
    assert_eq!((nexus.source.as_str(), nexus.source_ref.as_str()), ("nexus", "vm_7f3a"));
    assert_eq!(nexus.state(), EndpointState::Available);
    assert_eq!(operator.source, "operator");
    assert_eq!(operator.protocol(), RouteProtocol::Udp);
}

#[test]
fn stop_and_disable() {
    let update: UpdateEndpointRequest = sample("update_endpoint_request_stopped.json");
    let entry = update.endpoint.unwrap();
    assert_eq!(entry.state(), EndpointState::Stopped);
    assert!(entry.address.is_none());
    let set: SetEndpointDisabledRequest = sample("set_endpoint_disabled_request.json");
    assert_eq!(set.disabled, Some(true));
    let missing: SetEndpointDisabledRequest = from_wire_json(r#"{"endpoint_id":"ep_1"}"#).unwrap();
    assert_eq!(missing.disabled, None);
}

#[test]
fn role_condition_and_service_project() {
    let req: CreateRouteRequest = sample("create_route_request_role.json");
    let access = req.route.unwrap().access.unwrap();
    assert_eq!(access.required_role_id.as_deref(), Some("role_wiki_admins"));
    let list: ServiceList = sample("service_list_project.json");
    assert_eq!(list.services[0].project_id, None);
    assert_eq!(list.services[1].project_id.as_deref(), Some("prj_wiki"));
}

#[test]
fn service_route_id() {
    let list: ServiceList = sample("service_list_route.json");
    assert_eq!(list.services[0].route_id.as_deref(), Some("rte_7f3a"));
    assert_eq!(list.services[1].project_id.as_deref(), Some("prj_wiki"));
    assert_eq!(list.services[1].route_id, None);
}
