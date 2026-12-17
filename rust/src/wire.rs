//! Deterministic `snake_case` ProtoJSON wire helpers and Standard Webhooks
//! envelope helpers.
//!
//! The generated serde impls (`protoc-gen-prost-serde` with
//! `preserve_proto_field_names` and `ignore_unknown_fields`) emit proto field
//! names, accept both `snake_case` and `lowerCamelCase` on input, and ignore
//! unknown fields.
//!
//! Output is deterministic: object keys are sorted (prost maps and
//! `google.protobuf.Struct` are `HashMap`s, so field order is canonicalised
//! rather than left to hash order). Go and TypeScript emit keys in field
//! number order instead; JSON key order carries no meaning on the wire.
//!
//! `google.protobuf.Timestamp` fields inside messages are written by
//! `pbjson-types` with a `+00:00` offset rather than `Z`. Both are valid
//! RFC 3339 and are accepted by the Go and TypeScript decoders. The Standard
//! Webhooks envelope `timestamp` always uses `Z`.

use chrono::{DateTime, FixedOffset, SecondsFormat, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Standard Webhooks `webhook-id` header name.
pub const HEADER_WEBHOOK_ID: &str = "webhook-id";
/// Standard Webhooks `webhook-timestamp` header name.
pub const HEADER_WEBHOOK_TIMESTAMP: &str = "webhook-timestamp";
/// Standard Webhooks `webhook-signature` header name.
pub const HEADER_WEBHOOK_SIGNATURE: &str = "webhook-signature";

/// Errors from the wire helpers.
#[derive(Debug)]
pub enum Error {
    /// JSON encoding or decoding failed.
    Json(serde_json::Error),
    /// The Standard Webhooks body is malformed.
    Envelope(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Json(e) => write!(f, "wire: {e}"),
            Error::Envelope(msg) => write!(f, "wire: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Json(e) => Some(e),
            Error::Envelope(_) => None,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}

/// Result alias for the wire helpers.
pub type Result<T> = std::result::Result<T, Error>;

/// Encode a message as compact `snake_case` ProtoJSON with sorted keys.
pub fn to_wire_json<T: Serialize>(message: &T) -> Result<String> {
    Ok(serde_json::to_string(&to_wire_value(message)?)?)
}

/// Encode a message as a `snake_case` ProtoJSON value with sorted keys.
pub fn to_wire_value<T: Serialize>(message: &T) -> Result<serde_json::Value> {
    let mut value = serde_json::to_value(message)?;
    value.sort_all_objects();
    Ok(value)
}

/// Decode ProtoJSON (either spelling of field names, unknown fields ignored).
pub fn from_wire_json<T: DeserializeOwned>(json: &str) -> Result<T> {
    Ok(serde_json::from_str(json)?)
}

/// Decode a ProtoJSON value (either spelling, unknown fields ignored).
pub fn from_wire_value<T: DeserializeOwned>(value: serde_json::Value) -> Result<T> {
    Ok(serde_json::from_value(value)?)
}

/// A Standard Webhooks body: `{"type", "timestamp", "data"}`.
///
/// Field order matches the wire order. Unknown envelope keys are ignored on
/// decode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StandardWebhook<T = serde_json::Value> {
    /// Open, dotted event type (for example `schedule.fired`).
    #[serde(rename = "type")]
    pub event_type: String,
    /// RFC 3339 timestamp, formatted like a ProtoJSON `Timestamp`.
    pub timestamp: String,
    /// The event payload.
    pub data: T,
}

impl<T> StandardWebhook<T> {
    /// Parse the envelope timestamp.
    pub fn timestamp(&self) -> Result<DateTime<Utc>> {
        parse_timestamp(&self.timestamp)
    }
}

/// Format a time as a ProtoJSON `Timestamp` (UTC, `Z`, 0/3/6/9 fractional
/// digits).
pub fn format_timestamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

fn parse_timestamp(raw: &str) -> Result<DateTime<Utc>> {
    DateTime::<FixedOffset>::parse_from_rfc3339(raw)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| Error::Envelope(format!("standard webhook timestamp {raw:?}: {e}")))
}

/// Build a Standard Webhooks body with `message` as its `data`.
pub fn to_standard_webhook<T: Serialize>(
    event_type: &str,
    at: DateTime<Utc>,
    message: &T,
) -> Result<StandardWebhook> {
    if event_type.is_empty() {
        return Err(Error::Envelope("standard webhook type is empty".into()));
    }
    Ok(StandardWebhook {
        event_type: event_type.to_owned(),
        timestamp: format_timestamp(at),
        data: to_wire_value(message)?,
    })
}

/// Build a Standard Webhooks body and serialise it as compact JSON.
pub fn to_standard_webhook_json<T: Serialize>(
    event_type: &str,
    at: DateTime<Utc>,
    message: &T,
) -> Result<String> {
    // Serialise the envelope struct directly to keep the wire order
    // type, timestamp, data; `data` is already canonicalised.
    Ok(serde_json::to_string(&to_standard_webhook(
        event_type, at, message,
    )?)?)
}

/// Decode a Standard Webhooks body without decoding its data, for routing
/// on the event type before choosing a message type.
pub fn peek_standard_webhook(raw: &str) -> Result<StandardWebhook> {
    let env: StandardWebhook<Option<serde_json::Value>> = serde_json::from_str(raw)?;
    if env.event_type.is_empty() {
        return Err(Error::Envelope("standard webhook has no type".into()));
    }
    parse_timestamp(&env.timestamp)?;
    match env.data {
        Some(data) if !data.is_null() => Ok(StandardWebhook {
            event_type: env.event_type,
            timestamp: env.timestamp,
            data,
        }),
        _ => Err(Error::Envelope("standard webhook has no data".into())),
    }
}

/// Decode a Standard Webhooks body, decoding its data as `T`.
pub fn from_standard_webhook<T: DeserializeOwned>(raw: &str) -> Result<StandardWebhook<T>> {
    let env = peek_standard_webhook(raw)?;
    Ok(StandardWebhook {
        data: from_wire_value(env.data)?,
        event_type: env.event_type,
        timestamp: env.timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workfort::common::v1::{ActorRef, EventMeta, ServiceManifest, WebhookEnvelope};
    use crate::workfort::flow::v1::{AgentWake, ScheduleFired, WorkItemTransitioned};
    use chrono::TimeZone;
    use serde_json::json;

    fn fired_at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 17, 8, 30, 0).unwrap()
    }

    fn ts(at: DateTime<Utc>) -> pbjson_types::Timestamp {
        pbjson_types::Timestamp {
            seconds: at.timestamp(),
            nanos: at.timestamp_subsec_nanos() as i32,
        }
    }

    fn object(v: serde_json::Value) -> pbjson_types::Struct {
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn emits_snake_case() {
        let msg = ScheduleFired {
            meta: Some(EventMeta {
                source: "flow".into(),
                subject: "sch_1".into(),
                trace_id: "tr_1".into(),
                metadata: None,
            }),
            schedule_id: "sch_1".into(),
            agent_id: "agt_1".into(),
            project_id: "prj_1".into(),
            fired_at: Some(ts(fired_at())),
            attempt: 2,
            ..Default::default()
        };
        assert_eq!(
            to_wire_json(&msg).unwrap(),
            r#"{"agent_id":"agt_1","attempt":2,"fired_at":"2026-12-17T08:30:00+00:00","meta":{"source":"flow","subject":"sch_1","trace_id":"tr_1"},"project_id":"prj_1","schedule_id":"sch_1"}"#
        );
    }

    #[test]
    fn accepts_both_spellings_and_ignores_unknown() {
        let snake: ScheduleFired = from_wire_json(
            r#"{"schedule_id":"sch_1","agent_id":"agt_1","brand_new":{"x":1},"attempt":3}"#,
        )
        .unwrap();
        let camel: ScheduleFired = from_wire_json(
            r#"{"scheduleId":"sch_1","agentId":"agt_1","brandNew":[1],"attempt":3}"#,
        )
        .unwrap();
        assert_eq!(snake, camel);
        assert_eq!(snake.schedule_id, "sch_1");
        assert_eq!(snake.agent_id, "agt_1");
        assert_eq!(snake.attempt, 3);
    }

    #[test]
    fn output_is_deterministic() {
        let labels: std::collections::HashMap<String, String> = (0..32)
            .map(|i| (format!("k{i:02}"), i.to_string()))
            .collect();
        let msg = WorkItemTransitioned {
            labels,
            fields: Some(object(json!({"b": 1.0, "a": {"d": 2.0, "c": 3.0}}))),
            ..Default::default()
        };
        let first = to_wire_json(&msg).unwrap();
        assert!(first.contains(r#""fields":{"a":{"c":3.0,"d":2.0},"b":1.0}"#), "{first}");
        for _ in 0..20 {
            let copy: WorkItemTransitioned = from_wire_json(&first).unwrap();
            assert_eq!(to_wire_json(&copy).unwrap(), first);
        }
    }

    #[test]
    fn optional_fields() {
        let manifest = ServiceManifest {
            name: "sharkfin".into(),
            status: Some("ok".into()),
            ws_paths: vec!["/ws".into()],
            ..Default::default()
        };
        assert_eq!(
            to_wire_value(&manifest).unwrap(),
            json!({"name": "sharkfin", "ws_paths": ["/ws"], "status": "ok"})
        );
    }

    #[test]
    fn struct_list_value_and_map_round_trip() {
        let wire = json!({
            "work_item_id": "wi_1",
            "from_step_id": "stp_a",
            "to_step_id": "stp_b",
            "transition_id": "trn_1",
            "actor": {"id": "u_1", "username": "kaz", "kind": "user"},
            "occurred_at": "2026-12-17T08:30:00+00:00",
            "labels": {"a": "first", "z": "last"},
            "fields": {"combine_branch": "feat/x", "nested": {"ok": true}},
            "hook_config": {"bot": "sdlc"},
            "payload": {"count": 3.0, "tags": ["x", "y"]},
            "attachments": ["a.png", {"name": "b.txt", "size": 12.0}]
        });
        let msg: WorkItemTransitioned = from_wire_value(wire.clone()).unwrap();
        assert_eq!(
            msg.actor,
            Some(ActorRef {
                id: "u_1".into(),
                username: "kaz".into(),
                kind: "user".into(),
                subject: String::new(),
            })
        );
        assert_eq!(msg.labels.get("z").map(String::as_str), Some("last"));
        assert_eq!(msg.attachments.as_ref().map(|l| l.values.len()), Some(2));
        assert_eq!(to_wire_value(&msg).unwrap(), wire);
        let again: WorkItemTransitioned = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
        assert_eq!(again, msg);
    }

    #[test]
    fn standard_webhook_round_trip() {
        let at = Utc.timestamp_opt(fired_at().timestamp(), 123_000_000).unwrap();
        let payload = AgentWake {
            meta: Some(EventMeta {
                source: "flow".into(),
                metadata: Some(object(json!({"k": "v"}))),
                ..Default::default()
            }),
            wake_id: "wk_1".into(),
            agent_id: "agt_1".into(),
            reason: "schedule".into(),
            labels: [("team".to_string(), "flow".to_string())].into(),
            context: Some(object(json!({"why": "heartbeat"}))),
            ..Default::default()
        };
        let raw = to_standard_webhook_json("agent.wake", at, &payload).unwrap();
        assert!(
            raw.starts_with(
                r#"{"type":"agent.wake","timestamp":"2026-12-17T08:30:00.123Z","data":{"agent_id":"agt_1","context":{"why":"heartbeat"},"labels":{"team":"flow"},"meta":{"#
            ),
            "{raw}"
        );

        let generic: WebhookEnvelope = from_wire_json(&raw).unwrap();
        assert_eq!(generic.r#type, "agent.wake");
        assert!(generic.data.unwrap().fields.contains_key("wake_id"));

        let peeked = peek_standard_webhook(&raw).unwrap();
        assert_eq!(peeked.event_type, "agent.wake");
        assert_eq!(peeked.timestamp().unwrap(), at);

        let decoded: StandardWebhook<AgentWake> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, "agent.wake");
        assert_eq!(decoded.timestamp().unwrap(), at);
        assert_eq!(decoded.data, payload);
    }

    #[test]
    fn standard_webhook_accepts_offsets_and_unknown_fields() {
        let decoded: StandardWebhook<ScheduleFired> = from_standard_webhook(
            r#"{"type":"schedule.fired","timestamp":"2026-12-17T09:30:00+01:00","extra":1,"data":{"schedule_id":"s","future":[1,2]}}"#,
        )
        .unwrap();
        assert_eq!(decoded.event_type, "schedule.fired");
        assert_eq!(decoded.timestamp().unwrap(), fired_at());
        assert_eq!(decoded.data.schedule_id, "s");
    }

    #[test]
    fn standard_webhook_errors() {
        assert!(to_standard_webhook("", fired_at(), &AgentWake::default()).is_err());
        for bad in [
            "not json",
            r#"{"timestamp":"2026-12-17T08:30:00Z","data":{}}"#,
            r#"{"type":"","timestamp":"2026-12-17T08:30:00Z","data":{}}"#,
            r#"{"type":"x","timestamp":"yesterday","data":{}}"#,
            r#"{"type":"x","timestamp":"2026-12-17T08:30:00Z"}"#,
        ] {
            assert!(from_standard_webhook::<AgentWake>(bad).is_err(), "{bad}");
        }
    }
}
