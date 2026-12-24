//! Bodies of Combine's policy, key, user, network and health endpoints.

use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::combine::v1::{
    CheckCombinePolicyResponse, CombineHealth, CombinePolicy, CombinePolicyTeamSync,
    CreateCombineApiKeyResponse, CreateUserTokenRequest, CurrentUser,
    ListCombinePolicyRulesResponse, ListUserTokensResponse, UpstreamNetworkSettings, UserToken,
};

macro_rules! assert_round_trip {
    ($raw:expr, $ty:ty) => {{
        let raw: &str = $raw;
        let msg: $ty = from_wire_json(raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(got, serde_json::from_str::<Value>(raw).unwrap());
    }};
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/combine/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(&sample("combine_policy"), CombinePolicy);
    assert_round_trip!(
        &sample("list_combine_policy_rules_response"),
        ListCombinePolicyRulesResponse
    );
    assert_round_trip!(
        &sample("check_combine_policy_response_denied"),
        CheckCombinePolicyResponse
    );
    assert_round_trip!(&sample("combine_policy_team_sync"), CombinePolicyTeamSync);
    assert_round_trip!(
        &sample("create_combine_api_key_response"),
        CreateCombineApiKeyResponse
    );
    assert_round_trip!(&sample("create_user_token_request"), CreateUserTokenRequest);
    assert_round_trip!(&sample("list_user_tokens_response"), ListUserTokensResponse);
    assert_round_trip!(&sample("current_user"), CurrentUser);
    assert_round_trip!(
        &sample("upstream_network_settings"),
        UpstreamNetworkSettings
    );
    assert_round_trip!(&sample("combine_health"), CombineHealth);
}

#[test]
fn reads_todays_numbers_and_nulls() {
    let token: UserToken = from_wire_json(r#"{"id":5,"name":"n"}"#).unwrap();
    assert_eq!(token.id, 5);
    let teams: CombinePolicyTeamSync =
        from_wire_json(r#"{"state":"never_synced","last_success":null,"age_seconds":null}"#)
            .unwrap();
    assert!(teams.last_success.is_none() && teams.age_seconds.is_none());
}
