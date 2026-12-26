//! Armory's app catalog (`catalog.json` v1) and public API.

use serde::{de::DeserializeOwned, Serialize};
use workfort_proto::wire::{from_wire_json, to_wire_value};
use workfort_proto::workfort::armory::v1::{
    Catalog, GetAppResponse, HealthResponse, ListAppsResponse, ListCategoriesResponse,
};

/// Reads a file and checks that it is written back unchanged.
fn read<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/../{name}", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(path).unwrap();
    let msg: T = from_wire_json(&raw).unwrap();
    let want: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(to_wire_value(&msg).unwrap(), want, "{name}");
    msg
}

#[test]
fn catalog() {
    for name in [
        "samples/armory/v1/catalog.json",
        "wire/testdata/armory_catalog_v1.json",
    ] {
        let catalog: Catalog = read(name);
        assert_eq!(catalog.schema_version, 1);
        let app = &catalog.apps[0];
        assert_eq!(app.commands[0].usage.as_deref(), Some("<title>"));
        let container = app.container.as_ref().unwrap();
        assert!(container.image.contains(":0.1.0@sha256:"));
        let volumes: Vec<_> = container
            .volumes
            .iter()
            .map(|v| (v.kind.as_str(), v.required))
            .collect();
        assert_eq!(
            volumes,
            [("data", None), ("bind", Some(true)), ("bind", Some(false))]
        );
    }
}

#[test]
fn public_api() {
    let list: ListAppsResponse = read("samples/armory/v1/list_apps_response.json");
    assert_eq!((list.total, list.page, list.limit), (21, 2, 20));
    let app: GetAppResponse = read("samples/armory/v1/get_app_response.json");
    assert_eq!(app.app.unwrap().owner_login, "example-org");
    let categories: ListCategoriesResponse =
        read("samples/armory/v1/list_categories_response.json");
    assert_eq!(categories.categories.len(), 2);
    let health: HealthResponse = read("samples/armory/v1/health_response.json");
    assert_eq!(health.status, "ok");
}
