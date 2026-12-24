//! Bodies of Sharkfin's channel, message and card endpoints, and its WebSocket
//! frames.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::sharkfin::v1::{
    ActOnCardRequest, CardRevision, ChannelMessage, ListChannelsResponse, ListMessagesResponse,
    NewMessage, SetChannelNotifyRequest, SocketFrame, StaleCardError, UpdateChannelRequest,
    UpdateWebhookRequest,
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
    assert_round_trip!(&sample("list_channels_response"), ListChannelsResponse);
    assert_round_trip!(&sample("update_channel_request"), UpdateChannelRequest);
    assert_round_trip!(
        &sample("update_channel_request_clear"),
        UpdateChannelRequest
    );
    assert_round_trip!(
        &sample("set_channel_notify_request"),
        SetChannelNotifyRequest
    );
    assert_round_trip!(&sample("update_webhook_request"), UpdateWebhookRequest);
    assert_round_trip!(&sample("list_messages_response"), ListMessagesResponse);
    assert_round_trip!(&sample("act_on_card_request"), ActOnCardRequest);
    assert_round_trip!(&sample("stale_card_error"), StaleCardError);
    assert_round_trip!(&sample("card_revision"), CardRevision);
    assert_round_trip!(&sample("new_message"), NewMessage);
    assert_round_trip!(&sample("socket_frame_request"), SocketFrame);
    assert_round_trip!(&sample("socket_frame_error"), SocketFrame);
}

#[test]
fn empty_values_that_mean_something_stay() {
    assert_round_trip!("{}", UpdateChannelRequest);
    assert_round_trip!(
        r#"{"display_name":"","public":false,"team":"","parent":""}"#,
        UpdateChannelRequest
    );
    assert_round_trip!(r#"{"type":"error","ok":false}"#, SocketFrame);
}

#[test]
fn reads_todays_number_ids() {
    let got: ChannelMessage = from_wire_json(r#"{"id":4821,"seq":12}"#).unwrap();
    assert_eq!((got.id, got.seq), (4821, 12));
}
