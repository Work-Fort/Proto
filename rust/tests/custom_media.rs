//! The vectors of the custom emoji and sticker contract
//! (contract-tests/custom_media.json), read as the types they name.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort;
use workfort_proto::workfort::sharkfin::v1::{
    ChannelMessage, CustomMediaKind, NewMessage, ReactionWakeMetadata,
};

fn vectors() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/custom_media.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    doc["vectors"].as_array().unwrap().clone()
}

/// Rust writes every number in a Struct with a fraction (7.0).
fn plain_numbers(v: &mut Value) {
    match v {
        Value::Number(n) => *v = n.as_f64().unwrap().into(),
        Value::Array(a) => a.iter_mut().for_each(plain_numbers),
        Value::Object(o) => o.values_mut().for_each(plain_numbers),
        _ => {}
    }
}

/// Reads a body and checks that it is written back unchanged, so that a field
/// that is unknown here fails.
fn check<T: Serialize + DeserializeOwned>(body: &Value) {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    // Rust writes UTC timestamps as "+00:00", the vectors as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let (mut got, mut want) = (serde_json::from_str(&got).unwrap(), body.clone());
    plain_numbers(&mut got);
    plain_numbers(&mut want);
    assert_eq!(got, want);
}

macro_rules! check_as {
    ($name:expr, $body:expr, { $($pkg:ident: $($typ:ident),+;)+ }) => {
        match $name {
            $($(concat!("workfort.", stringify!($pkg), ".v1.", stringify!($typ)) => {
                check::<workfort::$pkg::v1::$typ>($body)
            })+)+
            other => panic!("{other} is missing in this test"),
        }
    };
}

fn check_named(name: &str, body: &Value) {
    check_as!(name, body, {
        common: Notification;
        sharkfin: AddReactionRequest, AddReactionResponse, ChannelMessage, CustomMediaAsset, CustomMediaError, CustomMediaLimits, CustomMediaUpdated, ListCustomMediaAuditResponse, ListCustomMediaResponse, ListReactionsResponse, NewMessage, ReactToMessageRequest, ReactionChanged, RetireCustomMediaResponse, SendMessageRequest, SendMessageResponse, SocketError, SocketSendMessageRequest, UpdateCustomMediaRequest, UploadCustomMediaRequest;
    });
}

#[test]
fn bodies() {
    let mut bodies = 0;
    for vector in vectors() {
        for step in vector["steps"].as_array().unwrap() {
            // A value that doesn't exist: only servers have to handle it.
            let unknown = step["unknown_enum_value"] == true;
            for (typ, body, skip) in [
                (&step["request_type"], &step["request"], unknown),
                (&step["message_type"], &step["message"], false),
                (
                    &step["expect"]["response_type"],
                    &step["expect"]["response"],
                    false,
                ),
            ] {
                if let (Some(typ), false) = (typ.as_str(), skip) {
                    check_named(typ, body);
                    bodies += 1;
                }
            }
        }
    }
    assert!(bodies > 100, "only {bodies} bodies");
}

fn step_message(id: &str) -> String {
    let vectors = vectors();
    let vector = vectors.iter().find(|v| v["id"] == id).unwrap();
    let steps = vector["steps"].as_array().unwrap();
    let step = steps.iter().find(|s| s["kind"] == "message").unwrap();
    step["message"].to_string()
}

#[test]
fn spans_count_code_points() {
    let msg: NewMessage = from_wire_json(&step_message("span-code-points")).unwrap();
    let span = &msg.custom_emoji_spans[0];
    assert_eq!((span.start, span.end), (4, 10));
    let len = (span.end - span.start) as usize;
    let text = msg.body.chars().skip(span.start as usize).take(len);
    assert_eq!(text.collect::<String>(), ":wave:");
}

#[test]
fn reads_reaction_wake_metadata() {
    let msg: Value = serde_json::from_str(&step_message("reaction-wake")).unwrap();
    let meta: ReactionWakeMetadata = from_wire_json(&msg["metadata"].to_string()).unwrap();
    assert_eq!((meta.reaction_id, meta.target_seq), (90, 7));
    assert_eq!(meta.custom_emoji_id, "cm_wave1");
    let emoji = meta.custom_emoji.unwrap();
    assert_eq!(emoji.kind, CustomMediaKind::Emoji as i32);
}

#[test]
fn old_messages_have_no_custom_emojis() {
    let msg: ChannelMessage = from_wire_json(r#"{"id":1,"seq":1,"body":":wave:"}"#).unwrap();
    assert!(msg.custom_emoji_spans.is_empty() && msg.sticker.is_none());
}
