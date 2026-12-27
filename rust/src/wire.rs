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
    use crate::workfort::adjutant::v1::{AgentStateChanged, TurnFinished};
    use crate::workfort::combine::v1::{
        CommitAuthor, CommitInfo, PullRequestEvent, PullRequestInfo, RepoPushed, RepositoryInfo,
        UpstreamEvent, UpstreamEventPage,
    };
    use crate::workfort::common::v1::{
        ActorRef, EventMeta, Notification, ServiceManifest, WebhookEnvelope,
    };
    use crate::workfort::flow::v1::{
        AgentWake, Milestone, MilestoneActivated, MilestoneCompleted, ScheduleFired, WorkItemRef,
        WorkItemTransitioned,
    };
    use crate::workfort::hive::v1::{
        AgentDisabled, AgentProvisioningChanged, MemoryUpdated, ReplacementStatus, RolloutStatus,
    };
    use crate::workfort::nexus::v1::{
        JobArtifactsReady, JobFinished, JobStepFinished, JobSubmitted, VmEvent, WebhookDelivery,
        WebhookSubscription,
    };
    use crate::workfort::pylon::v1::{
        DiscoveryResponse, ServiceConnected, ServiceDisconnected, ServiceList, ThemeUpdated,
    };
    use crate::workfort::sharkfin::v1::{A2uiResponded, HandleChanged, MessagePosted};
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
        assert!(
            first.contains(r#""fields":{"a":{"c":3.0,"d":2.0},"b":1.0}"#),
            "{first}"
        );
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
    fn manifest_commands_path() {
        let set = ServiceManifest {
            name: "flow".into(),
            commands_path: Some("/ui/commands.json".into()),
            ..Default::default()
        };
        assert_eq!(
            to_wire_value(&set).unwrap(),
            json!({"name": "flow", "commands_path": "/ui/commands.json"})
        );
        let raw = to_wire_json(&set).unwrap();
        assert!(!raw.contains("commandsPath"), "{raw}");
        assert_eq!(from_wire_json::<ServiceManifest>(&raw).unwrap(), set);

        let unset = ServiceManifest {
            name: "flow".into(),
            ..Default::default()
        };
        let raw = to_wire_json(&unset).unwrap();
        assert_eq!(raw, r#"{"name":"flow"}"#);
        assert_eq!(from_wire_json::<ServiceManifest>(&raw).unwrap(), unset);

        let camel: ServiceManifest =
            from_wire_json(r#"{"name":"flow","commandsPath":"/v1/commands"}"#).unwrap();
        assert_eq!(camel.commands_path.as_deref(), Some("/v1/commands"));
    }

    #[test]
    fn manifest_notification_sounds() {
        let set = ServiceManifest {
            name: "sharkfin".into(),
            notification_sounds: [
                ("urgent".to_string(), "/ui/sounds/urgent.wav".to_string()),
                ("default".to_string(), "/ui/sounds/default.wav".to_string()),
            ]
            .into_iter()
            .collect(),
            ..Default::default()
        };
        let raw = to_wire_json(&set).unwrap();
        assert_eq!(
            raw,
            r#"{"name":"sharkfin","notification_sounds":{"default":"/ui/sounds/default.wav","urgent":"/ui/sounds/urgent.wav"}}"#
        );
        assert!(!raw.contains("notificationSounds"), "{raw}");
        assert_eq!(from_wire_json::<ServiceManifest>(&raw).unwrap(), set);

        let empty = ServiceManifest {
            name: "sharkfin".into(),
            ..Default::default()
        };
        let raw = to_wire_json(&empty).unwrap();
        assert_eq!(raw, r#"{"name":"sharkfin"}"#);
        assert_eq!(from_wire_json::<ServiceManifest>(&raw).unwrap(), empty);

        let camel: ServiceManifest =
            from_wire_json(r#"{"name":"sharkfin","notificationSounds":{"ping":"/ping.wav"}}"#)
                .unwrap();
        assert_eq!(
            camel.notification_sounds.get("ping").map(String::as_str),
            Some("/ping.wav")
        );
    }

    #[test]
    fn notification_sound() {
        let set = Notification {
            id: "n_1".into(),
            urgency: "active".into(),
            sound: Some("urgent".into()),
            ..Default::default()
        };
        assert_eq!(
            to_wire_value(&set).unwrap(),
            json!({"id": "n_1", "urgency": "active", "sound": "urgent"})
        );
        let raw = to_wire_json(&set).unwrap();
        assert_eq!(from_wire_json::<Notification>(&raw).unwrap(), set);

        let unset = Notification {
            id: "n_1".into(),
            urgency: "passive".into(),
            ..Default::default()
        };
        let raw = to_wire_json(&unset).unwrap();
        assert_eq!(raw, r#"{"id":"n_1","urgency":"passive"}"#);
        assert_eq!(from_wire_json::<Notification>(&raw).unwrap(), unset);
        assert_eq!(
            from_wire_json::<Notification>(r#"{"id":"n_1"}"#)
                .unwrap()
                .sound,
            None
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
                issuer: None,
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
        let at = Utc
            .timestamp_opt(fired_at().timestamp(), 123_000_000)
            .unwrap();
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

    #[test]
    fn combine_upstream_event_round_trip() {
        let wire = json!({
            "meta": {"source": "combine", "subject": "proto", "trace_id": "tr_1"},
            "id": "github:pr:42:merged",
            "seq": "9007199254740993",
            "source": "github",
            "repo": "proto",
            "upstream_repo": "Work-Fort/Proto",
            "type": "pull_request",
            "action": "merged",
            "result": "success",
            "occurred_at": "2026-12-17T08:30:00+00:00",
            "recorded_at": "2026-12-17T08:30:01+00:00",
            "backfill": true,
            "actor": "kaz",
            "commit_sha": "abc123",
            "branch": "feat/combine-v1",
            "target_branch": "master",
            "number": 42,
            "run_id": "18446744073709551615",
            "run_attempt": 2,
            "labels": {"a": "first", "z": "last"},
            "forge_extra": {"draft": false, "node_id": "PR_kw"}
        });
        let msg: UpstreamEvent = from_wire_value(wire.clone()).unwrap();
        assert_eq!(msg.seq, 9_007_199_254_740_993);
        assert_eq!(msg.number, 42);
        assert_eq!(msg.run_attempt, 2);
        assert_eq!(msg.meta.as_ref().map(|m| m.trace_id.as_str()), Some("tr_1"));
        assert_eq!(to_wire_value(&msg).unwrap(), wire);
        let raw = to_wire_json(&msg).unwrap();
        for camel in ["upstreamRepo", "forgeExtra", "runAttempt", "commitSha", "targetBranch"] {
            assert!(!raw.contains(camel), "{raw}");
        }

        let hook =
            to_standard_webhook_json("upstream.pull_request.merged", fired_at(), &msg).unwrap();
        assert!(
            hook.starts_with(
                r#"{"type":"upstream.pull_request.merged","timestamp":"2026-12-17T08:30:00Z","data":{"action":"merged""#
            ),
            "{hook}"
        );
        let decoded: StandardWebhook<UpstreamEvent> = from_standard_webhook(&hook).unwrap();
        assert_eq!(decoded.data, msg);

        let page: UpstreamEventPage = from_wire_json(
            r#"{"events":[{"id":"e1","seq":"7","future":1}],"feed_id":"f","next_after":7,"oldest_seq":"1","latest_seq":"7","has_more":true,"new_field":[1]}"#,
        )
        .unwrap();
        assert_eq!(page.events[0].seq, 7);
        assert_eq!(page.next_after, 7);
        assert_eq!(
            to_wire_value(&page).unwrap(),
            json!({
                "events": [{"id": "e1", "seq": "7"}],
                "feed_id": "f",
                "next_after": "7",
                "oldest_seq": "1",
                "latest_seq": "7",
                "has_more": true
            })
        );
    }

    #[test]
    fn combine_repo_webhooks_round_trip() {
        let sender = ActorRef {
            id: "u_1".into(),
            username: "kaz".into(),
            kind: "user".into(),
            subject: String::new(),
            issuer: None,
        };
        let repository = RepositoryInfo {
            id: "repo_1".into(),
            name: "proto".into(),
            project_name: "workfort".into(),
            default_branch: "master".into(),
            private: true,
            owner: Some(sender.clone()),
            http_url: "https://example.invalid/proto.git".into(),
            upstream: "Work-Fort/Proto".into(),
            created_at: Some(ts(fired_at())),
            ..Default::default()
        };
        let pr = PullRequestEvent {
            meta: Some(EventMeta {
                source: "combine".into(),
                subject: "proto".into(),
                ..Default::default()
            }),
            action: "merged".into(),
            repository: Some(repository.clone()),
            sender: Some(sender.clone()),
            pull_request: Some(PullRequestInfo {
                number: 7,
                title: "feat: x".into(),
                source_branch: "feat/x".into(),
                target_branch: "master".into(),
                status: "merged".into(),
                merge_method: Some("squash".into()),
                merged_by: Some(sender.clone()),
                head_sha: "abc".into(),
                merged_at: Some(ts(fired_at())),
                ..Default::default()
            }),
            forge_extra: Some(object(json!({"ci": "green"}))),
        };
        let raw = to_standard_webhook_json("pull_request.merged", fired_at(), &pr).unwrap();
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let data = &value["data"];
        assert_eq!(data["meta"]["source"], "combine");
        assert_eq!(data["repository"]["default_branch"], "master");
        assert_eq!(
            data["repository"]["http_url"],
            "https://example.invalid/proto.git"
        );
        assert_eq!(data["sender"]["username"], "kaz");
        assert_eq!(data["pull_request"]["number"], 7);
        assert_eq!(data["pull_request"]["source_branch"], "feat/x");
        assert_eq!(data["pull_request"]["merge_method"], "squash");
        assert_eq!(data["forge_extra"], json!({"ci": "green"}));
        let decoded: StandardWebhook<PullRequestEvent> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, "pull_request.merged");
        assert_eq!(decoded.data, pr);

        let push = RepoPushed {
            meta: Some(EventMeta {
                source: "combine".into(),
                ..Default::default()
            }),
            repository: Some(repository),
            sender: Some(sender),
            r#ref: "refs/heads/master".into(),
            before_sha: "000".into(),
            after_sha: "abc".into(),
            commits: vec![CommitInfo {
                sha: "abc".into(),
                title: "feat: x".into(),
                author: Some(CommitAuthor {
                    name: "Kaz".into(),
                    email: "k@example.invalid".into(),
                    date: Some(ts(fired_at())),
                }),
                ..Default::default()
            }],
            forge_extra: Some(object(json!({"forced": false}))),
        };
        let raw = to_standard_webhook_json("repo.pushed", fired_at(), &push).unwrap();
        assert!(raw.contains(r#""before_sha":"000""#), "{raw}");
        assert!(raw.contains(r#""forge_extra":{"forced":false}"#), "{raw}");
        let decoded: StandardWebhook<RepoPushed> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.data, push);

        let unknown: StandardWebhook<RepoPushed> = from_standard_webhook(
            r#"{"type":"repo.pushed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"ref":"refs/heads/main","repository":{"name":"proto","new":true},"commits":[{"sha":"a","future":{}}],"later":[1]}}"#,
        )
        .unwrap();
        assert_eq!(unknown.data.r#ref, "refs/heads/main");
        assert_eq!(unknown.data.repository.unwrap().name, "proto");
        assert_eq!(unknown.data.commits[0].sha, "a");
    }

    fn hive_round_trip<T>(event_type: &str, wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire, "{event_type}");
        let raw = to_standard_webhook_json(event_type, fired_at(), &msg).unwrap();
        let prefix =
            format!(r#"{{"type":"{event_type}","timestamp":"2026-12-17T08:30:00Z","data":{{"#);
        assert!(raw.starts_with(&prefix), "{raw}");
        for camel in [
            "agentId",
            "credentialRef",
            "contextWindow",
            "toolSet",
            "documentKind",
            "replacementId",
            "rolloutId",
            "occurredAt",
        ] {
            assert!(!raw.contains(camel), "{raw}");
        }
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["data"], wire, "{event_type}");
        let decoded: StandardWebhook<T> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, event_type);
        assert_eq!(decoded.data, msg);
        msg
    }

    #[test]
    fn hive_webhooks_round_trip() {
        let actor = json!({"id": "u_1", "username": "kaz", "kind": "user"});
        let disabled: AgentDisabled = hive_round_trip(
            "agent.disabled",
            json!({
                "meta": {"source": "hive", "subject": "agt_1"},
                "agent_id": "agt_1",
                "agent_name": "flow-dev",
                "team_id": "team_1",
                "project": "flow",
                "nexus_vm_id": "vm_1",
                "step": "draining",
                "now": true,
                "actor": actor,
                "reason": "quota",
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "metadata": {"queue": "a"}
            }),
        );
        assert!(disabled.now);
        assert_eq!(disabled.step, "draining");

        let prov: AgentProvisioningChanged = hive_round_trip(
            "agent.provisioning_changed",
            json!({
                "meta": {"source": "hive", "subject": "agt_1"},
                "agent_id": "agt_1",
                "agent_name": "flow-dev",
                "team_id": "team_1",
                "project": "flow",
                "changed_sections": ["profile", "tool_set"],
                "profile_revision": 7,
                "restart_requested_revision": 7,
                "restart_requested": true,
                "profile": {
                    "account": "acct_main",
                    "account_kind": "api",
                    "runtime": "claude",
                    "harness": "acp",
                    "provider": "anthropic",
                    "model": "claude-opus-5-5",
                    "preset": "default",
                    "base_url": "https://example.invalid/v1",
                    "credential_ref": "anthropic-main",
                    "profile_revision": 7,
                    "restart_requested_revision": 7,
                    "context_window": 200000,
                    "max_output_tokens": 64000,
                    "settings": {"temperature": 0.2, "reasoning_effort": "high", "extra_body": {"x": true}}
                },
                "tool_set": {"name": "default", "revision": 3, "env": {"LANG": "C.UTF-8", "TZ": "UTC"}},
                "actor": actor,
                "occurred_at": "2026-12-17T08:30:00+00:00"
            }),
        );
        let profile = prov.profile.as_ref().unwrap();
        assert_eq!(profile.context_window, Some(200_000));
        assert_eq!(profile.max_output_tokens, Some(64_000));
        assert_eq!(profile.credential_ref, "anthropic-main");
        let tool_set = prov.tool_set.as_ref().unwrap();
        assert_eq!(tool_set.revision, 3);
        assert_eq!(tool_set.env.get("TZ").map(String::as_str), Some("UTC"));

        let memory: MemoryUpdated = hive_round_trip(
            "memory.updated",
            json!({
                "meta": {"source": "hive", "subject": "doc_1"},
                "memory": {
                    "id": "doc_1",
                    "scope": "team",
                    "title": "Rules",
                    "owner_id": "team_1",
                    "author_id": "u_1",
                    "updated_by": "u_1",
                    "updated_at": "2026-12-17T08:30:00+00:00"
                },
                "action": "updated",
                "document_kind": "team_memory",
                "actor": actor,
                "occurred_at": "2026-12-17T08:30:00+00:00"
            }),
        );
        assert_eq!(memory.memory.unwrap().owner_id, "team_1");

        let replacement: ReplacementStatus = hive_round_trip(
            "replacement.updated",
            json!({
                "meta": {"source": "hive", "subject": "rpl_1"},
                "replacement_id": "rpl_1",
                "agent_id": "agt_1",
                "agent_name": "flow-dev",
                "team_id": "team_1",
                "nexus_vm_id": "vm_1",
                "target_revision": 7,
                "target_runtime": "claude",
                "state": "rolling_back",
                "prev_image": "img:1",
                "target_image": "img:2",
                "source": "profile",
                "error": "verify failed",
                "actor": actor,
                "drain_started_at": "2026-12-17T08:30:00+00:00",
                "drained_at": "2026-12-17T08:30:01+00:00",
                "created_at": "2026-12-17T08:30:00+00:00",
                "updated_at": "2026-12-17T08:30:02+00:00"
            }),
        );
        assert_eq!(replacement.target_revision, 7);

        let rollout: RolloutStatus = hive_round_trip(
            "rollout.progress",
            json!({
                "meta": {"source": "hive", "subject": "rol_1"},
                "rollout_id": "rol_1",
                "state": "running",
                "account": "acct_main",
                "model": "claude-opus-5-5",
                "scope": "team",
                "team_id": "team_1",
                "actor": actor,
                "confirmed_all_agents": true,
                "switched": 1,
                "total": 2,
                "agents": [
                    {
                        "agent_id": "agt_1",
                        "agent_name": "flow-dev",
                        "team_id": "team_1",
                        "action": "switch",
                        "status": "switched",
                        "from_account": "acct_old",
                        "from_model": "m1",
                        "to_model": "claude-opus-5-5",
                        "replacement_id": "rpl_1",
                        "updated_at": "2026-12-17T08:30:00+00:00"
                    },
                    {"agent_id": "agt_2", "action": "skip", "status": "skipped", "reason": "disabled"}
                ],
                "created_at": "2026-12-17T08:30:00+00:00",
                "updated_at": "2026-12-17T08:30:00+00:00"
            }),
        );
        assert_eq!((rollout.switched, rollout.total), (1, 2));
        assert_eq!(rollout.agents.len(), 2);
    }

    #[test]
    fn hive_tolerates_unknown_fields() {
        let decoded: StandardWebhook<AgentProvisioningChanged> = from_standard_webhook(
            r#"{"type":"agent.provisioning_changed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"agent_id":"agt_1","profile":{"model":"m","profile_revision":2,"future":{}},"tool_set":{"name":"t","env":{"A":"b"}},"prev_env":{"K":"v"},"later":[1]}}"#,
        )
        .unwrap();
        assert_eq!(decoded.data.agent_id, "agt_1");
        let profile = decoded.data.profile.as_ref().unwrap();
        assert_eq!(profile.model, "m");
        assert_eq!(profile.context_window, None);
        assert_eq!(
            to_wire_value(&decoded.data).unwrap(),
            json!({
                "agent_id": "agt_1",
                "profile": {"model": "m", "profile_revision": 2},
                "tool_set": {"name": "t", "env": {"A": "b"}}
            })
        );
    }

    fn sharkfin_round_trip<T>(event_type: &str, wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire, "{event_type}");
        let raw = to_standard_webhook_json(event_type, fired_at(), &msg).unwrap();
        let prefix =
            format!(r#"{{"type":"{event_type}","timestamp":"2026-12-17T08:30:00Z","data":{{"#);
        assert!(raw.starts_with(&prefix), "{raw}");
        for camel in [
            "messageId",
            "channelUuid",
            "sizeBytes",
            "a2uiSurfaces",
            "previousHolder",
            "replySeq",
            "otherText",
            "sentAt",
            "respondedAt",
        ] {
            assert!(!raw.contains(camel), "{raw}");
        }
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["data"], wire, "{event_type}");
        let decoded: StandardWebhook<T> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, event_type);
        assert_eq!(decoded.data, msg);
        msg
    }

    #[test]
    fn sharkfin_webhooks_round_trip() {
        let sender = json!({"id": "u_1", "username": "kaz", "kind": "user", "subject": "sub_1"});
        let surfaces = json!([{"surfaceUpdate": {"surfaceId": "q1"}}]);
        let posted: MessagePosted = sharkfin_round_trip(
            "message.posted",
            json!({
                "meta": {"source": "sharkfin", "subject": "msg_1"},
                "message_id": "msg_1",
                "seq": "9007199254740993",
                "channel": "workfort",
                "channel_uuid": "6f1c7a3e-0b7e-4c0d-9a41-2f7f2d1c9b11",
                "channel_type": "channel",
                "channel_public": true,
                "sender": sender,
                "body": "hello @flow-dev",
                "mentions": ["flow-dev"],
                "mention_identity_ids": ["idn_1"],
                "mentions_explicit": true,
                "thread_id": "msg_0",
                "attachments": [
                    {"id": "att_1", "filename": "a.png", "content_type": "image/png", "size_bytes": "1024", "width": 640, "height": 480},
                    {"id": "att_2", "filename": "b.ogg", "content_type": "audio/ogg", "size_bytes": "2048", "duration_ms": "9007199254740993"}
                ],
                "sent_at": "2026-12-17T08:30:00+00:00",
                "metadata": {"sender_metadata": {"bot": true}},
                "a2ui_surfaces": surfaces,
                "labels": {"source": "cli"}
            }),
        );
        assert_eq!(posted.seq, 9_007_199_254_740_993);
        assert_eq!(posted.thread_id.as_deref(), Some("msg_0"));
        assert_eq!(posted.attachments[0].size_bytes, 1024);
        assert_eq!(posted.attachments[0].width, Some(640));
        assert_eq!(posted.attachments[0].duration_ms, None);
        assert_eq!(
            posted.attachments[1].duration_ms,
            Some(9_007_199_254_740_993)
        );
        assert_eq!(posted.a2ui_surfaces.as_ref().unwrap().values.len(), 1);
        assert_eq!(posted.labels.get("source").map(String::as_str), Some("cli"));

        let handle: HandleChanged = sharkfin_round_trip(
            "handle.changed",
            json!({
                "meta": {"source": "sharkfin", "subject": "sharkfin"},
                "slug": "sharkfin",
                "mode": "exclusive",
                "holder": "sharkfin-lead",
                "previous_holder": "old-lead",
                "changed": true,
                "action": "handed_off",
                "actor": sender,
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "metadata": {"reason": "rotation"}
            }),
        );
        assert!(handle.changed);
        assert_eq!(handle.previous_holder, "old-lead");

        let responded: A2uiResponded = sharkfin_round_trip(
            "a2ui.responded",
            json!({
                "meta": {"source": "sharkfin", "subject": "msg_2"},
                "channel": "workfort",
                "channel_uuid": "6f1c7a3e-0b7e-4c0d-9a41-2f7f2d1c9b11",
                "channel_type": "dm",
                "message_id": "msg_2",
                "seq": "42",
                "responder": sender,
                "choices": ["A"],
                "other_text": "maybe",
                "summary": "A - Ship it",
                "reply_message_id": "msg_3",
                "reply_seq": "43",
                "responded_at": "2026-12-17T08:30:00+00:00",
                "a2ui_surfaces": surfaces,
                "metadata": {"locked": true}
            }),
        );
        assert_eq!(responded.seq, 42);
        assert_eq!(responded.reply_seq, Some(43));
        assert_eq!(responded.other_text.as_deref(), Some("maybe"));
    }

    #[test]
    fn sharkfin_tolerates_unknown_fields() {
        let decoded: StandardWebhook<MessagePosted> = from_standard_webhook(
            r#"{"type":"message.posted","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"message_id":"msg_1","seq":7,"attachments":[{"id":"att_1","size_bytes":"5","signed_url":"https://example.invalid/x"}],"future":{"a":[1]}}}"#,
        )
        .unwrap();
        assert_eq!(decoded.data.message_id, "msg_1");
        assert_eq!(decoded.data.seq, 7);
        assert_eq!(decoded.data.thread_id, None);
        assert_eq!(decoded.data.attachments[0].width, None);
        assert_eq!(
            to_wire_value(&decoded.data).unwrap(),
            json!({
                "message_id": "msg_1",
                "seq": "7",
                "attachments": [{"id": "att_1", "size_bytes": "5"}]
            })
        );
        let answered: StandardWebhook<A2uiResponded> = from_standard_webhook(
            r#"{"type":"a2ui.responded","timestamp":"2026-12-17T08:30:00Z","data":{"messageId":"msg_2","choices":["B"],"extra":true}}"#,
        )
        .unwrap();
        assert_eq!(answered.data.message_id, "msg_2");
        assert_eq!(answered.data.choices, vec!["B".to_string()]);
        assert_eq!(answered.data.other_text, None);
        assert_eq!(answered.data.reply_seq, None);
    }

    const PYLON_CAMELS: [&str; 13] = [
        "serviceId",
        "baseUrl",
        "httpStatus",
        "occurredAt",
        "wsPaths",
        "notificationPath",
        "setupMode",
        "adminOnly",
        "uiHash",
        "commandsPath",
        "notificationSounds",
        "issuerUrl",
        "clientId",
    ];

    fn pylon_entry() -> serde_json::Value {
        json!({
            "name": "flow",
            "label": "Flow",
            "route": "/flow",
            "base_url": "http://flow:8080",
            "ui": true,
            "connected": true,
            "admin_only": true,
            "display": "nav",
            "ws_paths": ["/ws"],
            "notification_path": "/api/notifications",
            "version": "v1.2.3",
            "ui_hash": "abc123",
            "metadata": {"icon": "flow"},
            "commands_path": "/v1/commands",
            "notification_sounds": {"default": "/ui/sounds/default.wav"}
        })
    }

    fn pylon_body_round_trip<T>(wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire);
        let raw = to_wire_json(&msg).unwrap();
        for camel in PYLON_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        assert_eq!(from_wire_json::<T>(&raw).unwrap(), msg);
        msg
    }

    fn pylon_round_trip<T>(event_type: &str, wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire, "{event_type}");
        let raw = to_standard_webhook_json(event_type, fired_at(), &msg).unwrap();
        let prefix =
            format!(r#"{{"type":"{event_type}","timestamp":"2026-12-17T08:30:00Z","data":{{"#);
        assert!(raw.starts_with(&prefix), "{raw}");
        for camel in PYLON_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["data"], wire, "{event_type}");
        let decoded: StandardWebhook<T> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, event_type);
        assert_eq!(decoded.data, msg);
        msg
    }

    #[test]
    fn pylon_bodies_round_trip() {
        let list: ServiceList = pylon_body_round_trip(json!({
            "services": [pylon_entry(), {"name": "hive", "base_url": "http://hive:8080"}]
        }));
        assert_eq!(list.services[0].ui_hash.as_deref(), Some("abc123"));
        assert_eq!(list.services[0].ws_paths, vec!["/ws".to_string()]);
        assert_eq!(
            list.services[0].commands_path.as_deref(),
            Some("/v1/commands")
        );
        assert_eq!(list.services[1].version, None);
        assert_eq!(
            list.services[0]
                .notification_sounds
                .get("default")
                .map(String::as_str),
            Some("/ui/sounds/default.wav")
        );
        assert_eq!(list.services[1].commands_path, None);
        assert!(list.services[1].notification_sounds.is_empty());
        assert_eq!(list.services[1].display, "");
        let discovery: DiscoveryResponse = pylon_body_round_trip(json!({
            "fort": "home",
            "oidc": {"issuer_url": "https://id.example.invalid", "client_id": "scope", "scopes": ["openid", "profile"]}
        }));
        assert_eq!(discovery.fort.as_deref(), Some("home"));
        assert_eq!(discovery.oidc.unwrap().scopes.len(), 2);
    }

    #[test]
    fn pylon_webhooks_round_trip() {
        let actor = json!({"id": "u_1", "username": "kaz", "kind": "user"});
        let connected: ServiceConnected = pylon_round_trip(
            "service.connected",
            json!({
                "meta": {"source": "pylon", "subject": "svc_flow"},
                "service_id": "svc_flow",
                "service": pylon_entry(),
                "http_status": 267,
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "labels": {"fort": "home"},
                "metadata": {"probe_ms": 12.0}
            }),
        );
        assert_eq!(connected.http_status, Some(267));
        assert!(connected.service.unwrap().connected);

        let disconnected: ServiceDisconnected = pylon_round_trip(
            "service.disconnected",
            json!({
                "meta": {"source": "pylon", "subject": "svc_flow"},
                "service_id": "svc_flow",
                "name": "flow",
                "base_url": "http://flow:8080",
                "reason": "http_error",
                "http_status": 502,
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "labels": {"fort": "home"},
                "metadata": {"attempts": 3.0}
            }),
        );
        assert_eq!(disconnected.reason, "http_error");
        assert_eq!(disconnected.http_status, Some(502));

        let updated: ThemeUpdated = pylon_round_trip(
            "theme.updated",
            json!({
                "meta": {"source": "pylon", "subject": "home"},
                "fort": "home",
                "theme": {"theme": "dark", "skin": "void", "knobs": {"accent": "#ff00aa"}},
                "actor": actor,
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "metadata": {"via": "api"}
            }),
        );
        assert!(!updated.cleared);
        assert_eq!(updated.theme.unwrap().theme.as_deref(), Some("dark"));

        let cleared: ThemeUpdated = pylon_round_trip(
            "theme.updated",
            json!({
                "meta": {"source": "pylon", "subject": "home"},
                "fort": "home",
                "cleared": true,
                "actor": actor,
                "occurred_at": "2026-12-17T08:30:00+00:00"
            }),
        );
        assert!(cleared.cleared);
        assert!(cleared.theme.is_none());
    }

    #[test]
    fn pylon_tolerates_unknown_fields() {
        let list: ServiceList = from_wire_json(
            r#"{"services":[{"name":"flow","baseUrl":"http://flow:8080","future":true}],"next":"x"}"#,
        )
        .unwrap();
        assert_eq!(list.services[0].base_url, "http://flow:8080");
        assert_eq!(list.services[0].version, None);
        assert_eq!(list.services[0].notification_path, None);
        assert_eq!(list.services[0].commands_path, None);
        assert!(list.services[0].notification_sounds.is_empty());
        let disc: DiscoveryResponse = from_wire_json(
            r#"{"oidc":{"issuer_url":"https://id.example.invalid","extra":1},"x":[1]}"#,
        )
        .unwrap();
        assert_eq!(disc.fort, None);
        assert_eq!(disc.oidc.unwrap().issuer_url, "https://id.example.invalid");
        let decoded: StandardWebhook<ServiceDisconnected> = from_standard_webhook(
            r#"{"type":"service.disconnected","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"serviceId":"svc_flow","reason":"timeout","future":{"a":[1]}}}"#,
        )
        .unwrap();
        assert_eq!(decoded.data.service_id, "svc_flow");
        assert_eq!(decoded.data.http_status, None);
        assert_eq!(
            to_wire_value(&decoded.data).unwrap(),
            json!({"service_id": "svc_flow", "reason": "timeout"})
        );
        let theme: StandardWebhook<ThemeUpdated> = from_standard_webhook(
            r#"{"type":"theme.updated","timestamp":"2026-12-17T08:30:00Z","data":{"cleared":true,"theme":{"palette":"x"},"extra":true}}"#,
        )
        .unwrap();
        assert!(theme.data.cleared);
        assert_eq!(theme.data.fort, None);
        assert_eq!(theme.data.theme.unwrap().theme, None);
    }

    const NEXUS_CAMELS: [&str; 20] = [
        "jobId",
        "retryOf",
        "stepIndex",
        "exitCode",
        "skipWhen",
        "passWhen",
        "artifactBytes",
        "errorDetail",
        "labelFilter",
        "createdAt",
        "disabledReason",
        "vmId",
        "vmName",
        "nodeId",
        "runsAs",
        "drainDeadline",
        "webhookId",
        "attemptedAt",
        "statusCode",
        "nextRetryAt",
    ];

    fn nexus_links() -> serde_json::Value {
        json!({
            "api": "https://nexus.example.invalid/v1/jobs/job_1",
            "web": "https://nexus.example.invalid/jobs/job_1"
        })
    }

    fn nexus_body_round_trip<T>(wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire);
        let raw = to_wire_json(&msg).unwrap();
        for camel in NEXUS_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        assert_eq!(from_wire_json::<T>(&raw).unwrap(), msg);
        msg
    }

    fn nexus_round_trip<T>(event_type: &str, wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire, "{event_type}");
        let raw = to_standard_webhook_json(event_type, fired_at(), &msg).unwrap();
        let prefix =
            format!(r#"{{"type":"{event_type}","timestamp":"2026-12-17T08:30:00Z","data":{{"#);
        assert!(raw.starts_with(&prefix), "{raw}");
        for camel in NEXUS_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["data"], wire, "{event_type}");
        let decoded: StandardWebhook<T> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, event_type);
        assert_eq!(decoded.data, msg);
        msg
    }

    #[test]
    fn nexus_job_webhooks_round_trip() {
        let submitted: JobSubmitted = nexus_round_trip(
            "job.submitted",
            json!({
                "meta": {"source": "nexus", "subject": "job_1"},
                "job_id": "job_1",
                "owner": "flow",
                "labels": {"repo": "proto"},
                "state": "queued",
                "at": "2026-12-17T08:30:00+00:00",
                "links": nexus_links(),
                "priority": 5,
                "lane": "build",
                "attempt": 2,
                "retry_of": "job_0",
                "metadata": {"trace": "x"}
            }),
        );
        assert_eq!(submitted.lane, "build");
        assert_eq!(submitted.priority, 5);

        let ok: JobStepFinished = nexus_round_trip(
            "job.step_finished",
            json!({
                "meta": {"source": "nexus", "subject": "job_1"},
                "job_id": "job_1",
                "state": "running",
                "at": "2026-12-17T08:30:00+00:00",
                "links": nexus_links(),
                "step": "build",
                "tool": "sh",
                "outcome": "ok",
                "exit_code": 0,
                "skip_when": "false",
                "pass_when": "true",
                "output": {"stdout_tail": "ok", "files": ["a", "b"]}
            }),
        );
        assert_eq!(ok.exit_code, Some(0));
        assert!(ok.output.is_some());

        let skipped: JobStepFinished = nexus_round_trip(
            "job.step_finished",
            json!({
                "meta": {"source": "nexus", "subject": "job_1"},
                "job_id": "job_1",
                "state": "running",
                "step_index": 2,
                "step": "deploy",
                "tool": "sh",
                "outcome": "skipped",
                "skip_when": "true"
            }),
        );
        assert_eq!(skipped.exit_code, None);
        assert!(!to_wire_json(&skipped).unwrap().contains("exit_code"));

        let ready: JobArtifactsReady = nexus_round_trip(
            "job.artifacts_ready",
            json!({
                "meta": {"source": "nexus", "subject": "job_1"},
                "job_id": "job_1",
                "state": "collecting",
                "commit": "0123abcd",
                "artifacts": [
                    {"name": "app.tar", "bytes": "9007199254740992", "sha256": "deadbeef", "url": "https://nexus.example.invalid/a/app.tar"},
                    {"name": "log.txt", "bytes": "1"}
                ],
                "artifact_bytes": "9007199254740993"
            }),
        );
        assert_eq!(ready.artifact_bytes, 9_007_199_254_740_993);
        assert_eq!(ready.artifacts[0].bytes, 9_007_199_254_740_992);

        let finished: JobFinished = nexus_round_trip(
            "job.finished",
            json!({
                "meta": {"source": "nexus", "subject": "job_1"},
                "job_id": "job_1",
                "owner": "flow",
                "state": "failed",
                "at": "2026-12-17T08:30:00+00:00",
                "links": nexus_links(),
                "error": "step test failed",
                "error_detail": "step 0 exited 3"
            }),
        );
        assert_eq!(finished.state, "failed");
        assert_eq!(finished.error_detail, "step 0 exited 3");
    }

    #[test]
    fn nexus_vm_events_round_trip() {
        let exited: VmEvent = nexus_round_trip(
            "vm.exited",
            json!({
                "meta": {"source": "nexus", "subject": "vm_1"},
                "type": "exited",
                "vm_id": "vm_1",
                "vm_name": "worker-1",
                "node_id": "node_1",
                "owner": "adjutant",
                "runs_as": "flow-dev",
                "state": "stopped",
                "exit_code": 0,
                "reason": "exited",
                "timestamp": "2026-12-17T08:30:00+00:00",
                "tags": ["worker"],
                "labels": {"repo": "proto"}
            }),
        );
        assert_eq!(exited.exit_code, Some(0));
        let draining: VmEvent = nexus_round_trip(
            "vm.draining",
            json!({
                "meta": {"source": "nexus", "subject": "vm_1"},
                "type": "draining",
                "vm_id": "vm_1",
                "state": "running",
                "timestamp": "2026-12-17T08:30:00+00:00",
                "drain_deadline": "2026-12-17T08:31:00+00:00",
                "metadata": {"by": "admin"}
            }),
        );
        assert_eq!(draining.exit_code, None);
        assert!(draining.drain_deadline.is_some());
    }

    #[test]
    fn nexus_webhook_admin_round_trip() {
        let sub: WebhookSubscription = nexus_body_round_trip(json!({
            "id": "wh_1",
            "url": "https://hooks.example.invalid/nexus",
            "label_filter": [{"key": "repo", "value": "proto", "has_value": true}, {"key": "ci"}],
            "events": ["job.finished", "vm.exited"],
            "created_at": "2026-12-17T08:30:00+00:00",
            "disabled": true,
            "disabled_reason": "too_many_failures",
            "owner": "flow",
            "metadata": {"team": "flow"}
        }));
        assert!(sub.label_filter[0].has_value);
        assert!(!sub.label_filter[1].has_value);
        let delivery: WebhookDelivery = nexus_body_round_trip(json!({
            "webhook_id": "msg_01JFZ0000000000000000000",
            "type": "job.finished",
            "attempted_at": "2026-12-17T08:30:00+00:00",
            "status_code": 503,
            "error": "service unavailable",
            "next_retry_at": "2026-12-17T08:31:00+00:00",
            "replay": true
        }));
        assert_eq!(delivery.status_code, 503);
        assert_eq!(delivery.webhook_id, "msg_01JFZ0000000000000000000");
    }

    #[test]
    fn nexus_tolerates_unknown_fields() {
        let vm: StandardWebhook<VmEvent> = from_standard_webhook(
            r#"{"type":"vm.stopped","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"type":"stopped","vmId":"vm_1","future":{"a":[1]}}}"#,
        )
        .unwrap();
        assert_eq!(vm.data.vm_id, "vm_1");
        assert_eq!(vm.data.exit_code, None);
        assert_eq!(
            to_wire_value(&vm.data).unwrap(),
            json!({"type": "stopped", "vm_id": "vm_1"})
        );
        let step: StandardWebhook<JobStepFinished> = from_standard_webhook(
            r#"{"type":"job.step_finished","timestamp":"2026-12-17T08:30:00Z","data":{"job_id":"job_1","exit_code":0}}"#,
        )
        .unwrap();
        assert_eq!(step.data.exit_code, Some(0));
        let ready: JobArtifactsReady = from_wire_json(
            r#"{"artifact_bytes":42,"artifacts":[{"name":"a","bytes":"7","extra":true}]}"#,
        )
        .unwrap();
        assert_eq!(ready.artifact_bytes, 42);
        assert_eq!(ready.artifacts[0].bytes, 7);
        let sub: WebhookSubscription = from_wire_json(
            r#"{"id":"wh_1","labelFilter":[{"key":"repo"}],"secret":"write-only","future":1}"#,
        )
        .unwrap();
        assert_eq!(sub.id, "wh_1");
        assert_eq!(sub.label_filter[0].key, "repo");
    }

    const ADJUTANT_CAMELS: [&str; 21] = [
        "agentId",
        "agentName",
        "sessionId",
        "turnId",
        "finishedAt",
        "startedAt",
        "harnessVersion",
        "adjutantVersion",
        "inputTokens",
        "outputTokens",
        "totalTokens",
        "cachedInputTokens",
        "reasoningTokens",
        "previousState",
        "occurredAt",
        "unhealthyReason",
        "unhealthySince",
        "unhealthyDetail",
        "profileRevision",
        "awaitingSignIn",
        "bootError",
    ];

    fn adjutant_round_trip<T>(event_type: &str, wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire, "{event_type}");
        let raw = to_standard_webhook_json(event_type, fired_at(), &msg).unwrap();
        let prefix =
            format!(r#"{{"type":"{event_type}","timestamp":"2026-12-17T08:30:00Z","data":{{"#);
        assert!(raw.starts_with(&prefix), "{raw}");
        for camel in ADJUTANT_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["data"], wire, "{event_type}");
        let decoded: StandardWebhook<T> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, event_type);
        assert_eq!(decoded.data, msg);
        msg
    }

    #[test]
    fn adjutant_turn_finished_round_trip() {
        let ok: TurnFinished = adjutant_round_trip(
            "turn.finished",
            json!({
                "meta": {"source": "adjutant", "subject": "agt_1"},
                "agent_id": "agt_1",
                "agent_name": "adjutant-lead",
                "runtime": "adjutant-acp",
                "harness": "claude-agent-acp",
                "provider": "anthropic",
                "account": "claude-work",
                "model": "claude-opus-5-5",
                "session_id": "ses_1",
                "turn_id": "turn_1",
                "status": "ok",
                "duration": "12.500s",
                "tokens": {
                    "input_tokens": 1200,
                    "output_tokens": 300,
                    "total_tokens": 1500,
                    "cached_input_tokens": 0
                },
                "usage": {"cache_creation": {"ephemeral_5m": 10.0}},
                "finished_at": "2026-12-17T08:30:00+00:00",
                "labels": {"project": "proto"},
                "metadata": {"work_item": "wi_1"},
                "harness_version": "1.2.3",
                "adjutant_version": "0.9.0",
                "started_at": "2026-12-17T08:29:47.500+00:00"
            }),
        );
        let tokens = ok.tokens.as_ref().unwrap();
        assert_eq!(tokens.input_tokens, Some(1200));
        assert_eq!(tokens.cached_input_tokens, Some(0));
        assert_eq!(tokens.reasoning_tokens, None);
        let duration = ok.duration.as_ref().unwrap();
        assert_eq!((duration.seconds, duration.nanos), (12, 500_000_000));
        assert_eq!(
            ok.started_at,
            Some(ts(fired_at() - chrono::Duration::milliseconds(12_500)))
        );
        assert_eq!(
            ok.usage,
            Some(object(json!({"cache_creation": {"ephemeral_5m": 10}})))
        );

        let failed: TurnFinished = adjutant_round_trip(
            "turn.finished",
            json!({
                "meta": {"source": "adjutant", "subject": "agt_1"},
                "agent_name": "adjutant-lead",
                "runtime": "adjutant-openai",
                "harness": "openai",
                "provider": "openai",
                "status": "error",
                "tokens": {},
                "finished_at": "2026-12-17T08:30:00+00:00",
                "error": "provider returned 429"
            }),
        );
        assert_eq!(failed.tokens.as_ref().unwrap().input_tokens, None);
        assert_eq!(failed.duration, None);
        assert_eq!(failed.error, "provider returned 429");
    }

    #[test]
    fn adjutant_agent_state_changed_round_trip() {
        let drain: AgentStateChanged = adjutant_round_trip(
            "agent.state_changed",
            json!({
                "meta": {"source": "adjutant", "subject": "agt_1"},
                "agent_id": "agt_1",
                "agent_name": "adjutant-lead",
                "runtime": "adjutant-acp",
                "previous_state": "running",
                "state": "draining",
                "since": "2026-12-17T08:30:00+00:00",
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "ready": true,
                "unhealthy_reason": "provider_limit",
                "unhealthy_since": "2026-12-17T08:29:00+00:00",
                "unhealthy_detail": "rate limited",
                "profile_revision": 7,
                "awaiting_sign_in": true,
                "labels": {"project": "proto"},
                "metadata": {"by": "admin"},
                "adjutant_version": "0.9.0",
                "reason": "drain_requested"
            }),
        );
        assert_eq!(drain.profile_revision, 7);
        assert!(drain.ready && !drain.healthy && drain.awaiting_sign_in);
        assert_eq!(drain.since, Some(ts(fired_at())));

        let boot: AgentStateChanged = adjutant_round_trip(
            "agent.state_changed",
            json!({
                "meta": {"source": "adjutant", "subject": "agt_1"},
                "agent_name": "adjutant-lead",
                "previous_state": "starting",
                "state": "stopped",
                "occurred_at": "2026-12-17T08:30:00+00:00",
                "unhealthy_reason": "start_failed",
                "boot_error": "profile not found",
                "reason": "boot"
            }),
        );
        assert_eq!(boot.profile_revision, 0);
        assert_eq!(boot.boot_error, "profile not found");
    }

    #[test]
    fn adjutant_tolerates_unknown_fields() {
        let turn: StandardWebhook<TurnFinished> = from_standard_webhook(
            r#"{"type":"turn.finished","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"agentName":"a","duration":"1.5s","tokens":{"input_tokens":0,"outputTokens":"42"},"future":{"a":[1]}}}"#,
        )
        .unwrap();
        assert_eq!(turn.data.agent_name, "a");
        let tokens = turn.data.tokens.unwrap();
        assert_eq!(tokens.input_tokens, Some(0));
        assert_eq!(tokens.output_tokens, Some(42));
        assert_eq!(tokens.total_tokens, None);
        let duration = turn.data.duration.unwrap();
        assert_eq!((duration.seconds, duration.nanos), (1, 500_000_000));
        let state: AgentStateChanged =
            from_wire_json(r#"{"profileRevision":3,"awaitingSignIn":true,"state":"running"}"#)
                .unwrap();
        assert_eq!(state.profile_revision, 3);
        assert!(state.awaiting_sign_in);
    }

    const FLOW_MILESTONE_CAMELS: [&str; 13] = [
        "milestoneId",
        "scopeType",
        "scopeId",
        "targetDate",
        "completedAt",
        "createdAt",
        "updatedAt",
        "occurredAt",
        "carryOverMilestoneId",
        "carriedCount",
        "promotedMilestoneId",
        "instanceId",
        "currentStepId",
    ];

    fn flow_body_round_trip<T>(wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = from_wire_value(wire.clone()).unwrap();
        assert_eq!(to_wire_value(&msg).unwrap(), wire);
        let raw = to_wire_json(&msg).unwrap();
        for camel in FLOW_MILESTONE_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        assert_eq!(from_wire_json::<T>(&raw).unwrap(), msg);
        msg
    }

    fn flow_milestone_round_trip<T>(event_type: &str, wire: serde_json::Value) -> T
    where
        T: serde::Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
    {
        let msg: T = flow_body_round_trip(wire.clone());
        let raw = to_standard_webhook_json(event_type, fired_at(), &msg).unwrap();
        let prefix =
            format!(r#"{{"type":"{event_type}","timestamp":"2026-12-17T08:30:00Z","data":{{"#);
        assert!(raw.starts_with(&prefix), "{raw}");
        for camel in FLOW_MILESTONE_CAMELS {
            assert!(!raw.contains(camel), "{raw}");
        }
        let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["data"], wire, "{event_type}");
        let decoded: StandardWebhook<T> = from_standard_webhook(&raw).unwrap();
        assert_eq!(decoded.event_type, event_type);
        assert_eq!(decoded.data, msg);
        msg
    }

    #[test]
    fn flow_milestone_bodies_round_trip() {
        let planned: WorkItemRef = flow_body_round_trip(json!({
            "id": "wi_1",
            "instance_id": "ins_1",
            "project_id": "prj_1",
            "title": "t",
            "current_step_id": "stp_a",
            "priority": "high",
            "milestone_id": "ms_1",
            "bucket": "backlog",
            "rank": "9007199254740993"
        }));
        assert_eq!(planned.rank, 9_007_199_254_740_993);
        let bare: WorkItemRef = flow_body_round_trip(json!({"id": "wi_2"}));
        assert_eq!(
            (bare.milestone_id.as_str(), bare.bucket.as_str(), bare.rank),
            ("", "", 0)
        );

        let active: Milestone = flow_body_round_trip(json!({
            "id": "ms_1",
            "key": "m1",
            "name": "Milestone 1",
            "description": "first",
            "scope_type": "project",
            "scope_id": "prj_1",
            "status": "active",
            "position": 1,
            "target_date": "2026-12-18T08:30:00+00:00",
            "created_at": "2026-12-17T07:30:00+00:00",
            "updated_at": "2026-12-17T08:30:00+00:00"
        }));
        assert_eq!(active.position, 1);
        assert_eq!(active.updated_at, Some(ts(fired_at())));
        let done: Milestone = flow_body_round_trip(json!({
            "id": "ms_0",
            "key": "m0",
            "name": "Milestone 0",
            "scope_type": "org",
            "scope_id": "default",
            "status": "completed",
            "completed_at": "2026-12-17T08:30:00+00:00"
        }));
        assert_eq!(done.completed_at, Some(ts(fired_at())));
        assert_eq!(done.target_date, None);
    }

    #[test]
    fn flow_milestone_webhooks_round_trip() {
        let activated: MilestoneActivated = flow_milestone_round_trip(
            "milestone.activated",
            json!({
                "meta": {"source": "flow", "subject": "ms_1"},
                "milestone_id": "ms_1",
                "key": "m1",
                "scope_type": "team",
                "scope_id": "tm_1",
                "position": 1,
                "actor": {"id": "u_1", "username": "kaz", "kind": "user"},
                "occurred_at": "2026-12-17T08:30:00+00:00"
            }),
        );
        assert_eq!(activated.position, 1);
        let completed: MilestoneCompleted = flow_milestone_round_trip(
            "milestone.completed",
            json!({
                "meta": {"source": "flow", "subject": "ms_1"},
                "milestone_id": "ms_1",
                "key": "m1",
                "scope_type": "project",
                "scope_id": "prj_1",
                "carry_over_milestone_id": "ms_2",
                "carried_count": 3,
                "promoted_milestone_id": "ms_2",
                "actor": {"id": "u_1", "username": "kaz", "kind": "user"},
                "occurred_at": "2026-12-17T08:30:00+00:00"
            }),
        );
        assert_eq!(completed.carried_count, 3);
        assert_eq!(completed.occurred_at, Some(ts(fired_at())));
    }

    #[test]
    fn flow_milestone_tolerates_unknown_fields() {
        let loose: WorkItemRef =
            from_wire_json(r#"{"milestoneId":"ms_1","bucket":"icebox","rank":5,"future":[1]}"#)
                .unwrap();
        assert_eq!(loose.milestone_id, "ms_1");
        assert_eq!(loose.bucket, "icebox");
        assert_eq!(loose.rank, 5);
        let done: StandardWebhook<MilestoneCompleted> = from_standard_webhook(
            r#"{"type":"milestone.completed","timestamp":"2026-12-17T08:30:00Z","x":1,"data":{"carryOverMilestoneId":"ms_2","carriedCount":"4","future":true}}"#,
        )
        .unwrap();
        assert_eq!(done.data.carry_over_milestone_id, "ms_2");
        assert_eq!(done.data.carried_count, 4);
    }
    fn policy_sample<T>(name: &str) -> (T, serde_json::Value)
    where
        T: serde::de::DeserializeOwned + serde::Serialize + PartialEq + std::fmt::Debug,
    {
        // Timestamps come back with +00:00 instead of Z, so compare decoded
        // messages, and the JSON with Z written as +00:00.
        let path = format!("{}/../samples/policy/v1/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(&path).unwrap();
        let msg: T = from_wire_json(&raw).unwrap();
        let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let out = to_wire_json(&msg).unwrap();
        let back: T = from_wire_json(&out).unwrap();
        assert_eq!(back, msg, "{name} does not round-trip");
        let strip = |raw: &str| raw.replace("Z\"", "+00:00\"");
        let got: serde_json::Value = serde_json::from_str(&out).unwrap();
        let want_norm: serde_json::Value = serde_json::from_str(&strip(&raw)).unwrap();
        assert_eq!(got, want_norm, "{name} JSON differs");
        (msg, want)
    }

    #[test]
    fn policy_samples_round_trip() {
        use crate::workfort::policy::v1::{
            policy_draft, EvalPolicyResponse, GetPolicyResponse, ListBundlesResponse,
            ListCapabilitiesResponse, ListPolicyRevisionsResponse, ReplacePolicyRequest,
            ReplacePolicyResponse, ValidatePolicyResponse,
        };
        let (caps, _) = policy_sample::<ListCapabilitiesResponse>("capabilities.json");
        assert_eq!(caps.service, "combine");
        assert!(caps
            .capabilities
            .iter()
            .any(|c| c.privileged && c.scope_keys.is_empty()));
        let (got, _) = policy_sample::<GetPolicyResponse>("get_policy_response.json");
        assert!(got.can_replace);
        let snap = got.snapshot.unwrap();
        assert_eq!(snap.revision.unwrap().revision, 42);
        assert!(snap.hujson.contains("// Leads"));
        let (req, _) = policy_sample::<ReplacePolicyRequest>("replace_policy_request.json");
        assert_eq!(req.base_revision, Some(41));
        assert!(matches!(
            req.draft.unwrap().source,
            Some(policy_draft::Source::Policy(_))
        ));
        let (rejected, _) =
            policy_sample::<ReplacePolicyResponse>("replace_policy_response_rejected.json");
        assert!(!rejected.saved && !rejected.report.unwrap().valid);
        let (eval, _) = policy_sample::<EvalPolicyResponse>("eval_response.json");
        assert_eq!(eval.revision, Some(42));
        assert_eq!(eval.decisions[0].sources.len(), 2);
        let (revs, _) =
            policy_sample::<ListPolicyRevisionsResponse>("list_policy_revisions_response.json");
        assert_eq!(revs.revisions[1].rolled_back_from, Some(39));
        let (bundles, _) = policy_sample::<ListBundlesResponse>("list_bundles_response.json");
        assert_eq!(bundles.max_age.unwrap().seconds, 900);
        assert_eq!(bundles.assignments[0].scope["repo"], "flow*");
        assert_eq!(
            bundles.assignments[1].principals,
            ["kaz", "workfort-lead"]
        );
        let (nexus, _) =
            policy_sample::<GetPolicyResponse>("get_policy_response_service_settings.json");
        assert!(!nexus.can_replace);
        let settings = nexus.snapshot.unwrap().policy.unwrap().service_settings;
        assert!(settings.unwrap().fields.contains_key("limits"));
        let (checked, _) = policy_sample::<ValidatePolicyResponse>(
            "validate_policy_response_comments_dropped.json",
        );
        assert_eq!(checked.report.unwrap().comments_dropped, 3);
        let (who, _) = policy_sample::<EvalPolicyResponse>("eval_response_who_may.json");
        assert_eq!(who.decisions[0].principal, "team:flow");
        assert_eq!(
            who.decisions[0].sources[0].matched_principal,
            "team:flow"
        );
        let (one, _) = policy_sample::<EvalPolicyResponse>("eval_response_team_unknown.json");
        assert!(!one.decisions[0].allowed && one.decisions[0].sources.is_empty());
        assert_eq!(one.decisions[0].denied_reason, "team_membership_unknown");
    }

    #[test]
    fn capability_base_paths_round_trip() {
        use crate::workfort::{common::v1::ServiceManifest, pylon::v1::ServiceEntry};
        let raw = r#"{"capabilities":["workfort.policy.v1"],"capability_base_paths":{"workfort.policy.v1":"/v1/policy/shared"},"name":"flow"}"#;
        let m: ServiceManifest = from_wire_json(raw).unwrap();
        assert_eq!(
            m.capability_base_paths["workfort.policy.v1"],
            "/v1/policy/shared"
        );
        assert_eq!(to_wire_json(&m).unwrap(), raw);
        let e: ServiceEntry = from_wire_json(raw).unwrap();
        assert_eq!(to_wire_json(&e).unwrap(), raw);
    }
}
