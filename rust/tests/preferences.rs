//! Flow's per-user preferences and action summary.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::flow::v1::{
    ActionSummary, GetMyPreferencesResponse, UpdateMyPreferencesRequest,
    UpdateMyPreferencesResponse, UserPreferences,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

fn window(prefs: Option<UserPreferences>) -> Option<i64> {
    prefs.unwrap().badge_due_within.map(|d| d.seconds)
}

#[test]
fn preferences() {
    let set: GetMyPreferencesResponse = sample("flow/v1/get_my_preferences_response.json");
    assert_eq!(window(set.preferences), Some(86_400));
    let unset: GetMyPreferencesResponse = sample("flow/v1/get_my_preferences_response_unset.json");
    assert_eq!(window(unset.preferences), None);

    let update: UpdateMyPreferencesRequest = sample("flow/v1/update_my_preferences_request.json");
    assert!(!update.clear_badge_due_within);
    assert_eq!(window(update.preferences), Some(86_400));
    let clear: UpdateMyPreferencesRequest =
        sample("flow/v1/update_my_preferences_request_clear.json");
    assert!(clear.clear_badge_due_within && clear.preferences.is_none());
    let stored: UpdateMyPreferencesResponse = sample("flow/v1/update_my_preferences_response.json");
    assert_eq!(window(stored.preferences), Some(86_400));
}

#[test]
fn notice_mentions() {
    let set: UpdateMyPreferencesRequest =
        sample("flow/v1/update_my_preferences_request_notice_mentions.json");
    let kinds = set.preferences.unwrap().notice_mentions.unwrap();
    assert_eq!(
        (kinds.comments, kinds.reviews, kinds.status),
        (Some(true), None, Some(false))
    );
    let clear: UpdateMyPreferencesRequest =
        sample("flow/v1/update_my_preferences_request_clear_notice_mentions.json");
    assert!(clear.clear_notice_mentions && clear.preferences.is_none());
}

#[test]
fn action_summary() {
    let off: ActionSummary = sample("flow/v1/action_summary.json");
    assert_eq!((off.total_count, off.due_soon_count), (Some(3), None));
    let on: ActionSummary = sample("flow/v1/action_summary_window.json");
    assert_eq!((on.total_count, on.due_soon_count), (Some(1), Some(0)));
}
