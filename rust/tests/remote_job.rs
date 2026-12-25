//! Fixed jobs of another machine: the signed statement that switches one off,
//! the socket messages that sign it, the state of a job, and recent runs.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::scope::v1::{
    FixedJobRun, FixedJobState, RemoteJobDisableStatement, SudoApprovalSignJobOffFrame,
    SudoApprovalSignedFrame,
};

/// Reads a sample and checks that it is written back unchanged.
fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/scope/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    // Rust writes UTC timestamps as "+00:00", the samples as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    let got: serde_json::Value = serde_json::from_str(&got).unwrap();
    assert_eq!(got, want, "{name}");
    msg
}

#[test]
fn sign_job_off_and_signed() {
    let sign: SudoApprovalSignJobOffFrame = sample("sudo_approval_sign_job_off.json");
    let signed: SudoApprovalSignedFrame = sample("sudo_approval_signed_job_off.json");
    assert_eq!(sign.r#type, "sign_job_off");
    assert_eq!(signed.r#type, "signed");
    assert_eq!(signed.id, sign.nonce);

    let raw = std::str::from_utf8(&signed.statement).unwrap();
    let statement: RemoteJobDisableStatement = from_wire_json(raw).unwrap();
    assert_eq!(statement, sample("remote_job_disable_statement.json"));
    assert_eq!(statement.version, 1);
    assert_eq!(statement.purpose, "workfort-remote-job-disable");
    assert_eq!(
        (&statement.machine_id, &statement.job_name, &statement.nonce),
        (&sign.machine_id, &sign.job_name, &sign.nonce)
    );
}

#[test]
fn states() {
    let on: FixedJobState = sample("fixed_job_state_on.json");
    let off: FixedJobState = sample("fixed_job_state_off.json");
    assert!(on.enabled && !off.enabled);
    assert_eq!(
        (&on.machine_id, &on.job_name, &on.description),
        (&off.machine_id, &off.job_name, &off.description)
    );
    assert!(!on.description.is_empty());
    assert!(on.updated_at.unwrap().seconds < off.updated_at.unwrap().seconds);

    let statement: RemoteJobDisableStatement = sample("remote_job_disable_statement.json");
    assert_eq!(statement.nonce, on.nonce);
    assert_ne!(statement.nonce, off.nonce);
}

#[test]
fn runs() {
    let run: FixedJobRun = sample("fixed_job_run.json");
    assert_eq!((run.result.as_str(), run.exit_code), ("completed", Some(0)));
    let names: Vec<_> = run.inputs.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["service", "digest"]);

    let running: FixedJobRun = sample("fixed_job_run_running.json");
    assert!(running.started_at.is_some() && running.finished_at.is_none());
    assert_eq!((running.result.as_str(), running.exit_code), ("", None));
    assert_eq!(running.id, run.id);

    let timed_out: FixedJobRun = sample("fixed_job_run_timed_out.json");
    assert_eq!(
        (timed_out.result.as_str(), timed_out.exit_code),
        ("timed_out", None)
    );
    assert!(timed_out.inputs.is_empty());
    assert_ne!(timed_out.id, run.id);

    let unknown: FixedJobRun = sample("fixed_job_run_unknown.json");
    assert!(unknown.finished_at.is_none());
    assert_eq!(
        (unknown.result.as_str(), unknown.exit_code),
        ("unknown", None)
    );
}
