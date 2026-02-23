#![cfg(all(feature = "serde", not(feature = "embedded")))]

use jsonforge::json_forge_typed;
use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, Visitor};
use std::fmt;

// ---------------------------------------------------------------------------
// Manually-implemented Deserialize types — twitter.json
// ---------------------------------------------------------------------------

/// A minimal view of a Twitter status entry.
/// Manually implements `Deserialize` to extract only the fields we care about
/// and skip everything else.
#[derive(Debug, Clone, PartialEq)]
struct TwitterStatus {
    id_str: String,
    text: String,
    truncated: bool,
}

impl<'de> Deserialize<'de> for TwitterStatus {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = TwitterStatus;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a Twitter status object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut id_str: Option<String> = None;
                let mut text: Option<String> = None;
                let mut truncated: Option<bool> = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "id_str" => id_str = Some(map.next_value()?),
                        "text" => text = Some(map.next_value()?),
                        "truncated" => truncated = Some(map.next_value()?),
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        },
                    }
                }
                Ok(TwitterStatus {
                    id_str: id_str.ok_or_else(|| de::Error::missing_field("id_str"))?,
                    text: text.ok_or_else(|| de::Error::missing_field("text"))?,
                    truncated: truncated.ok_or_else(|| de::Error::missing_field("truncated"))?,
                })
            }
        }
        d.deserialize_map(V)
    }
}

/// Search metadata from the Twitter response.
/// Manually implements `Deserialize` using a visitor with selective field extraction.
#[derive(Debug, Clone, PartialEq)]
struct SearchMetadata {
    count: u32,
    completed_in: f64,
    query: String,
    since_id: u64,
}

impl<'de> Deserialize<'de> for SearchMetadata {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = SearchMetadata;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a Twitter search_metadata object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut count: Option<u32> = None;
                let mut completed_in: Option<f64> = None;
                let mut query: Option<String> = None;
                let mut since_id: Option<u64> = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "count" => count = Some(map.next_value()?),
                        "completed_in" => completed_in = Some(map.next_value()?),
                        "query" => query = Some(map.next_value()?),
                        "since_id" => since_id = Some(map.next_value()?),
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        },
                    }
                }
                Ok(SearchMetadata {
                    count: count.ok_or_else(|| de::Error::missing_field("count"))?,
                    completed_in: completed_in
                        .ok_or_else(|| de::Error::missing_field("completed_in"))?,
                    query: query.ok_or_else(|| de::Error::missing_field("query"))?,
                    since_id: since_id.ok_or_else(|| de::Error::missing_field("since_id"))?,
                })
            }
        }
        d.deserialize_map(V)
    }
}

/// Top-level twitter.json struct.
/// `statuses` and `search_metadata` are opaque serde types — accepted via the `serde` feature.
#[json_forge_typed(path = "tests/assets/twitter.json", embedded = false)]
#[derive(Debug)]
pub struct TwitterResponse {
    pub statuses: Vec<TwitterStatus>,
    pub search_metadata: SearchMetadata,
}

// ---------------------------------------------------------------------------
// Manually-implemented Deserialize types — string_unicode.json
// ---------------------------------------------------------------------------

/// A non-empty Unicode string — validates that the string is non-empty on
/// deserialization.  This is a classic use-case for a manual `Deserialize`.
#[derive(Debug, Clone, PartialEq)]
struct UnicodeString(String);

impl<'de> Deserialize<'de> for UnicodeString {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = UnicodeString;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a non-empty unicode string")
            }
            fn visit_str<E: de::Error>(self, s: &str) -> Result<Self::Value, E> {
                if s.is_empty() {
                    return Err(E::custom("expected non-empty string"));
                }
                Ok(UnicodeString(s.to_owned()))
            }
            fn visit_string<E: de::Error>(self, s: String) -> Result<Self::Value, E> {
                if s.is_empty() {
                    return Err(E::custom("expected non-empty string"));
                }
                Ok(UnicodeString(s))
            }
        }
        d.deserialize_str(V)
    }
}

