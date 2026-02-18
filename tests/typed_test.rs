#![cfg(not(feature = "embedded"))]

use jsonforge::json_forge_typed;

// ---------------------------------------------------------------------------
// Runtime mode: owned types
// ---------------------------------------------------------------------------

/// A hand-written struct with owned types validated against the JSON file.
#[json_forge_typed(path = "tests/assets/content_types.kb.min.json")]
#[derive(Debug, Clone)]
pub struct ContentTypeOwned {
    pub mime_type: Option<String>,
    pub group: Option<String>,
    pub description: Option<String>,
    pub extensions: Vec<String>,
    pub is_text: bool,
}

/// Separate data_vis: pub(crate) const while struct is pub.
#[json_forge_typed(
    path     = "tests/assets/content_types.kb.min.json",
    data_vis = pub(crate),
)]
#[derive(Debug, Clone)]
pub struct ContentTypeOwnedCrate {
    pub mime_type: Option<String>,
    pub group: Option<String>,
    pub description: Option<String>,
    pub extensions: Vec<String>,
    pub is_text: bool,
}

/// Monarchs list — non-snake-case field names matching JSON keys exactly.
#[json_forge_typed(path = "tests/assets/english_monarchs.json")]
#[derive(Debug, Clone)]
#[allow(non_snake_case)]
pub struct EnglishMonarchTyped {
    pub Name: String,
    pub Country: String,
    pub House: String,
    pub Reign: String,
    pub ID: i64,
}

/// Mock users — lowercase JSON keys match field names directly.
#[json_forge_typed(path = "tests/assets/sample-mock-json-5.json")]
#[derive(Debug, Clone)]
pub struct MockUserTyped {
    pub email: String,
    pub gender: String,
    pub ip_address: String,
}

/// rename_all = "PascalCase": write snake_case fields, macro looks up PascalCase JSON keys.
/// The `id` field is omitted because `id` → `Id` ≠ `ID` in the source JSON.
#[json_forge_typed(path = "tests/assets/english_monarchs.json", rename_all = "PascalCase")]
#[derive(Debug, Clone)]
pub struct MonarchRenamed {
    pub name: String,
    pub country: String,
    pub house: String,
    pub reign: String,
}

/// Private visibility for both struct and data.
#[json_forge_typed(path = "tests/assets/content_types.kb.min.json")]
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct ContentTypeOwnedPrivate {
    mime_type: Option<String>,
    group: Option<String>,
    description: Option<String>,
    extensions: Vec<String>,
    is_text: bool,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn typed_runtime_json_const_is_valid() {
    assert!(!CONTENT_TYPE_OWNED_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_OWNED_JSON).expect("must be valid JSON");
    assert!(parsed.is_object());
    assert!(parsed.get("3gp").is_some());
}

#[test]
fn typed_runtime_struct_is_constructable() {
    let entry = ContentTypeOwned {
        mime_type: Some("text/plain".to_owned()),
        group: None,
        description: None,
        extensions: vec!["txt".to_owned()],
        is_text: true,
    };
    assert_eq!(entry.mime_type.as_deref(), Some("text/plain"));
    assert!(entry.is_text);
}

// ---------------------------------------------------------------------------
// EnglishMonarchTyped tests
// ---------------------------------------------------------------------------

#[test]
fn typed_monarch_json_const_is_valid_array() {
    let parsed: serde_json::Value =
        serde_json::from_str(ENGLISH_MONARCH_TYPED_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 58);
}

#[test]
fn typed_monarch_json_const_spot_check() {
    let parsed: serde_json::Value = serde_json::from_str(ENGLISH_MONARCH_TYPED_JSON).unwrap();
    assert_eq!(parsed[0]["Name"], "Edward the Elder");
    assert_eq!(parsed[0]["ID"], 1);
    assert_eq!(parsed[57]["Name"], "King Charles III");
}

#[test]
#[allow(non_snake_case)]
fn typed_monarch_struct_is_constructable() {
    let m = EnglishMonarchTyped {
        Name: "Test".to_owned(),
        Country: "United Kingdom".to_owned(),
        House: "House of Windsor".to_owned(),
        Reign: "2022-".to_owned(),
        ID: 58,
    };
    assert_eq!(m.ID, 58);
}

// ---------------------------------------------------------------------------
// MockUserTyped tests
// ---------------------------------------------------------------------------

#[test]
fn typed_mock_user_json_const_is_valid_array() {
    let parsed: serde_json::Value =
        serde_json::from_str(MOCK_USER_TYPED_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 1000);
}

#[test]
fn typed_mock_user_json_const_first_entry() {
    let parsed: serde_json::Value = serde_json::from_str(MOCK_USER_TYPED_JSON).unwrap();
    assert_eq!(parsed[0]["email"], "tadvani0@slideshare.net");
    assert_eq!(parsed[0]["gender"], "Male");
}

#[test]
fn typed_mock_user_struct_is_constructable() {
    let u = MockUserTyped {
        email: "a@b.com".to_owned(),
        gender: "Female".to_owned(),
        ip_address: "1.2.3.4".to_owned(),
    };
    assert_eq!(u.ip_address, "1.2.3.4");
}

// ---------------------------------------------------------------------------
// rename_all tests (typed runtime)
// ---------------------------------------------------------------------------

#[test]
fn typed_rename_all_json_const_is_valid() {
    let parsed: serde_json::Value =
        serde_json::from_str(MONARCH_RENAMED_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 58);
}

#[test]
fn typed_rename_all_struct_has_snake_case_fields() {
    let m = MonarchRenamed {
        name: "Edward the Elder".to_owned(),
        country: "United Kingdom".to_owned(),
        house: "House of Wessex".to_owned(),
        reign: "899-925".to_owned(),
    };
    assert_eq!(m.name, "Edward the Elder");
    assert_eq!(m.house, "House of Wessex");
}

#[test]
fn typed_runtime_data_vis_override() {
    // CONTENT_TYPE_OWNED_CRATE_JSON is pub(crate) so accessible here.
    assert!(!CONTENT_TYPE_OWNED_CRATE_JSON.is_empty());
}

#[test]
fn typed_runtime_private_accessible_within_module() {
    assert!(!CONTENT_TYPE_OWNED_PRIVATE_JSON.is_empty());
    let _ = ContentTypeOwnedPrivate {
        mime_type: None,
        group: None,
        description: None,
        extensions: vec![],
        is_text: false,
    };
}
