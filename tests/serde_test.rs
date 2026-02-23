#![cfg(all(feature = "serde", not(feature = "embedded")))]

use jsonforge::json_forge_typed;

// ---------------------------------------------------------------------------
// Serde feature: opaque field types accepted in runtime mode
// ---------------------------------------------------------------------------

/// A struct with a field typed as `serde_json::Value` (opaque to the macro).
/// The `serde` feature allows the macro to accept such fields; the JSON const
/// is still emitted so the JSON is verified to exist at the declared path.
#[json_forge_typed(
    path       = "tests/assets/english_monarchs.json",
    rename_all = "PascalCase",
)]
#[derive(Debug, Clone)]
pub struct MonarchWithSerde {
    pub name: String,
    pub reign: String,
    /// Opaque to `json_forge`; any JSON value is accepted with `serde` feature.
    pub house: serde_json::Value,
}

/// A struct where the serde field is wrapped in Option<T>.
#[json_forge_typed(
    path       = "tests/assets/english_monarchs.json",
    rename_all = "PascalCase",
)]
#[derive(Debug, Clone)]
pub struct MonarchOptionalSerde {
    pub name: String,
    /// Optional serde field — null / missing is also accepted.
    pub house: Option<serde_json::Value>,
}

/// Vec<serde_json::Value>: element type is opaque, accepted with serde feature.
#[json_forge_typed(path = "tests/assets/content_types.kb.min.json")]
#[derive(Debug, Clone)]
pub struct ContentTypeSerdeVec {
    pub mime_type: Option<String>,
    /// A vec whose element type is opaque.
    pub extensions: Vec<serde_json::Value>,
    pub is_text: bool,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn serde_field_json_const_is_emitted() {
    assert!(!MONARCH_WITH_SERDE_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(MONARCH_WITH_SERDE_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 58);
}

#[test]
fn serde_optional_field_json_const_is_emitted() {
    assert!(!MONARCH_OPTIONAL_SERDE_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(MONARCH_OPTIONAL_SERDE_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
}

#[test]
fn serde_vec_field_json_const_is_emitted() {
    assert!(!CONTENT_TYPE_SERDE_VEC_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_SERDE_VEC_JSON).expect("must be valid JSON");
    assert!(parsed.is_object());
}

#[test]
fn serde_struct_is_constructable() {
    let m = MonarchWithSerde {
        name: "Edward the Elder".to_owned(),
        reign: "899-925".to_owned(),
        house: serde_json::Value::String("House of Wessex".to_owned()),
    };
    assert_eq!(m.name, "Edward the Elder");
    assert!(m.house.is_string());
}

#[test]
fn serde_optional_field_struct_accepts_null() {
    let m = MonarchOptionalSerde {
        name: "Test".to_owned(),
        house: None,
    };
    assert!(m.house.is_none());
}
