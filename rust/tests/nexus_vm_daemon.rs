//! Bodies of the Nexus VM daemon's endpoints.

use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{
    DriveSnapshot, ImageTask, ReplaceVmEnvRequest, ReplaceVmSharesRequest, ReplaceVmTagsRequest,
    SetDrivePinHotRequest, SetVmResourcesRequest, UpdateDriveSnapshotScheduleRequest,
    VirtualNetwork,
};

macro_rules! assert_round_trip {
    ($raw:expr, $ty:ty) => {{
        let raw: &str = $raw;
        let msg: $ty = from_wire_json(raw).unwrap();
        let got: Value = serde_json::from_str(&to_wire_json(&msg).unwrap()).unwrap();
        assert_eq!(got, serde_json::from_str::<Value>(raw).unwrap());
    }};
}

fn sample(name: &str) -> String {
    let dir = env!("CARGO_MANIFEST_DIR");
    std::fs::read_to_string(format!("{dir}/../samples/nexus/v1/{name}.json")).unwrap()
}

#[test]
fn samples_round_trip() {
    assert_round_trip!(&sample("replace_vm_env_request"), ReplaceVmEnvRequest);
    assert_round_trip!(&sample("set_vm_resources_request"), SetVmResourcesRequest);
    assert_round_trip!(&sample("drive_snapshot"), DriveSnapshot);
    assert_round_trip!(
        &sample("update_drive_snapshot_schedule_request"),
        UpdateDriveSnapshotScheduleRequest
    );
    assert_round_trip!(&sample("virtual_network"), VirtualNetwork);
    assert_round_trip!(&sample("image_task"), ImageTask);
}

#[test]
fn empty_values_that_mean_something_stay() {
    assert_round_trip!(r#"{"tags":[]}"#, ReplaceVmTagsRequest);
    assert_round_trip!(r#"{"shares":[]}"#, ReplaceVmSharesRequest);
    assert_round_trip!(r#"{"pin_hot":false}"#, SetDrivePinHotRequest);
}

#[test]
fn reads_byte_counts_sent_as_numbers() {
    let snapshot: DriveSnapshot = from_wire_json(r#"{"size_bytes":5}"#).unwrap();
    assert_eq!(snapshot.size_bytes, 5);
}
