//! Bodies of Sharkfin's file sharing and message statistics endpoints.

use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::sharkfin::v1::{
    AttachmentShareExistsError, AttachmentShareLink, CreateAttachmentShareRequest,
    GetAttachmentShareResponse, GetMessageStatsResponse,
};

macro_rules! assert_round_trip {
    ($name:expr, $ty:ty) => {{
        let raw = sample($name);
        let msg: $ty = from_wire_json(&raw).unwrap();
        let got: Value = serde_json::from_str(&to_wire_json(&msg).unwrap()).unwrap();
        assert_eq!(got, serde_json::from_str::<Value>(&raw).unwrap());
    }};
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/sharkfin/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!("get_attachment_share_response", GetAttachmentShareResponse);
    assert_round_trip!(
        "create_attachment_share_request",
        CreateAttachmentShareRequest
    );
    assert_round_trip!("attachment_share_link", AttachmentShareLink);
    assert_round_trip!("attachment_share_exists_error", AttachmentShareExistsError);
    assert_round_trip!("get_message_stats_response", GetMessageStatsResponse);
}

#[test]
fn reads_todays_counts() {
    let raw = r#"{"totals":{"all_time":{"count":12,"previous":7}},"hourly":[0,2]}"#;
    let got: GetMessageStatsResponse = from_wire_json(raw).unwrap();
    assert_eq!(got.totals.unwrap().all_time.unwrap().count, 12);
    assert_eq!(got.hourly, [0, 2]);
}
