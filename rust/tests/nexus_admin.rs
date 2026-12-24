//! Bodies of Nexus's admin, config, cluster, node, disk and health endpoints.

use serde_json::{json, Value};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{
    CreateWebhookSubscriptionRequest, DiskStatus, EngineConfig, EvacuateNodeRequest,
    GpuClocksConfig, ImportNexusConfigRequest, ListNexusApiKeysResponse, ModelTierUnit,
    NexusHealth, NexusPolicyRevision, NodePublishSettings, NodeStatus, PeersConfig,
    PreviewScheduleRequest, SetNexusPolicyRequest,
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
    std::fs::read_to_string(format!("{dir}/../samples/nexus/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(
        &sample("list_nexus_api_keys_response"),
        ListNexusApiKeysResponse
    );
    assert_round_trip!(&sample("set_nexus_policy_request"), SetNexusPolicyRequest);
    assert_round_trip!(
        &sample("create_webhook_subscription_request"),
        CreateWebhookSubscriptionRequest
    );
    assert_round_trip!(&sample("nexus_health"), NexusHealth);
    assert_round_trip!(&sample("disk_status"), DiskStatus);
    assert_round_trip!(&sample("evacuate_node_request"), EvacuateNodeRequest);
    assert_round_trip!(&sample("node_status"), NodeStatus);
    assert_round_trip!(&sample("node_publish_settings"), NodePublishSettings);
    assert_round_trip!(&sample("preview_schedule_request"), PreviewScheduleRequest);
    assert_round_trip!(
        &sample("import_nexus_config_request"),
        ImportNexusConfigRequest
    );
}

#[test]
fn empty_values_that_mean_something_stay() {
    assert_round_trip!(r#"{"image_name":"i","health_path":""}"#, EngineConfig);
    assert_round_trip!(
        r#"{"settle_seconds":0,"verify_seconds":0}"#,
        GpuClocksConfig
    );
    assert_round_trip!(
        r#"{"allow_write":false,"accept_workers_from":[],"list":[]}"#,
        PeersConfig
    );
    let unset: PeersConfig = from_wire_json("{}").unwrap();
    assert!(unset.allow_write.is_none() && unset.list.is_none());
}

#[test]
fn reads_todays_bodies() {
    let got: NexusPolicyRevision = from_wire_json(r#"{"revision":3}"#).unwrap();
    assert_eq!(got.revision, 3);
    let got: ModelTierUnit = from_wire_json(r#"{"rel":"r","on_cold":null}"#).unwrap();
    assert!(got.on_cold.is_none());
}
