//! The vectors of wake-only push and the one-shot mobile notifications
//! (contract-tests/push_relay.json), read as the types they name.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use workfort_proto::wire::{from_wire_json, to_wire_json};
use workfort_proto::workfort::{pushrelay::v1 as pushrelay, sharkfin::v1 as sharkfin};

/// Reads a body and checks that it is written back unchanged, so that a field
/// that is unknown here fails.
fn check<T: Serialize + DeserializeOwned>(body: &Value) {
    let msg: T = from_wire_json(&body.to_string()).unwrap();
    // Rust writes UTC timestamps as "+00:00", the vectors as "Z".
    let got = to_wire_json(&msg).unwrap().replace("+00:00\"", "Z\"");
    assert_eq!(&serde_json::from_str::<Value>(&got).unwrap(), body);
}

macro_rules! check_as {
    ($name:expr, $body:expr, { $($pkg:ident: $($typ:ident),+;)+ }) => {
        match $name {
            $($(concat!("workfort.", stringify!($pkg), ".v1.", stringify!($typ)) => {
                check::<$pkg::$typ>($body)
            })+)+
            other => panic!("{other} is missing in this test"),
        }
    };
}

#[test]
fn bodies() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../contract-tests/push_relay.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut bodies = 0;
    for vector in doc["vectors"].as_array().unwrap() {
        for step in vector["steps"].as_array().unwrap() {
            let expect = &step["expect"];
            for (typ, body) in [
                (&step["request_type"], &step["request"]),
                (&step["message_type"], &step["message"]),
                (&expect["response_type"], &expect["response"]),
            ] {
                let Some(typ) = typ.as_str() else { continue };
                check_as!(typ, body, {
                    sharkfin: GetNotificationsResponse, GetPushSenderInfoResponse, ListPushRegistrationsResponse, PushRegistrationMetadata, RegisterPushEndpointRequest;
                    pushrelay: BeginEnrollmentRequest, BeginEnrollmentResponse, BeginTokenRotationRequest, BeginTokenRotationResponse, ChallengeEnvelope, CompleteEnrollmentRequest, CompleteEnrollmentResponse, CompleteTokenRotationRequest, CompleteTokenRotationResponse, CreateRegistrationRequest, CreateRegistrationResponse, RevokeDeviceRequest, RevokeRegistrationRequest, WakeEnvelope, WakeRequest;
                });
                bodies += 1;
            }
        }
    }
    assert!(bodies > 40, "only {bodies} bodies");
}

#[test]
fn reads_the_string_version_of_an_fcm_data_message() {
    let wake: pushrelay::WakeEnvelope = from_wire_json(r#"{"v":"1","route":"reg_1"}"#).unwrap();
    // The Rust helper sorts keys, so only the values are compared.
    assert_eq!((wake.v, wake.route.as_str()), (1, "reg_1"));
}
