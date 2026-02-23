#![cfg(all(feature = "serde", feature = "embedded"))]

use jsonforge::json_forge_typed;

// ---------------------------------------------------------------------------
// Serde feature + embedded mode: `embedded = false` forces runtime output
// even when the embedded Cargo feature is active.
// ---------------------------------------------------------------------------

/// Serde field + embedded = false → JSON const emitted, no static array.
#[json_forge_typed(
    path       = "tests/assets/english_monarchs.json",
    rename_all = "PascalCase",
    embedded   = false,
)]
#[derive(Debug, Clone)]
pub struct MonarchSerdeRuntime {
    pub name: String,
    pub reign: String,
    /// Opaque serde type; forces embedded = false to avoid embed error.
    pub house: serde_json::Value,
}

/// Optional serde field, runtime-only.
#[json_forge_typed(
    path       = "tests/assets/content_types.kb.min.json",
    embedded   = false,
)]
#[derive(Debug, Clone)]
pub struct ContentTypeSerdeRuntime {
    pub mime_type: Option<String>,
    pub extensions: Vec<serde_json::Value>,
    pub is_text: bool,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn serde_embedded_false_emits_json_const() {
    assert!(!MONARCH_SERDE_RUNTIME_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(MONARCH_SERDE_RUNTIME_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 58);
}

#[test]
fn serde_content_type_embedded_false_emits_json_const() {
    assert!(!CONTENT_TYPE_SERDE_RUNTIME_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_SERDE_RUNTIME_JSON).expect("must be valid JSON");
    assert!(parsed.is_object());
    assert!(parsed.get("3gp").is_some());
}

#[test]
fn serde_runtime_struct_is_constructable() {
    let m = MonarchSerdeRuntime {
        name: "Edward the Elder".to_owned(),
        reign: "899-925".to_owned(),
        house: serde_json::json!("House of Wessex"),
    };
    assert_eq!(m.name, "Edward the Elder");
}
