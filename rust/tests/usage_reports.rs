//! The vectors of the usage report contract
//! (contract-tests/usage_reports.json), read as the types they name.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::allot::v1::{
    usage_report_key, QuotaError, UsageAccountKey, UsageReportRequest, UsageReportResponse,
};

fn vectors() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/usage_reports.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    doc["vectors"].as_array().unwrap().clone()
}

/// Reads a body and checks that it is written back unchanged, so that a field
/// that is unknown here fails.
fn check<T: Serialize + DeserializeOwned>(body: &Value) {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    // Rust writes UTC timestamps as "+00:00", the vectors as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    assert_eq!(&serde_json::from_str::<Value>(&got).unwrap(), body);
}

#[test]
fn bodies() {
    let mut bodies = 0;
    for vector in vectors() {
        for step in vector["steps"].as_array().unwrap() {
            check::<UsageReportRequest>(&step["request"]);
            let expect = &step["expect"];
            match expect["response_type"].as_str().unwrap() {
                "workfort.allot.v1.UsageReportResponse" => {
                    check::<UsageReportResponse>(&expect["response"])
                }
                "workfort.allot.v1.QuotaError" => check::<QuotaError>(&expect["response"]),
                other => panic!("{other} is missing in this test"),
            }
            bodies += 2;
        }
    }
    assert!(bodies > 60, "only {bodies} bodies");
}

fn report(id: &str) -> UsageReportResponse {
    let vectors = vectors();
    let vector = vectors.iter().find(|v| v["id"] == id).unwrap();
    from_wire_json(&vector["steps"][0]["expect"]["response"].to_string()).unwrap()
}

#[test]
fn unknown_is_not_zero() {
    let native = report("native-paired").totals.unwrap();
    assert_eq!((native.total, native.input), (Some(3050), Some(900)));
    assert_eq!(
        (native.turn_count, native.response_count),
        (Some(1), Some(2))
    );
    assert_eq!(native.error_turn_count, Some(0));
    assert_eq!((native.cache_write_5m, native.cache_write_1h), (None, None));
    assert_eq!(native.reasoning, None);
    let limited = report("limit-first").totals.unwrap();
    assert_eq!((limited.error_turn_count, limited.total), (Some(1), None));
}

#[test]
fn accounts_are_keyed_with_their_provider() {
    let keys: Vec<_> = report("account-collision")
        .rows
        .into_iter()
        .map(|r| r.key.unwrap().value.unwrap())
        .collect();
    let key = |provider: &str| {
        usage_report_key::Value::Account(UsageAccountKey {
            provider: provider.into(),
            account: "sub-a".into(),
        })
    };
    assert_eq!(keys, [key("claude"), key("openai-chatgpt")]);
}
