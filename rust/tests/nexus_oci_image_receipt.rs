//! The vectors of the OCI image receipt
//! (contract-tests/nexus_oci_image_receipt.json), read as the types they name.

use prost::Message;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::nexus::v1::{Job, JobFinished};

fn vectors() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/nexus_oci_image_receipt.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Reads a body and checks that it survives JSON and the binary format unchanged.
fn check<T: Message + Default + Serialize + DeserializeOwned>(body: &Value) -> T {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    let copy = T::decode(msg.encode_to_vec().as_slice()).unwrap();
    let got: Value = serde_json::from_str(&to_wire_json(&copy).unwrap()).unwrap();
    assert_eq!(&got, body);
    msg
}

fn lower_hex(s: &str) -> bool {
    s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Applies the rules of OciImageSinkReceipt.
fn verified(want: &Value, job: &Job) -> bool {
    let Some(receipt) = &job.sink_receipt else {
        return false;
    };
    let Some(image) = &receipt.oci_image else {
        return false;
    };
    let commit = &job.resolved_source_commit;
    let same = |key: &str, got: &str| !got.is_empty() && want[key] == got;
    same("job_id", &job.id)
        && want["attempt"] == job.attempt
        && job.state == "done"
        && matches!(commit.len(), 40 | 64)
        && lower_hex(commit)
        && same("resolved_source_commit", commit)
        && receipt.r#type == "oci-image"
        && same("registry_id", &image.registry_id)
        && same("namespace_id", &image.namespace_id)
        && same("image_repo_id", &image.image_repo_id)
        && same("output_key", &image.output_key)
        && !image.media_type.is_empty()
        && receipt.digest.len() == 64
        && lower_hex(&receipt.digest)
        && image.manifest_digest == format!("sha256:{}", receipt.digest)
}

#[test]
fn jobs() {
    let doc = vectors();
    let jobs = doc["jobs"].as_array().unwrap();
    assert!(!jobs.is_empty());
    for v in jobs {
        let job: Job = check(&v["body"]);
        assert_eq!(
            v["verified"],
            verified(&doc["expected"], &job),
            "{}",
            v["id"]
        );
    }
}

#[test]
fn finished() {
    let doc = vectors();
    let finished = doc["finished"].as_array().unwrap();
    assert!(!finished.is_empty());
    for v in finished {
        let receipt = check::<JobFinished>(&v["body"]).sink_receipt.unwrap();
        assert_eq!(
            receipt.oci_image.is_some(),
            receipt.r#type == "oci-image",
            "{}",
            v["id"]
        );
    }
}