/// Selects a handful of single-word PascalCase keys from string_unicode.json.
/// `rename_all = "PascalCase"` maps snake_case field names → PascalCase JSON keys.
#[json_forge_typed(
    path = "tests/assets/string_unicode.json",
    rename_all = "PascalCase",
    embedded = false
)]
#[derive(Debug)]
pub struct UnicodeData {
    pub arabic: UnicodeString,
    pub armenian: UnicodeString,
    pub arrows: UnicodeString,
    pub cherokee: UnicodeString,
    pub cyrillic: UnicodeString,
    pub devanagari: UnicodeString,
}

// ---------------------------------------------------------------------------
// Manually-implemented Deserialize types — canada_geometry.json
// ---------------------------------------------------------------------------

/// A single GeoJSON feature.  Manually implements `Deserialize` to extract
/// `type` and `properties.name`, ignoring the heavyweight `geometry` field.
#[derive(Debug, Clone, PartialEq)]
struct GeoFeature {
    feature_type: String,
    name: String,
}

impl<'de> Deserialize<'de> for GeoFeature {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = GeoFeature;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a GeoJSON Feature object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut feature_type: Option<String> = None;
                let mut name: Option<String> = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "type" => feature_type = Some(map.next_value()?),
                        "properties" => {
                            let props: std::collections::HashMap<String, String> =
                                map.next_value()?;
                            name = props.get("name").cloned();
                        },
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        },
                    }
                }
                Ok(GeoFeature {
                    feature_type: feature_type.ok_or_else(|| de::Error::missing_field("type"))?,
                    name: name.ok_or_else(|| de::Error::missing_field("properties.name"))?,
                })
            }
        }
        d.deserialize_map(V)
    }
}

/// Top-level canada_geometry.json struct.
/// `r#type` is a known `String` field; `features` holds opaque GeoFeature entries.
#[json_forge_typed(path = "tests/assets/canada_geometry.json", embedded = false)]
#[derive(Debug)]
pub struct GeoCollection {
    pub r#type: String,
    pub features: Vec<GeoFeature>,
}

// ---------------------------------------------------------------------------
// Tests — twitter.json
// ---------------------------------------------------------------------------

#[test]
fn custom_twitter_json_const_is_emitted() {
    assert!(!TWITTER_RESPONSE_JSON.is_empty());
}

#[test]
fn custom_twitter_json_is_valid_json() {
    let v: serde_json::Value =
        serde_json::from_str(TWITTER_RESPONSE_JSON).expect("must be valid JSON");
    assert!(v.is_object());
    assert!(v.get("statuses").unwrap().is_array());
    assert!(v.get("search_metadata").unwrap().is_object());
}

#[test]
fn custom_twitter_statuses_count() {
    let resp: serde_json::Value = serde_json::from_str(TWITTER_RESPONSE_JSON).unwrap();
    assert_eq!(resp["statuses"].as_array().unwrap().len(), 100);
}

#[test]
fn custom_twitter_deserializes_into_typed_struct() {
    #[derive(serde::Deserialize)]
    struct Wrapper {
        statuses: Vec<TwitterStatus>,
        search_metadata: SearchMetadata,
    }
    let w: Wrapper = serde_json::from_str(TWITTER_RESPONSE_JSON).expect("deserialize failed");
    assert_eq!(w.statuses.len(), 100);
    assert!(!w.statuses[0].id_str.is_empty());
    assert!(!w.statuses[0].text.is_empty());
    assert_eq!(w.search_metadata.count, 100);
    assert_eq!(w.search_metadata.since_id, 0);
    assert!(!w.search_metadata.query.is_empty());
    assert!(w.search_metadata.completed_in > 0.0);
}

