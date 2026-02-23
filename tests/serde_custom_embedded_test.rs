#![cfg(all(feature = "serde", feature = "embedded"))]

use jsonforge::json_forge_typed;
use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, Visitor};
use std::fmt;

// ---------------------------------------------------------------------------
// Manually-implemented Deserialize types — twitter.json
// ---------------------------------------------------------------------------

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

/// `embedded = false` forces a JSON const even when the embedded feature is active,
/// because serde types cannot be baked into `static` values.
#[json_forge_typed(path = "tests/assets/twitter.json", embedded = false)]
#[derive(Debug)]
pub struct TwitterResponse {
    pub statuses: Vec<TwitterStatus>,
    pub search_metadata: SearchMetadata,
}

// ---------------------------------------------------------------------------
// Manually-implemented Deserialize types — string_unicode.json
// ---------------------------------------------------------------------------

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
fn custom_embedded_twitter_json_const_is_emitted() {
    assert!(!TWITTER_RESPONSE_JSON.is_empty());
}

#[test]
fn custom_embedded_twitter_json_is_valid() {
    let v: serde_json::Value =
        serde_json::from_str(TWITTER_RESPONSE_JSON).expect("must be valid JSON");
    assert!(v.is_object());
    assert_eq!(v["statuses"].as_array().unwrap().len(), 100);
}

#[test]
fn custom_embedded_twitter_deserializes_statuses() {
    #[derive(serde::Deserialize)]
    struct Wrapper {
        statuses: Vec<TwitterStatus>,
        search_metadata: SearchMetadata,
    }
    let w: Wrapper = serde_json::from_str(TWITTER_RESPONSE_JSON).expect("deserialize failed");
    assert_eq!(w.statuses.len(), 100);
    assert!(!w.statuses[0].id_str.is_empty());
    assert_eq!(w.search_metadata.count, 100);
    assert_eq!(w.search_metadata.since_id, 0);
}

// ---------------------------------------------------------------------------
// Tests — string_unicode.json
// ---------------------------------------------------------------------------

#[test]
fn custom_embedded_unicode_json_const_is_emitted() {
    assert!(!UNICODE_DATA_JSON.is_empty());
}

#[test]
fn custom_embedded_unicode_deserializes_nonempty_strings() {
    #[derive(serde::Deserialize)]
    struct Subset {
        #[serde(rename = "Arabic")]
        arabic: UnicodeString,
        #[serde(rename = "Cyrillic")]
        cyrillic: UnicodeString,
        #[serde(rename = "Devanagari")]
        devanagari: UnicodeString,
    }
    let s: Subset = serde_json::from_str(UNICODE_DATA_JSON).expect("deserialize failed");
    assert!(!s.arabic.0.is_empty());
    assert!(!s.cyrillic.0.is_empty());
    assert!(!s.devanagari.0.is_empty());
}

// ---------------------------------------------------------------------------
// Tests — canada_geometry.json
// ---------------------------------------------------------------------------

#[test]
fn custom_embedded_geo_json_const_is_emitted() {
    assert!(!GEO_COLLECTION_JSON.is_empty());
}

#[test]
fn custom_embedded_geo_type_field() {
    let v: serde_json::Value = serde_json::from_str(GEO_COLLECTION_JSON).unwrap();
    assert_eq!(v["type"].as_str().unwrap(), "FeatureCollection");
}

#[test]
fn custom_embedded_geo_deserializes_feature() {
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
