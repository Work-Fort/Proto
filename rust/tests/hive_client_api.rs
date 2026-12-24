//! Bodies of Hive's agent, team, project and task endpoints that only its web
//! UI and CLI call.

use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::hive::v1::{
    AgentProfile, ListAgentReplacementsResponse, ProjectRecord, PutProfileRequest,
    ReportAppliedProfileRequest, SwitchAgentRequest, TaskRecord, TeamRecord, UpdateAgentRequest,
};

macro_rules! round_trip {
    ($name:literal, $ty:ty) => {{
        let path = format!(
            "{}/../samples/hive/v1/{}.json",
            env!("CARGO_MANIFEST_DIR"),
            $name
        );
        let raw = std::fs::read_to_string(path).unwrap();
        let msg: $ty = from_wire_json(&raw).unwrap();
        // Rust writes UTC timestamps as "+00:00", the samples as "Z".
        let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
        let got: Value = serde_json::from_str(&got).unwrap();
        assert_eq!(got, serde_json::from_str::<Value>(&raw).unwrap(), $name);
    }};
}

#[test]
fn samples_round_trip() {
    round_trip!("update_agent_request", UpdateAgentRequest);
    round_trip!(
        "list_agent_replacements_response",
        ListAgentReplacementsResponse
    );
    round_trip!("agent_profile", AgentProfile);
    round_trip!("put_profile_request", PutProfileRequest);
    round_trip!(
        "report_applied_profile_request",
        ReportAppliedProfileRequest
    );
    round_trip!("team_record", TeamRecord);
    round_trip!("project_record", ProjectRecord);
    round_trip!("task_record", TaskRecord);
}

#[test]
fn reads_todays_go_field_names() {
    let team: TeamRecord =
        from_wire_json(r#"{"ID":"tm_1","SharkfinHandle":"sample","roles_locked":true}"#).unwrap();
    assert_eq!(
        (team.id.as_str(), team.sharkfin_handle.as_str()),
        ("tm_1", "sample")
    );
    assert!(team.roles_locked);
}

#[test]
fn tells_missing_enabled_from_false() {
    let missing: SwitchAgentRequest = from_wire_json("{}").unwrap();
    assert_eq!(missing.enabled, None);
    let off: SwitchAgentRequest = from_wire_json(r#"{"enabled":false}"#).unwrap();
    assert_eq!(off.enabled, Some(false));
}
