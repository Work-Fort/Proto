//! Pylon network access policy bodies.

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
fn create_and_list() {
    let req: CreateNetworkPolicyRequest = sample("create_network_policy_request.json");
    assert_eq!(req.policy.unwrap().source_cidrs, ["10.20.0.0/16", "10.0.0.5"]);
    let resp: CreateNetworkPolicyResponse = sample("create_network_policy_response.json");
    let list: ListNetworkPoliciesResponse = sample("list_network_policies_response.json");
    assert_eq!(list.policies.len(), 2);
    assert_eq!(resp.policy.as_ref(), list.policies.first());
}

#[test]
fn update_and_error() {
    let req: UpdateNetworkPolicyRequest = sample("update_network_policy_request.json");
    assert_eq!((req.name.as_str(), req.base_revision), ("pol_data_clients", 1));
    let resp: UpdateNetworkPolicyResponse = sample("update_network_policy_response.json");
    assert_eq!(resp.policy.unwrap().source_cidrs, req.source_cidrs);
    let err: NetworkPolicyError = sample("network_policy_error_invalid_policy.json");
    assert_eq!(err.code, "invalid_policy");
}
