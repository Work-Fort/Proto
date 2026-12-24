//! Bodies of Sharkfin's admin, policy, API key, agent hold, presence, preference
//! and health endpoints.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::sharkfin::v1::{
    CreateSharkfinApiKeyRequest, GetSharkfinPolicyResponse, ListChannelWatchesResponse,
    ListChatIdentitiesResponse, MessageSeqMap, MyMetadataResponse, ReactionWakeModes,
    ReleaseMessageSenderHoldRequest, RewriteMessageRefsRequest, SharkfinHealth, UserPresence,
    ValidateSharkfinPolicyRequest, ValidateSharkfinPolicyResponse,
};

macro_rules! assert_round_trip {
    ($raw:expr, $ty:ty) => {{
        let raw: &str = $raw;
        let msg: $ty = from_wire_json(raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(numbers(got), numbers(serde_json::from_str(raw).unwrap()));
    }};
}

/// Open values hold every number as a double, so 1 comes back as 1.0.
fn numbers(v: Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => a.into_iter().map(numbers).collect(),
        Value::Object(o) => o.into_iter().map(|(k, v)| (k, numbers(v))).collect(),
        v => v,
    }
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/sharkfin/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(
        &sample("list_chat_identities_response"),
        ListChatIdentitiesResponse
    );
    assert_round_trip!(&sample("message_seq_map"), MessageSeqMap);
    assert_round_trip!(
        &sample("rewrite_message_refs_request"),
        RewriteMessageRefsRequest
    );
    assert_round_trip!(
        &sample("get_sharkfin_policy_response"),
        GetSharkfinPolicyResponse
    );
    assert_round_trip!(
        &sample("validate_sharkfin_policy_request"),
        ValidateSharkfinPolicyRequest
    );
    assert_round_trip!(
        &sample("validate_sharkfin_policy_response"),
        ValidateSharkfinPolicyResponse
    );
    assert_round_trip!(
        &sample("create_sharkfin_api_key_request"),
        CreateSharkfinApiKeyRequest
    );
    assert_round_trip!(
        &sample("release_message_sender_hold_request"),
        ReleaseMessageSenderHoldRequest
    );
    assert_round_trip!(&sample("user_presence"), UserPresence);
    assert_round_trip!(&sample("my_metadata_response"), MyMetadataResponse);
    assert_round_trip!(&sample("reaction_wake_modes"), ReactionWakeModes);
    assert_round_trip!(
        &sample("list_channel_watches_response"),
        ListChannelWatchesResponse
    );
    assert_round_trip!(&sample("sharkfin_health"), SharkfinHealth);
}

#[test]
fn unset_differs_from_false_and_empty() {
    assert_round_trip!("{}", RewriteMessageRefsRequest);
    assert_round_trip!(r#"{"dry_run":false}"#, RewriteMessageRefsRequest);
    assert_round_trip!(r#"{"username":"u","metadata":{}}"#, MyMetadataResponse);
}

#[test]
fn reads_todays_test_results() {
    let raw =
        r#"{"valid":false,"results":[{"Name":"n","Passed":true,"Got":"deny","Want":"deny"}]}"#;
    let got: ValidateSharkfinPolicyResponse = from_wire_json(raw).unwrap();
    assert_eq!(got.results[0].name, "n");
    assert!(got.results[0].passed);
}
