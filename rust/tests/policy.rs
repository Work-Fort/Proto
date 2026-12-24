//! Eval bodies of the shared permission contract: paging, everything a person
//! can do, and "anywhere"; and a rule with the bare `*`.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::policy::v1::*;

fn read(name: &str) -> String {
    let path = format!("{}/../samples/policy/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

/// Reads a sample and checks that it survives a round trip.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let raw = read(name);
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn bundle_revisions() {
    let got: GetBundleResponse = sample("get_bundle_response.json");
    let save: UpdateBundleRequest = sample("update_bundle_request.json");
    assert_eq!(got.revision, 12);
    assert_eq!(save.base_revision, Some(got.revision));
    let list: ListBundlesResponse = sample("list_bundles_response.json");
    assert_eq!(list.revision, 12);
    let assignments: ListBundleAssignmentsResponse =
        sample("list_bundle_assignments_response.json");
    assert_eq!(assignments.revision, 12);
    let assign: CreateBundleAssignmentRequest = sample("create_bundle_assignment_request.json");
    assert_eq!(assign.base_revision, Some(12));

    // Without base_revision there is no check.
    let raw = r#"{"name":"writer"}"#;
    let unchecked: UpdateBundleRequest = from_wire_json(raw).unwrap();
    assert_eq!(unchecked.base_revision, None);
    assert_eq!(to_wire_json(&unchecked).unwrap(), raw);
}

#[test]
fn bundle_caller_rights() {
    let list: ListBundlesResponse = sample("list_bundles_response_editor.json");
    assert!(list.can_create);
    let rights: Vec<_> = list
        .bundles
        .iter()
        .map(|b| (b.privileged, b.can_replace))
        .collect();
    assert_eq!(rights, [(false, true), (true, false)]);

    // Left out means false.
    let reader: ListBundlesResponse = sample("list_bundles_response.json");
    assert!(!reader.can_create && reader.bundles.iter().all(|b| !b.can_replace));
}

#[test]
fn bundles_supported() {
    let no: ListCapabilitiesResponse = sample("capabilities_bundles_unsupported.json");
    assert_eq!(no.bundles_supported, Some(false));
    let raw = r#"{"bundles_supported":true,"service":"combine"}"#;
    let yes: ListCapabilitiesResponse = from_wire_json(raw).unwrap();
    assert_eq!(yes.bundles_supported, Some(true));
    assert_eq!(to_wire_json(&yes).unwrap(), raw);
    // An older service doesn't say: absent, not false.
    let older: ListCapabilitiesResponse = sample("capabilities.json");
    assert_eq!(older.bundles_supported, None);
}

#[test]
fn who_may_page() {
    let req: EvalPolicyRequest = sample("eval_request_who_may_page.json");
    assert_eq!(req.principal, None);
    assert_eq!(req.limit, Some(2));
    assert_eq!(req.principal_query.as_deref(), Some("LEAD"));
    let page: EvalPolicyResponse = sample("eval_response_who_may_page.json");
    assert_eq!(page.decisions.len(), 2);
    assert_eq!(page.total, Some(5));
    assert!(page.next_page_token.is_some());

    // No match: an explicit 0 and no next page.
    let none: EvalPolicyResponse = from_wire_json(r#"{"decisions":[],"total":0}"#).unwrap();
    assert_eq!((none.total, &none.next_page_token), (Some(0), &None));
    assert_eq!(to_wire_json(&none).unwrap(), r#"{"total":0}"#);
}

#[test]
fn everything_a_person_can_do() {
    let req: EvalPolicyRequest = sample("eval_request_person.json");
    assert_eq!(req.permission, "");
    let resp: EvalPolicyResponse = sample("eval_response_person.json");
    assert_eq!(resp.permission, "");
    assert_eq!(resp.total, None);
    let caps: ListCapabilitiesResponse = from_wire_json(&read("capabilities.json")).unwrap();
    let mut want: Vec<_> = caps.capabilities.iter().map(|c| &c.name).collect();
    let mut got: Vec<_> = resp.decisions.iter().map(|d| &d.permission).collect();
    want.sort();
    got.sort();
    assert_eq!(got, want);
    assert!(resp.decisions.iter().any(|d| !d.allowed));
}

#[test]
fn anywhere() {
    let req: EvalPolicyRequest = sample("eval_request_anywhere.json");
    assert!(req.anywhere && req.resource.is_empty());
    let resp: EvalPolicyResponse = sample("eval_response_anywhere.json");
    let sources = &resp.decisions[0].sources;
    assert_eq!(sources[0].grant.as_ref().unwrap().scope["branch"], "release/*");
    assert!(sources[0].assignment_scope.is_empty());
    assert!(sources[1].grant.as_ref().unwrap().scope.is_empty());
    assert_eq!(sources[1].assignment_scope["repo"], "flow*");
}

#[test]
fn bare_wildcard() {
    // Timestamps differ in form ("+00:00"), so compare the policy itself.
    let raw = read("get_policy_response_bare_wildcard.json");
    let resp: GetPolicyResponse = from_wire_json(&raw).unwrap();
    let policy = resp.snapshot.unwrap().policy.unwrap();
    let grant = &policy.rules[0].grants[0];
    assert_eq!(grant.permission, "*");
    assert!(grant.scope.is_empty());
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&policy).unwrap(), want["snapshot"]["policy"]);
}

#[test]
fn scoped_privileged_and_explicit_only() {
    let caps: ListCapabilitiesResponse = sample("capabilities.json");
    let cap = |name: &str| caps.capabilities.iter().find(|c| c.name == name).unwrap();
    let forge = cap("combine:repo:forge_admin");
    assert!(forge.privileged && !forge.explicit_only);
    assert_eq!(forge.scope_keys, ["repo"]);
    let act = cap("combine:bundle:act-for-user");
    assert!(act.privileged && act.explicit_only);

    let who: EvalPolicyResponse = sample("eval_response_who_may_explicit_only.json");
    let source = &who.decisions[0].sources[0];
    assert_eq!(source.kind, "rule");
    assert_eq!(source.grant.as_ref().unwrap().permission, act.name);
}
