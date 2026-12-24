//! Sharkfin's channel bodies with a display name: the JSON samples read and
//! write back as the same JSON (Rust sorts the keys).

use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::sharkfin::v1::{
    ChannelUpdated, CreateChannelRequest, CreateChannelResponse,
};

fn json(raw: &str) -> serde_json::Value {
    serde_json::from_str(raw).unwrap()
}

#[test]
fn create_channel_round_trips() {
    let raw = include_str!("../../samples/sharkfin/v1/create_channel_request.json");
    let request: CreateChannelRequest = from_wire_json(raw).unwrap();
    assert_eq!(request.display_name, "Design Team³");
    assert_eq!(to_wire_value(&request).unwrap(), json(raw));

    let raw = include_str!("../../samples/sharkfin/v1/create_channel_response.json");
    let response: CreateChannelResponse = from_wire_json(raw).unwrap();
    assert_eq!(
        (response.id, response.display_name.as_str()),
        (42, "Design Team³")
    );
    assert_eq!(to_wire_value(&response).unwrap(), json(raw));
}

#[test]
fn channel_updated_round_trips() {
    for (raw, display_name) in [
        (
            include_str!("../../samples/sharkfin/v1/channel_updated.json"),
            "Design Team³",
        ),
        (
            include_str!("../../samples/sharkfin/v1/channel_updated_no_display_name.json"),
            "",
        ),
    ] {
        let msg: ChannelUpdated = from_wire_json(raw).unwrap();
        assert_eq!(msg.display_name, display_name);
        assert_eq!(to_wire_value(&msg).unwrap(), json(raw));
    }
}
