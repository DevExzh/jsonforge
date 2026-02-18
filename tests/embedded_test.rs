#![cfg(feature = "embedded")]

use jsonforge::json_forge;

// Default: pub struct + pub static (embedded PHF map).
json_forge! {
    path = "tests/assets/content_types.kb.min.json",
    name = "ContentTypeEntry",
}

// Separate data_vis: pub(crate) struct, pub static.
json_forge! {
    path     = "tests/assets/content_types.kb.min.json",
    name     = "ContentTypeEntryCrate",
    vis      = pub(crate),
    data_vis = pub,
}

// Private struct + private static (module-internal).
json_forge! {
    path     = "tests/assets/content_types.kb.min.json",
    name     = "ContentTypeEntryPrivate",
    vis      = private,
    data_vis = private,
}

// embedded = false forces runtime mode even with the feature on.
json_forge! {
    path     = "tests/assets/content_types.kb.min.json",
    name     = "ContentTypeEntryRuntime",
    embedded = false,
}

// rename_all: PascalCase JSON keys → snake_case Rust field names, embedded array.
json_forge! {
    path       = "tests/assets/english_monarchs.json",
    name       = "EnglishMonarchRenamed",
    rename_all = "PascalCase",
}

// Array-shaped JSON: list of monarchs (58 entries) → static fixed-length array.
json_forge! {
    path = "tests/assets/english_monarchs.json",
    name = "EnglishMonarch",
}

// Array-shaped JSON: mock users (1 000 entries) → static fixed-length array.
json_forge! {
    path = "tests/assets/sample-mock-json-5.json",
    name = "MockUser",
}

#[test]
fn phf_map_exists_and_is_non_empty() {
    assert!(!CONTENT_TYPE_ENTRY.is_empty());
}

#[test]
fn phf_map_lookup_known_key() {
    let entry = CONTENT_TYPE_ENTRY.get("3gp").expect("key '3gp' must exist");
    assert_eq!(entry.mime_type, Some("video/3gpp"));
    assert_eq!(entry.group, Some("video"));
    assert_eq!(entry.description, Some("3GPP multimedia file"));
    assert_eq!(entry.extensions, &["3gp"]);
    assert!(!entry.is_text);
}

#[test]
fn phf_map_nullable_fields_are_none() {
    // "algol68" has null mime_type, group, description in the JSON.
    let entry = CONTENT_TYPE_ENTRY
        .get("algol68")
        .expect("key 'algol68' must exist");
    assert!(entry.mime_type.is_none());
    assert!(entry.group.is_none());
    assert!(entry.description.is_none());
}

#[test]
fn phf_map_empty_extensions() {
    // "ada" has an empty extensions array.
    let entry = CONTENT_TYPE_ENTRY.get("ada").expect("key 'ada' must exist");
    assert!(entry.extensions.is_empty());
}

#[test]
fn phf_map_multiple_extensions() {
    // "clojure" has multiple extensions.
    let entry = CONTENT_TYPE_ENTRY
        .get("clojure")
        .expect("key 'clojure' must exist");
    assert!(entry.extensions.len() > 1);
    assert!(entry.extensions.contains(&"clj"));
}

#[test]
fn phf_map_entry_copy_semantics() {
    // ContentTypeEntry should implement Copy (embedded structs use &'static str).
    let entry = *CONTENT_TYPE_ENTRY.get("c").expect("key 'c' must exist");
    assert_eq!(entry.mime_type, Some("text/x-c"));
}

#[test]
fn phf_map_unknown_key_returns_none() {
    assert!(
        CONTENT_TYPE_ENTRY
            .get("this_key_does_not_exist_in_json")
            .is_none()
    );
}

#[test]
fn crate_vis_embedded_map_accessible() {
    // pub(crate) struct is accessible inside the same crate.
    // CONTENT_TYPE_ENTRY_CRATE static has pub visibility — also accessible.
    let entry = CONTENT_TYPE_ENTRY_CRATE
        .get("3gp")
        .expect("key '3gp' must exist");
    assert_eq!(entry.mime_type, Some("video/3gpp"));
}

