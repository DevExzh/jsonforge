#![cfg(feature = "embedded")]

use jsonforge::json_forge_typed;

// ---------------------------------------------------------------------------
// Embedded mode: static lifetime types
// ---------------------------------------------------------------------------

/// Hand-written struct with &'static types — validated and baked into a PHF map.
#[json_forge_typed(path = "tests/assets/content_types.kb.min.json")]
#[derive(Debug, Clone, Copy)]
pub struct ContentTypeStatic {
    pub mime_type: Option<&'static str>,
    pub group: Option<&'static str>,
    pub description: Option<&'static str>,
    pub extensions: &'static [&'static str],
    pub is_text: bool,
}

/// data_vis override: PHF map is pub(crate), struct is pub.
#[json_forge_typed(
    path     = "tests/assets/content_types.kb.min.json",
    data_vis = pub(crate),
)]
#[derive(Debug, Clone, Copy)]
pub struct ContentTypeStaticCrate {
    pub mime_type: Option<&'static str>,
    pub group: Option<&'static str>,
    pub description: Option<&'static str>,
    pub extensions: &'static [&'static str],
    pub is_text: bool,
}

/// Monarchs list — non-snake-case fields matching JSON keys; yields static array of 58.
#[json_forge_typed(path = "tests/assets/english_monarchs.json")]
#[derive(Debug, Clone, Copy)]
#[allow(non_snake_case)]
pub struct EnglishMonarchTyped {
    pub Name: &'static str,
    pub Country: &'static str,
    pub House: &'static str,
    pub Reign: &'static str,
    pub ID: i64,
}

/// Mock users — lowercase keys; yields static array of 1 000.
#[json_forge_typed(path = "tests/assets/sample-mock-json-5.json")]
#[derive(Debug, Clone, Copy)]
pub struct MockUserTyped {
    pub email: &'static str,
    pub gender: &'static str,
    pub ip_address: &'static str,
}

/// rename_all = "PascalCase": snake_case fields → PascalCase JSON key lookup, static array.
/// `id` omitted: `id` → `Id` ≠ `ID` in the source JSON.
#[json_forge_typed(path = "tests/assets/english_monarchs.json", rename_all = "PascalCase")]
#[derive(Debug, Clone, Copy)]
pub struct MonarchRenamed {
    pub name: &'static str,
    pub country: &'static str,
    pub house: &'static str,
    pub reign: &'static str,
}

