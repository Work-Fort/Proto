//! Pylon host suffix grant, internal suffix and certificate settings bodies.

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
fn host_suffix_grants() {
    let req: GrantHostSuffixRequest = sample("grant_host_suffix_request.json");
    assert_eq!(req.sources, ["internal", "public"]);
    let grant = sample::<GrantHostSuffixResponse>("grant_host_suffix_response.json").grant.unwrap();
    assert_eq!((&grant.project_id, &grant.suffix), (&req.project_id, &req.suffix));
    let list: ListHostSuffixGrantsResponse = sample("list_host_suffix_grants_response.json");
    assert_eq!(list.grants.last(), Some(&grant));
    let revoke: RevokeHostSuffixRequest = sample("revoke_host_suffix_request.json");
    assert_eq!((revoke.project_id, revoke.suffix), (grant.project_id, grant.suffix));
    let err: RouteError = sample("route_error_invalid_source.json");
    assert_eq!((err.code.as_str(), err.field.as_str()), ("invalid_route", "sources[1]"));
}

#[test]
fn internal_suffixes() {
    let req: AddInternalSuffixRequest = sample("add_internal_suffix_request.json");
    let resp: AddInternalSuffixResponse = sample("add_internal_suffix_response.json");
    assert_eq!(resp.suffix.as_ref().unwrap().suffix, req.suffix);
    let list: ListInternalSuffixesResponse = sample("list_internal_suffixes_response.json");
    assert_eq!(list.suffixes.first(), resp.suffix.as_ref());
    let remove: RemoveInternalSuffixRequest = sample("remove_internal_suffix_request.json");
    assert_eq!(list.suffixes[1].suffix, remove.suffix);
}

#[test]
fn certificate_settings() {
    let defaults: GetCertificateSettingsResponse = sample("get_certificate_settings_response_defaults.json");
    let defaults = defaults.settings.unwrap();
    assert_eq!((defaults.public_enabled, defaults.revision), (false, 1));
    assert_eq!((defaults.public_dns_provider.as_str(), defaults.check_http_names), ("", false));

    let req: UpdateCertificateSettingsRequest = sample("update_certificate_settings_request.json");
    assert_eq!((req.base_revision, req.public_enabled), (defaults.revision, Some(true)));
    assert_eq!(req.public_names_per_week, None);
    let resp: UpdateCertificateSettingsResponse = sample("update_certificate_settings_response.json");
    let stored: GetCertificateSettingsResponse = sample("get_certificate_settings_response.json");
    assert_eq!(resp.settings, stored.settings);
    let settings = resp.settings.unwrap();
    assert_eq!(settings.revision, 2);
    assert_eq!(req.public_dns_provider, Some(settings.public_dns_provider));
    assert_eq!(req.public_dns_zone_id, Some(settings.public_dns_zone_id));
    assert_eq!(req.check_http_names, Some(settings.check_http_names));

    let clear: UpdateCertificateSettingsRequest = sample("update_certificate_settings_request_clear.json");
    assert_eq!((clear.public_enabled, clear.public_names_per_week), (Some(false), Some(0)));
    assert_eq!(clear.internal_eab_key_id.as_deref(), Some(""));
    assert_eq!((clear.public_dns_provider.as_deref(), clear.public_dns_zone_id.as_deref()), (Some(""), Some("")));
    assert_eq!(clear.check_http_names, Some(false));
    let err: RouteError = sample("route_error_missing_dns_zone.json");
    assert_eq!((err.code.as_str(), err.field.as_str()), ("invalid_route", "public_dns_zone_id"));
    let err: RouteError = sample("route_error_stale_settings.json");
    assert_eq!(err.code, "stale_revision");
}