#[test]
fn private_vis_embedded_map_accessible_within_module() {
    // Private items are accessible in the same file / module.
    let entry = CONTENT_TYPE_ENTRY_PRIVATE
        .get("3gp")
        .expect("key '3gp' must exist");
    assert_eq!(entry.mime_type, Some("video/3gpp"));
}

// ---------------------------------------------------------------------------
// rename_all tests (embedded)
// ---------------------------------------------------------------------------

#[test]
fn rename_all_embedded_array_length() {
    assert_eq!(ENGLISH_MONARCH_RENAMED_DATA.len(), 58);
}

#[test]
fn rename_all_embedded_fields_are_snake_case() {
    let entry = &ENGLISH_MONARCH_RENAMED_DATA[0];
    assert_eq!(entry.name, "Edward the Elder");
    assert_eq!(entry.country, "United Kingdom");
    assert_eq!(entry.house, "House of Wessex");
    assert_eq!(entry.reign, "899-925");
    assert_eq!(entry.id, 1_i64);
}

#[test]
fn rename_all_embedded_last_entry() {
    let entry = &ENGLISH_MONARCH_RENAMED_DATA[57];
    assert_eq!(entry.name, "King Charles III");
    assert_eq!(entry.id, 58_i64);
}

// ---------------------------------------------------------------------------
// EnglishMonarch static-array tests
// ---------------------------------------------------------------------------

#[test]
fn english_monarch_static_array_length() {
    assert_eq!(ENGLISH_MONARCH_DATA.len(), 58);
}

#[test]
#[allow(non_snake_case)]
fn english_monarch_static_array_first_entry() {
    let entry = &ENGLISH_MONARCH_DATA[0];
    assert_eq!(entry.Name, "Edward the Elder");
    assert_eq!(entry.Country, "United Kingdom");
    assert_eq!(entry.House, "House of Wessex");
    assert_eq!(entry.Reign, "899-925");
    assert_eq!(entry.ID, 1_i64);
}

#[test]
#[allow(non_snake_case)]
fn english_monarch_static_array_last_entry() {
    let entry = &ENGLISH_MONARCH_DATA[57];
    assert_eq!(entry.Name, "King Charles III");
    assert_eq!(entry.House, "House of Windsor");
    assert_eq!(entry.ID, 58_i64);
}

#[test]
#[allow(non_snake_case)]
fn english_monarch_static_array_spot_check() {
    // Henry VIII is entry #33 (ID = 34, 0-indexed at 33).
    let entry = &ENGLISH_MONARCH_DATA[33];
    assert_eq!(entry.Name, "Henry VIII");
    assert_eq!(entry.House, "House of Tudor");
    assert_eq!(entry.ID, 34_i64);
}

// ---------------------------------------------------------------------------
// MockUser static-array tests
// ---------------------------------------------------------------------------

#[test]
fn mock_user_static_array_length() {
    assert_eq!(MOCK_USER_DATA.len(), 1000);
}

#[test]
fn mock_user_static_array_first_entry() {
    let entry = &MOCK_USER_DATA[0];
    assert_eq!(entry.email, "tadvani0@slideshare.net");
    assert_eq!(entry.gender, "Male");
    assert_eq!(entry.ip_address, "246.209.56.72");
}

#[test]
fn mock_user_static_array_all_have_email() {
    assert!(MOCK_USER_DATA.iter().all(|u| !u.email.is_empty()));
}

#[test]
fn embedded_false_override_produces_runtime_const() {
    // With `embedded = false` the macro must emit a JSON const even under the feature.
    assert!(!CONTENT_TYPE_ENTRY_RUNTIME_JSON.is_empty());
    let parsed: serde_json::Value =
        serde_json::from_str(CONTENT_TYPE_ENTRY_RUNTIME_JSON).expect("must be valid JSON");
    assert!(parsed.is_object());
    assert!(parsed.get("3gp").is_some());
}