/// embedded = false forces runtime const even with the feature on.
#[json_forge_typed(path = "tests/assets/content_types.kb.min.json", embedded = false)]
#[derive(Debug, Clone)]
pub struct ContentTypeStaticRuntime {
    pub mime_type: Option<String>,
    pub group: Option<String>,
    pub description: Option<String>,
    pub extensions: Vec<String>,
    pub is_text: bool,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn typed_embedded_phf_map_is_non_empty() {
    assert!(!CONTENT_TYPE_STATIC.is_empty());
}

#[test]
fn typed_embedded_phf_map_lookup() {
    let entry = CONTENT_TYPE_STATIC
        .get("3gp")
        .expect("key '3gp' must exist");
    assert_eq!(entry.mime_type, Some("video/3gpp"));
    assert_eq!(entry.group, Some("video"));
    assert_eq!(entry.extensions, &["3gp"]);
    assert!(!entry.is_text);
}

#[test]
fn typed_embedded_optional_null_fields() {
    let entry = CONTENT_TYPE_STATIC
        .get("algol68")
        .expect("key 'algol68' must exist");
    assert!(entry.mime_type.is_none());
    assert!(entry.group.is_none());
}

#[test]
fn typed_embedded_empty_extensions() {
    let entry = CONTENT_TYPE_STATIC
        .get("ada")
        .expect("key 'ada' must exist");
    assert!(entry.extensions.is_empty());
}

#[test]
fn typed_embedded_copy_semantics() {
    let entry = *CONTENT_TYPE_STATIC.get("c").expect("key 'c' must exist");
    assert_eq!(entry.mime_type, Some("text/x-c"));
}

#[test]
fn typed_embedded_unknown_key() {
    assert!(CONTENT_TYPE_STATIC.get("no_such_key").is_none());
}

#[test]
fn typed_embedded_data_vis_crate() {
    // CONTENT_TYPE_STATIC_CRATE is pub(crate) — accessible here.
    assert!(!CONTENT_TYPE_STATIC_CRATE.is_empty());
    let entry = CONTENT_TYPE_STATIC_CRATE.get("3gp").expect("must exist");
    assert_eq!(entry.mime_type, Some("video/3gpp"));
}

// ---------------------------------------------------------------------------
// EnglishMonarchTyped static-array tests
// ---------------------------------------------------------------------------

#[test]
fn typed_monarch_static_array_length() {
    assert_eq!(ENGLISH_MONARCH_TYPED_DATA.len(), 58);
}

#[test]
#[allow(non_snake_case)]
fn typed_monarch_static_array_first_entry() {
    let entry = ENGLISH_MONARCH_TYPED_DATA[0];
    assert_eq!(entry.Name, "Edward the Elder");
    assert_eq!(entry.Country, "United Kingdom");
    assert_eq!(entry.House, "House of Wessex");
    assert_eq!(entry.Reign, "899-925");
    assert_eq!(entry.ID, 1_i64);
}

#[test]
#[allow(non_snake_case)]
fn typed_monarch_static_array_last_entry() {
    let entry = ENGLISH_MONARCH_TYPED_DATA[57];
    assert_eq!(entry.Name, "King Charles III");
    assert_eq!(entry.House, "House of Windsor");
    assert_eq!(entry.ID, 58_i64);
}

#[test]
#[allow(non_snake_case)]
fn typed_monarch_static_array_spot_check() {
    // Henry VIII is at index 33 (ID = 34).
    let entry = ENGLISH_MONARCH_TYPED_DATA[33];
    assert_eq!(entry.Name, "Henry VIII");
    assert_eq!(entry.House, "House of Tudor");
    assert_eq!(entry.ID, 34_i64);
}

#[test]
#[allow(non_snake_case)]
fn typed_monarch_static_array_copy_semantics() {
    let entry = ENGLISH_MONARCH_TYPED_DATA[0];
    assert_eq!(entry.Name, "Edward the Elder");
}

// ---------------------------------------------------------------------------
// MockUserTyped static-array tests
// ---------------------------------------------------------------------------

#[test]
fn typed_mock_user_static_array_length() {
    assert_eq!(MOCK_USER_TYPED_DATA.len(), 1000);
}

#[test]
fn typed_mock_user_static_array_first_entry() {
    let entry = MOCK_USER_TYPED_DATA[0];
    assert_eq!(entry.email, "tadvani0@slideshare.net");
    assert_eq!(entry.gender, "Male");
    assert_eq!(entry.ip_address, "246.209.56.72");
}

#[test]
fn typed_mock_user_static_array_all_emails_non_empty() {
    assert!(MOCK_USER_TYPED_DATA.iter().all(|u| !u.email.is_empty()));
}

#[test]
fn typed_mock_user_static_array_copy_semantics() {
    let entry = MOCK_USER_TYPED_DATA[0];
    assert_eq!(entry.email, "tadvani0@slideshare.net");
}

// ---------------------------------------------------------------------------
// rename_all tests (typed embedded)
// ---------------------------------------------------------------------------

#[test]
fn typed_rename_all_embedded_array_length() {
    assert_eq!(MONARCH_RENAMED_DATA.len(), 58);
}

#[test]
fn typed_rename_all_embedded_first_entry() {
    let entry = MONARCH_RENAMED_DATA[0];
    assert_eq!(entry.name, "Edward the Elder");
    assert_eq!(entry.country, "United Kingdom");
    assert_eq!(entry.house, "House of Wessex");
    assert_eq!(entry.reign, "899-925");
}

#[test]
fn typed_rename_all_embedded_last_entry() {
    let entry = MONARCH_RENAMED_DATA[57];
    assert_eq!(entry.name, "King Charles III");
    assert_eq!(entry.house, "House of Windsor");
}

#[test]
fn typed_rename_all_embedded_copy_semantics() {
    let entry = MONARCH_RENAMED_DATA[0];
    assert_eq!(entry.name, "Edward the Elder");
}

#[test]
fn typed_embedded_false_override_produces_json_const() {
    // embedded = false forces runtime mode even with the feature on.
    assert!(!CONTENT_TYPE_STATIC_RUNTIME_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_STATIC_RUNTIME_JSON).expect("must be valid JSON");
    assert!(parsed.is_object());
    assert!(parsed.get("3gp").is_some());
}
