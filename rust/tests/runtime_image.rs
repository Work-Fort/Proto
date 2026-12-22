//! Hive's runtime image lookup: the JSON samples survive a round trip.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::hive::v1::*;

fn sample<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../samples/hive/v1/{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn samples_round_trip() {
    let image: RuntimeImage = sample("runtime_image.json");
    let all: ListRuntimeImagesResponse = sample("list_runtime_images_response.json");
    assert!(all.images.contains(&image));
    let _: ResolveRuntimeImageRequest = sample("resolve_runtime_image_request_tool_set.json");
    let by_image: ResolveRuntimeImageRequest =
        sample("resolve_runtime_image_request_current_image.json");
    assert_eq!(by_image.tool_set, "");
    let missing: RuntimeImageNotFound = sample("runtime_image_not_found.json");
    assert_eq!((missing.status, missing.tool_set.as_str()), (404, "docs"));
}
