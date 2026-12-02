//! Pins the JSON that travels between client and server.
//! A failure here means the wire format changed, which breaks the other side.

use proto::{ClientMsg, ServerMsg};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// Parses `wire`, serializes it again, and expects the same JSON back.
/// This catches missing fields, renamed variants, and silently dropped data.
#[track_caller]
fn assert_wire<T: Serialize + DeserializeOwned>(wire: Value) {
    let msg: T =
        serde_json::from_value(wire.clone()).unwrap_or_else(|e| panic!("cannot parse {wire}: {e}"));
    assert_eq!(serde_json::to_value(&msg).unwrap(), wire);
}

fn register_with_key(pub_key: Value) -> Result<ClientMsg, serde_json::Error> {
    serde_json::from_value(json!({
        "type": "Register", "username": "bob", "pub_key": pub_key
    }))
}

#[test]
fn client_lookup() {
    assert_wire::<ClientMsg>(json!({"type": "Lookup", "username": "bob"}));
}

#[test]
fn client_register() {
    assert_wire::<ClientMsg>(json!({
        "type": "Register", "username": "bob", "pub_key": vec![7; 32]
    }));
}

#[test]
fn server_name_taken() {
    assert_wire::<ServerMsg>(json!({"type": "NameTaken"}));
}

#[test]
fn server_registration_successful() {
    assert_wire::<ServerMsg>(json!({"type": "RegistrationSuccessful"}));
}

#[test]
fn server_lookup_success() {
    assert_wire::<ServerMsg>(json!({
        "type": "LookupSuccess", "username": "bob", "pub_key": vec![7; 32]
    }));
}

/// The client may have several lookups in flight, so the reply must name one.
#[test]
fn server_user_not_found_names_the_user() {
    assert_wire::<ServerMsg>(json!({"type": "UserNotFound", "username": "carl"}));
}

#[test]
fn rejects_keys_that_are_not_32_bytes() {
    for len in [0, 31, 33] {
        assert!(
            register_with_key(json!(vec![7; len])).is_err(),
            "accepted {len} bytes"
        );
    }
}

#[test]
fn rejects_key_values_outside_a_byte() {
    let mut key = vec![7; 32];
    key[0] = 256;
    assert!(register_with_key(json!(key)).is_err());
}

#[test]
fn rejects_unknown_message_type() {
    assert!(serde_json::from_value::<ClientMsg>(json!({"type": "Nope"})).is_err());
}