#[test]
fn custom_twitter_status_truncated_field() {
    #[derive(serde::Deserialize)]
    struct Wrapper {
        statuses: Vec<TwitterStatus>,
    }
    let w: Wrapper = serde_json::from_str(TWITTER_RESPONSE_JSON).unwrap();
    // All 100 statuses must have a well-defined truncated field.
    assert!(w.statuses.iter().all(|s| !s.id_str.is_empty()));
}

// ---------------------------------------------------------------------------
// Tests — string_unicode.json
// ---------------------------------------------------------------------------

#[test]
fn custom_unicode_json_const_is_emitted() {
    assert!(!UNICODE_DATA_JSON.is_empty());
}

#[test]
fn custom_unicode_json_is_valid_json() {
    let v: serde_json::Value = serde_json::from_str(UNICODE_DATA_JSON).unwrap();
    assert!(v.is_object());
    assert!(v.get("Arabic").is_some());
    assert!(v.get("Armenian").is_some());
}

#[test]
fn custom_unicode_deserializes_nonempty_strings() {
    #[derive(serde::Deserialize)]
    struct Subset {
        #[serde(rename = "Arabic")]
        arabic: UnicodeString,
        #[serde(rename = "Armenian")]
        armenian: UnicodeString,
        #[serde(rename = "Arrows")]
        arrows: UnicodeString,
        #[serde(rename = "Cherokee")]
        cherokee: UnicodeString,
    }
    let s: Subset = serde_json::from_str(UNICODE_DATA_JSON).expect("deserialize failed");
    assert!(!s.arabic.0.is_empty());
    assert!(!s.armenian.0.is_empty());
    assert!(!s.arrows.0.is_empty());
    assert!(!s.cherokee.0.is_empty());
}

#[test]
fn custom_unicode_struct_is_constructable() {
    let u = UnicodeData {
        arabic: UnicodeString("ٱلْعَرَبِيَّةُ".to_owned()),
        armenian: UnicodeString("Հայերեն".to_owned()),
        arrows: UnicodeString("→ ↔ ↕".to_owned()),
        cherokee: UnicodeString("ᏣᎳᎩ".to_owned()),
        cyrillic: UnicodeString("Кирилл".to_owned()),
        devanagari: UnicodeString("देवनागरी".to_owned()),
    };
    assert!(!u.arabic.0.is_empty());
    assert!(!u.devanagari.0.is_empty());
}

// ---------------------------------------------------------------------------
// Tests — canada_geometry.json
// ---------------------------------------------------------------------------

#[test]
fn custom_geo_json_const_is_emitted() {
    assert!(!GEO_COLLECTION_JSON.is_empty());
}

#[test]
fn custom_geo_type_field_is_string() {
    assert!(!GEO_COLLECTION_JSON.is_empty());
    let v: serde_json::Value = serde_json::from_str(GEO_COLLECTION_JSON).unwrap();
    assert_eq!(v["type"].as_str().unwrap(), "FeatureCollection");
}

#[test]
fn custom_geo_deserializes_features() {
    #[derive(serde::Deserialize)]
    struct Wrapper {
        #[serde(rename = "type")]
        collection_type: String,
        features: Vec<GeoFeature>,
    }
    let w: Wrapper = serde_json::from_str(GEO_COLLECTION_JSON).expect("deserialize failed");
    assert_eq!(w.collection_type, "FeatureCollection");
    assert_eq!(w.features.len(), 1);
    assert_eq!(w.features[0].feature_type, "Feature");
    assert_eq!(w.features[0].name, "Canada");
}

#[test]
fn custom_geo_collection_struct_is_constructable() {
    let g = GeoCollection {
        r#type: "FeatureCollection".to_owned(),
        features: vec![GeoFeature {
            feature_type: "Feature".to_owned(),
            name: "Canada".to_owned(),
        }],
    };
    assert_eq!(g.r#type, "FeatureCollection");
    assert_eq!(g.features[0].name, "Canada");
}
