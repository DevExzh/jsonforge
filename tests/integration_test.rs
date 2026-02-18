#![cfg(not(feature = "embedded"))]

use jsonforge::json_forge;

// ---------------------------------------------------------------------------
// Default: pub struct + pub const
// ---------------------------------------------------------------------------

json_forge! {
    path = "tests/assets/content_types.kb.min.json",
    name = "ContentTypeEntry",
}

// ---------------------------------------------------------------------------
// Separate data_vis: pub(crate) struct, pub const
// ---------------------------------------------------------------------------

json_forge! {
    path = "tests/assets/content_types.kb.min.json",
    name = "ContentTypeEntryCrate",
    vis      = pub(crate),
    data_vis = pub,
}

// ---------------------------------------------------------------------------
// Private struct + private const (module-internal)
// ---------------------------------------------------------------------------

json_forge! {
    path = "tests/assets/content_types.kb.min.json",
    name = "ContentTypeEntryPrivate",
    vis      = private,
    data_vis = private,
}

// ---------------------------------------------------------------------------
// Array-shaped JSON: list of monarchs (58 entries)
// ---------------------------------------------------------------------------

json_forge! {
    path = "tests/assets/english_monarchs.json",
    name = "EnglishMonarch",
}

// ---------------------------------------------------------------------------
// Array-shaped JSON: mock users (1 000 entries)
// ---------------------------------------------------------------------------

json_forge! {
    path = "tests/assets/sample-mock-json-5.json",
    name = "MockUser",
}

// ---------------------------------------------------------------------------
// rename_all: PascalCase JSON keys → snake_case Rust field names
// ---------------------------------------------------------------------------

json_forge! {
    path       = "tests/assets/english_monarchs.json",
    name       = "EnglishMonarchRenamed",
    rename_all = "PascalCase",
}

// ---------------------------------------------------------------------------
// Explicit embedded = false (runtime even if the feature were on)
// ---------------------------------------------------------------------------

json_forge! {
    path     = "tests/assets/content_types.kb.min.json",
    name     = "ContentTypeEntryExplicit",
    embedded = false,
}

#[test]
fn generated_struct_exists_and_has_expected_shape() {
    // The generated struct should be constructable with the inferred field types.
    let entry = ContentTypeEntry {
        mime_type: Some("video/3gpp".to_owned()),
        group: Some("video".to_owned()),
        description: Some("3GPP multimedia file".to_owned()),
        extensions: vec!["3gp".to_owned()],
        is_text: false,
    };

    assert_eq!(entry.mime_type.as_deref(), Some("video/3gpp"));
    assert_eq!(entry.group.as_deref(), Some("video"));
    assert!(!entry.is_text);
}

#[test]
fn json_const_is_non_empty() {
    assert!(!CONTENT_TYPE_ENTRY_JSON.is_empty());
    // Verify it is valid JSON.
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_ENTRY_JSON).expect("const JSON must be valid");
    assert!(parsed.is_object());
}

#[test]
fn json_const_contains_known_key() {
    let parsed: serde_json::Value = serde_json::from_str(CONTENT_TYPE_ENTRY_JSON).unwrap();
    assert!(parsed.get("3gp").is_some());
}

#[test]
fn crate_vis_struct_and_pub_const_accessible() {
    // `ContentTypeEntryCrate` is `pub(crate)` so accessible here.
    // `CONTENT_TYPE_ENTRY_CRATE_JSON` is `pub` — also accessible.
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_ENTRY_CRATE_JSON).expect("must be valid JSON");
    assert!(parsed.is_object());
    // Struct is constructable from within the crate.
    let _ = ContentTypeEntryCrate {
        mime_type: None,
        group: None,
        description: None,
        extensions: vec![],
        is_text: false,
    };
}

#[test]
fn private_vis_struct_and_const_accessible_within_module() {
    // Private items are accessible in the same file / module.
    assert!(!CONTENT_TYPE_ENTRY_PRIVATE_JSON.is_empty());
    let _ = ContentTypeEntryPrivate {
        mime_type: None,
        group: None,
        description: None,
        extensions: vec![],
        is_text: false,
    };
}

// ---------------------------------------------------------------------------
// EnglishMonarch tests
// ---------------------------------------------------------------------------

#[test]
fn english_monarch_json_const_is_valid_array() {
    let parsed: serde_json::Value =
        serde_json::from_str(ENGLISH_MONARCH_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    let arr = parsed.as_array().unwrap();
    assert_eq!(arr.len(), 58);
}

#[test]
fn english_monarch_json_const_first_entry() {
    let parsed: serde_json::Value = serde_json::from_str(ENGLISH_MONARCH_JSON).unwrap();
    let first = &parsed[0];
    assert_eq!(first["Name"], "Edward the Elder");
    assert_eq!(first["House"], "House of Wessex");
    assert_eq!(first["ID"], 1);
}

#[test]
fn english_monarch_json_const_last_entry() {
    let parsed: serde_json::Value = serde_json::from_str(ENGLISH_MONARCH_JSON).unwrap();
    let last = &parsed[57];
    assert_eq!(last["Name"], "King Charles III");
    assert_eq!(last["ID"], 58);
}

#[test]
fn english_monarch_struct_is_constructable() {
    #[allow(non_snake_case)]
    let _ = EnglishMonarch {
        Name: "Test".to_owned(),
        Country: "United Kingdom".to_owned(),
        House: "House of Windsor".to_owned(),
        Reign: "2022-".to_owned(),
        ID: 58,
    };
}

// ---------------------------------------------------------------------------
// MockUser tests
// ---------------------------------------------------------------------------

#[test]
fn mock_user_json_const_is_valid_array() {
    let parsed: serde_json::Value =
        serde_json::from_str(MOCK_USER_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 1000);
}

#[test]
fn mock_user_json_const_first_entry() {
    let parsed: serde_json::Value = serde_json::from_str(MOCK_USER_JSON).unwrap();
    assert_eq!(parsed[0]["email"], "tadvani0@slideshare.net");
    assert_eq!(parsed[0]["gender"], "Male");
}

#[test]
fn mock_user_struct_is_constructable() {
    let _ = MockUser {
        email: "user@example.com".to_owned(),
        gender: "Male".to_owned(),
        ip_address: "0.0.0.0".to_owned(),
    };
}

// ---------------------------------------------------------------------------
// rename_all tests
// ---------------------------------------------------------------------------

#[test]
fn rename_all_json_const_is_valid_array() {
    let parsed: serde_json::Value =
        serde_json::from_str(ENGLISH_MONARCH_RENAMED_JSON).expect("must be valid JSON");
    assert!(parsed.is_array());
    assert_eq!(parsed.as_array().unwrap().len(), 58);
}

#[test]
fn rename_all_struct_has_snake_case_fields() {
    // Fields generated with rename_all = "PascalCase" must be snake_case.
    let entry = EnglishMonarchRenamed {
        name: "Test Monarch".to_owned(),
        country: "United Kingdom".to_owned(),
        house: "House of Windsor".to_owned(),
        reign: "2022-".to_owned(),
        id: 58,
    };
    assert_eq!(entry.name, "Test Monarch");
    assert_eq!(entry.id, 58);
}

#[test]
fn explicit_embedded_false_produces_runtime_output() {
    // `embedded = false` forces runtime mode: a JSON const must exist.
    assert!(!CONTENT_TYPE_ENTRY_EXPLICIT_JSON.is_empty());
    let parsed: serde_json::Value = serde_json::from_str(CONTENT_TYPE_ENTRY_EXPLICIT_JSON).unwrap();
    assert!(parsed.is_object());
}
