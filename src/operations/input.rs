use super::definition::yes;
use serde::Deserialize;
use serde_json::{Map, Number, Value, json};
use std::ops::RangeInclusive;

pub const VIDEO_FPS: RangeInclusive<f64> = 1.0..=240.0;

/// The definition of one input: what validates its value and gives its schema.
#[derive(Deserialize)]
#[serde(try_from = "Map<String, Value>")]
pub struct Input {
    pub kind: InputType,
    pub required: bool,
    pub default: Option<Value>,
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum InputType {
    Integer {
        min: i64,
        max: i64,
        multiple_of: Option<i64>,
    },
    Number {
        min: Option<Number>,
        max: Option<Number>,
    },
    Boolean {},
    String {
        #[serde(rename = "enum")]
        choices: Option<Vec<String>>,
        #[serde(default)]
        non_blank: bool,
    },
    Box {},
    /// `<item>[]`
    #[serde(skip)]
    List {
        item: Item,
        min_items: Option<usize>,
        max_items: Option<usize>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Item {
    Image {},
    Audio {},
    Video {},
    GuideImage {},
    GuideAudio {},
    Take {},
    Reference {
        #[serde(default = "yes")]
        text: bool,
    },
    Integer {
        min: Option<i64>,
    },
    Point {
        #[serde(default = "yes")]
        foreground: bool,
    },
    Box {},
}

impl TryFrom<Map<String, Value>> for Input {
    type Error = serde_json::Error;

    fn try_from(mut fields: Map<String, Value>) -> Result<Self, Self::Error> {
        fn take<T: serde::de::DeserializeOwned>(
            fields: &mut Map<String, Value>,
            key: &str,
        ) -> Result<Option<T>, serde_json::Error> {
            fields.remove(key).map(serde_json::from_value).transpose()
        }
        let required = take(&mut fields, "required")?.unwrap_or(true);
        let default = fields.remove("default");
        let description = take(&mut fields, "description")?;
        let item = fields["type"]
            .as_str()
            .and_then(|kind| kind.strip_suffix("[]"))
            .map(str::to_owned);
        let kind = match item {
            Some(item) => {
                fields.insert("type".into(), item.into());
                InputType::List {
                    min_items: take(&mut fields, "minItems")?,
                    max_items: take(&mut fields, "maxItems")?,
                    item: serde_json::from_value(fields.into())?,
                }
            }
            None => serde_json::from_value(fields.into())?,
        };
        Ok(Self {
            kind,
            required,
            default,
            description,
        })
    }
}

fn only_keys(value: &Value, known: &[&str]) -> bool {
    value
        .as_object()
        .is_some_and(|fields| fields.keys().all(|key| known.contains(&key.as_str())))
}

fn is_upload(value: &Value) -> bool {
    value["upload"].is_string()
}

fn is_text(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| !s.contains('\0') && !s.trim().is_empty())
}

fn is_box(value: &Value) -> bool {
    let keys = ["x0", "y0", "x1", "y1"];
    only_keys(value, &keys) && keys.iter().all(|key| value[key].is_u64())
}

fn is_video(value: &Value) -> bool {
    if is_upload(value) && only_keys(value, &["upload"]) {
        return true;
    }
    only_keys(value, &["fps", "frames", "audio"])
        && value["fps"]
            .as_f64()
            .is_some_and(|fps| VIDEO_FPS.contains(&fps))
        && value["frames"]
            .as_array()
            .is_some_and(|frames| !frames.is_empty() && frames.iter().all(is_upload))
        && value.get("audio").is_none_or(is_upload)
}

impl Item {
    fn accepts(&self, value: &Value) -> bool {
        match self {
            Self::Image {} | Self::Audio {} => is_upload(value),
            Self::Video {} => is_video(value),
            Self::GuideImage {} | Self::GuideAudio {} => {
                value["frame"].as_i64().is_some_and(|i| i >= 0) && is_upload(value)
            }
            Self::Take {} => {
                only_keys(value, &["text", "audio"])
                    && is_text(&value["text"])
                    && is_upload(&value["audio"])
            }
            Self::Reference { text } => {
                let known: &[&str] = if *text {
                    &["text", "audio"]
                } else {
                    &["audio"]
                };
                only_keys(value, known)
                    && value.get("text").is_none_or(is_text)
                    && is_upload(&value["audio"])
            }
            Self::Integer { min } => value
                .as_i64()
                .is_some_and(|n| min.is_none_or(|min| n >= min)),
            Self::Point { foreground } => {
                let known: &[&str] = if *foreground {
                    &["x", "y", "foreground"]
                } else {
                    &["x", "y"]
                };
                only_keys(value, known)
                    && value["x"].is_u64()
                    && value["y"].is_u64()
                    && value.get("foreground").is_none_or(Value::is_boolean)
            }
            Self::Box {} => is_box(value),
        }
    }

    /// The schema of an item, and what no item of the list may have.
    fn schema(&self) -> (Value, Option<&'static str>) {
        let shared = |name: &str| json!({"$ref": format!("#/components/schemas/{name}")});
        match self {
            Self::Image {} | Self::Audio {} => (shared("MediaRef"), None),
            Self::Video {} => (shared("VideoInput"), None),
            Self::GuideImage {} | Self::GuideAudio {} => (shared("GuideMedia"), None),
            Self::Take {} => (shared("Take"), None),
            Self::Reference { text } => (shared("VoiceReference"), (!text).then_some("text")),
            Self::Integer { min } => {
                let mut schema = json!({"type": "integer"});
                if let Some(min) = min {
                    schema["minimum"] = json!(min);
                }
                (schema, None)
            }
            Self::Point { foreground } => (shared("Point"), (!foreground).then_some("foreground")),
            Self::Box {} => (shared("Box"), None),
        }
    }

    /// Whether an item references an upload.
    pub fn is_media(&self) -> bool {
        !matches!(
            self,
            Self::Integer { .. } | Self::Point { .. } | Self::Box {}
        )
    }
}

impl Input {
    /// Whether a request has to give the input.
    pub fn mandatory(&self) -> bool {
        self.required && self.default.is_none()
    }

    pub fn is_media(&self) -> bool {
        matches!(&self.kind, InputType::List { item, .. } if item.is_media())
    }

    pub(super) fn accepts(&self, value: &Value) -> bool {
        match &self.kind {
            InputType::Integer {
                min,
                max,
                multiple_of,
            } => value.as_i64().is_some_and(|n| {
                (*min..=*max).contains(&n) && multiple_of.is_none_or(|m| n % m == 0)
            }),
            InputType::Number { min, max } => value.as_f64().is_some_and(|n| {
                let bound = |bound: &Option<Number>| bound.as_ref().and_then(Number::as_f64);
                (n as f32).is_finite()
                    && bound(min).is_none_or(|min| n >= min)
                    && bound(max).is_none_or(|max| n <= max)
            }),
            InputType::Boolean {} => value.is_boolean(),
            InputType::String { choices, non_blank } => value.as_str().is_some_and(|s| {
                !s.contains('\0')
                    && (!non_blank || !s.trim().is_empty())
                    && choices
                        .as_ref()
                        .is_none_or(|choices| choices.iter().any(|choice| choice == s))
            }),
            InputType::Box {} => is_box(value),
            InputType::List {
                item,
                min_items,
                max_items,
            } => value.as_array().is_some_and(|items| {
                min_items.is_none_or(|min| items.len() >= min)
                    && max_items.is_none_or(|max| items.len() <= max)
                    && items.iter().all(|value| item.accepts(value))
            }),
        }
    }

    /// The JSON Schema of the values `accepts` takes, without the default.
    pub(crate) fn schema(&self) -> Value {
        let mut schema = Map::new();
        let mut set = |key: &str, value: Option<Value>| {
            if let Some(value) = value {
                schema.insert(key.into(), value);
            }
        };
        match &self.kind {
            InputType::Integer {
                min,
                max,
                multiple_of,
            } => {
                set("type", Some("integer".into()));
                set("minimum", Some(json!(min)));
                set("maximum", Some(json!(max)));
                set("multipleOf", multiple_of.map(Into::into));
                if i32::try_from(*min).is_err() || i32::try_from(*max).is_err() {
                    set("format", Some("int64".into()));
                }
            }
            InputType::Number { min, max } => {
                set("type", Some("number".into()));
                set("minimum", min.clone().map(Into::into));
                set("maximum", max.clone().map(Into::into));
            }
            InputType::Boolean {} => set("type", Some("boolean".into())),
            InputType::String { choices, non_blank } => {
                set("type", Some("string".into()));
                set("enum", choices.as_ref().map(|choices| json!(choices)));
                set("pattern", non_blank.then(|| "\\S".into()));
            }
            InputType::Box {} => set("$ref", Some("#/components/schemas/Box".into())),
            InputType::List {
                item,
                min_items,
                max_items,
            } => {
                let (items, excluded) = item.schema();
                set("type", Some("array".into()));
                set("items", Some(items));
                set("minItems", min_items.map(Into::into));
                set("maxItems", max_items.map(Into::into));
                set(
                    "not",
                    excluded.map(|key| json!({"contains": {"required": [key]}})),
                );
            }
        }
        set("description", self.description.clone().map(Into::into));
        schema.into()
    }
}

#[test]
fn a_definition_with_an_unknown_key_is_rejected() {
    let parse = |definition: Value| serde_json::from_value::<Input>(definition);
    assert!(parse(json!({"type": "image[]", "minItems": 1, "maxItems": 1})).is_ok());
    for definition in [
        json!({"type": "integer", "min": 0, "max": 1, "maxItems": 1}),
        json!({"type": "boolean", "min": 0}),
        json!({"type": "box", "nonBlank": true}),
        json!({"type": "image[]", "maxitems": 1}),
        json!({"type": "integer[]", "max": 1}),
        json!({"type": "text"}),
        json!({"type": "text[]"}),
    ] {
        assert!(parse(definition.clone()).is_err(), "{definition}");
    }
}

#[test]
fn every_list_is_bounded_by_its_item_counts() {
    for item in ["image", "audio", "integer", "box"] {
        let input: Input = serde_json::from_value(
            json!({"type": format!("{item}[]"), "minItems": 1, "maxItems": 2}),
        )
        .unwrap();
        let value = match item {
            "integer" => json!(1),
            "box" => json!({"x0": 0, "y0": 0, "x1": 1, "y1": 1}),
            _ => json!({"upload": "a"}),
        };
        let accepted: Vec<_> = (0..4)
            .map(|count| input.accepts(&vec![value.clone(); count].into()))
            .collect();
        assert_eq!(accepted, [false, true, true, false], "{item}");
        assert_eq!(input.schema()["maxItems"], 2);
    }
}
