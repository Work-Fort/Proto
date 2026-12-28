//! Pylon route certificates and the refusal of a host name.

use prost::Message;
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
fn public_certificate_issued() {
    let res: GetRouteResponse = sample("get_route_response_static_site.json");
    let route = res.route.unwrap();
    assert_eq!(route.listener.unwrap().certificate.unwrap().source, "public");
    let cert = route.status.unwrap().certificate.unwrap();
    assert_eq!(cert.source, "public");
    assert!(cert.not_after.is_some() && cert.last_error.is_empty());
}

#[test]
fn internal_certificate_requested_and_denied() {
    let req: CreateRouteRequest = sample("create_route_request_role.json");
    let listener = req.route.unwrap().listener.unwrap();
    assert_eq!(listener.certificate.unwrap().source, "internal");

    let res: GetRouteResponse = sample("get_route_response_certificate_denied.json");
    let status = res.route.unwrap().status.unwrap();
    assert_eq!(status.state(), RouteState::Failed);
    let cert = status.certificate.unwrap();
    assert!(cert.not_after.is_none() && !cert.last_error.is_empty());
}

#[test]
fn host_name_not_allowed() {
    let err: RouteError = sample("route_error_name_not_allowed.json");
    assert_eq!(err.code, "name_not_allowed");
    assert_eq!(err.field, "route.listener.match.host");
}

fn endpoint(route: &Route) -> &ServiceEndpoint {
    match route.upstream.as_ref().unwrap().kind.as_ref().unwrap() {
        upstream::Kind::ServiceEndpoint(e) => e,
        other => panic!("upstream = {other:?}"),
    }
}

#[test]
fn authorization_forwarded_and_host_preserved() {
    let req: CreateRouteRequest = sample("create_route_request_app_auth.json");
    let res: GetRouteResponse = sample("get_route_response_app_auth.json");
    let stored = res.route.unwrap();
    let binary = Route::decode(stored.encode_to_vec().as_slice()).unwrap();
    assert_eq!(binary, stored);
    for route in [req.route.unwrap(), stored, binary] {
        let access = route.access.as_ref().unwrap();
        assert_eq!(access.mode(), RouteAccessMode::Open);
        assert!(access.forward_authorization);
        assert!(endpoint(&route).preserve_host);
    }

    let err: RouteError = sample("route_error_forward_authorization.json");
    assert_eq!(err.code, "invalid_route");
    assert_eq!(err.field, "route.access.forward_authorization");
}

#[test]
fn authorization_and_host_default_off() {
    let req: CreateRouteRequest = sample("create_route_request_http_service.json");
    let route = req.route.unwrap();
    assert!(!route.access.as_ref().unwrap().forward_authorization);
    assert!(!endpoint(&route).preserve_host);

    let json = to_wire_json(&route).unwrap();
    assert!(!json.contains("forward_authorization") && !json.contains("preserve_host"), "{json}");
    assert!(Access::default().encode_to_vec().is_empty());
    assert!(ServiceEndpoint::default().encode_to_vec().is_empty());
}
