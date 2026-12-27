//! Agent holds, runner control and Nexus VM holds.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json, to_wire_value};
use workfort_proto::workfort::adjutant::v1::{RunnerControlStatus, RunnerInterrupt, RunnerRelease};
use workfort_proto::workfort::common::v1::agent_attempt::Attempt;
use workfort_proto::workfort::flow::v1::{
    ActiveHoldResponse, CreateHoldRequest, CreateDelegatedHoldRequest, ReleaseDelegatedHoldRequest,
    Hold, HoldConflict, HoldEvent, ReleaseHoldRequest,
};
use workfort_proto::workfort::nexus::v1::{HoldVmRequest, ReleaseVmRequest, VmEvent, VmRef};

/// Reads a sample and checks that it survives a round trip.
fn sample<T>(name: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let path = format!("{}/../samples/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let again: T = from_wire_json(&to_wire_json(&msg).unwrap()).unwrap();
    assert_eq!(again, msg, "{name}");
    // Rust writes timestamps with +00:00 instead of Z (see wire.rs) and
    // Struct numbers as floats.
    let want: serde_json::Value = serde_json::from_str(&raw.replace("Z\"", "+00:00\"")).unwrap();
    assert_eq!(integral(to_wire_value(&msg).unwrap()), want, "{name}");
    msg
}

/// Writes whole floats (Struct numbers) as integers.
fn integral(v: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 => Value::from(f as i64),
            _ => Value::Number(n),
        },
        Value::Array(a) => Value::Array(a.into_iter().map(integral).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, integral(v))).collect()),
        other => other,
    }
}

#[test]
fn flow_holds() {
    let _: CreateHoldRequest = sample("flow/v1/create_hold_request_delegated.json");
    let hold: Hold = sample("flow/v1/hold_paused_unconfirmed.json");
    assert_eq!(hold.generation, 3);
    assert_eq!(hold.state, "paused_unconfirmed");
    assert_eq!(hold.origin, "flow");
    assert!(matches!(
        hold.attempt.and_then(|a| a.attempt),
        Some(Attempt::Worker(_))
    ));
    let released: Hold = sample("flow/v1/hold_released.json");
    assert_eq!(released.origin, "flow");
    let from_nexus: Hold = sample("flow/v1/hold_nexus_origin.json");
    assert_eq!(from_nexus.origin, "nexus");
    assert_eq!(from_nexus.vm.unwrap().vm_hold_generation, Some(8));
    let _: ReleaseHoldRequest = sample("flow/v1/release_hold_request.json");
    let active: ActiveHoldResponse = sample("flow/v1/active_hold_response.json");
    assert_eq!(active.active, Some(true));
    let none: ActiveHoldResponse = sample("flow/v1/active_hold_response_none.json");
    assert_eq!(none.active, Some(false));
    assert!(none.hold.is_none());
    let _: HoldConflict = sample("flow/v1/hold_conflict.json");
    let _: HoldEvent = sample("flow/v1/hold_event_released.json");
}

#[test]
fn delegated_flow_holds() {
    let create: CreateDelegatedHoldRequest = sample("flow/v1/create_delegated_hold_request.json");
    assert_eq!(create.actor.unwrap().actor_issuer, "https://id.example.com");
    let release: ReleaseDelegatedHoldRequest =
        sample("flow/v1/release_delegated_hold_request.json");
    assert_eq!(
        (release.hold_id.as_str(), release.generation),
        ("hld_0a1b2c3d", 3)
    );
    let hold: Hold = sample("flow/v1/hold_released_delegated.json");
    let (held, freed) = (hold.actor.unwrap(), hold.released_by.unwrap());
    assert_eq!(held.subject, freed.subject);
    assert_ne!(held.issuer, freed.issuer);
    // Older records have no issuer.
    let old: Hold = sample("flow/v1/hold_released.json");
    assert_eq!(old.actor.unwrap().issuer, None);
}

#[test]
fn runner_control() {
    let _: RunnerInterrupt = sample("adjutant/v1/runner_interrupt.json");
    let _: RunnerRelease = sample("adjutant/v1/runner_release.json");
    let q: RunnerControlStatus = sample("adjutant/v1/runner_control_status_quiesced.json");
    assert!(matches!(
        q.attempt.and_then(|a| a.attempt),
        Some(Attempt::Agent(_))
    ));
    let r: RunnerControlStatus = sample("adjutant/v1/runner_control_status_refused.json");
    assert_eq!(r.reason, "stale_generation");
}

#[test]
fn nexus_vm_holds() {
    let _: HoldVmRequest = sample("nexus/v1/hold_vm_request.json");
    let _: ReleaseVmRequest = sample("nexus/v1/release_vm_request.json");
    let held: VmEvent = sample("nexus/v1/vm_event_held.json");
    assert_eq!(held.hold.as_ref().unwrap().generation, 7);
    let released: VmEvent = sample("nexus/v1/vm_event_released_stopped.json");
    assert_eq!(released.release_outcome, "stopped");
    let vm: VmRef = sample("nexus/v1/vm_ref_held.json");
    assert!(vm.paused && vm.hold.unwrap().held);
}
