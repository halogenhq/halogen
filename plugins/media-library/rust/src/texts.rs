use std::borrow::Cow;

use halogen::custom::CustomField;
use halogen::form::FormValue;
use halogen::i18n::Label;
use laravel::db::{self, Condition};
use laravel::lang;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use spatie_medialibrary::{Media, MediaRecord};

use crate::property::{MediaProperty, Role, role_of};

/// A media's texts by their properties' keys: each a text, or a text in each content language by its tag, or null.
pub(crate) type Properties = Map<String, Value>;

pub(crate) fn properties_schema(_: &mut SchemaGenerator) -> Schema {
    schemars::json_schema!({
        "type": "object",
        "additionalProperties": {
            "type": ["string", "object", "null"],
            "additionalProperties": { "type": ["string", "null"] }
        }
    })
}

/// The texts that a write gives a media. It keeps those that it leaves out.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Sent<'a> {
    pub(crate) properties: Option<&'a Properties>,
    pub(crate) decorative: Option<bool>,
}

impl<'a> Sent<'a> {
    fn text(self, key: &str) -> Option<&'a Value> {
        self.properties?.get(key)
    }

    fn is_broken(self) -> bool {
        self.properties
            .is_some_and(|texts| !texts.values().all(|text| is_text(Some(text)) || is_translated(text)))
    }
}

/// Whether the custom property is a text, or none yet.
fn is_text(value: Option<&Value>) -> bool {
    matches!(value, None | Some(Value::Null | Value::String(_)))
}

fn is_translated(value: &Value) -> bool {
    value
        .as_object()
        .is_some_and(|texts| texts.values().all(|text| is_text(Some(text))))
}

fn filled(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn is_decorative(property: &MediaProperty, value: Option<&Value>) -> bool {
    property.is_alternative() && value.and_then(Value::as_str) == Some("")
}

/// The declared properties over a media's custom properties. One that the application keeps in another shape than a text
/// is left alone.
#[derive(Clone, Debug, Default)]
pub(crate) struct Texts {
    properties: Vec<MediaProperty>,
    // The panel's content languages, the main one first.
    locales: Vec<(String, Label)>,
}

impl Texts {
    pub(crate) fn new(properties: Vec<MediaProperty>, locales: Vec<(String, Label)>) -> Self {
        Self { properties, locales }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.properties.is_empty()
    }

    /// What a user may edit of a media whose custom properties are `stored`, as an item of the field has it.
    pub(crate) fn of(&self, stored: &Value, mime_type: &str) -> (Option<Properties>, Option<bool>) {
        let mut texts = Properties::new();
        let mut decorative = None;
        for property in self.editable(stored, mime_type) {
            let value = stored.get(&property.key);
            let text = if self.has_languages(property) {
                let texts = self.each(value);
                texts
                    .map(|(locale, _, text)| (locale.to_owned(), Value::from(text)))
                    .collect()
            } else {
                Value::from(filled(value))
            };
            texts.insert(property.key.clone(), text);
            if property.is_alternative() {
                decorative = Some(is_decorative(property, value));
            }
        }
        ((!texts.is_empty()).then_some(texts), decorative)
    }

    /// The custom properties `stored` with the sent texts.
    pub(crate) fn apply(&self, stored: &Value, mime_type: &str, sent: Sent<'_>) -> Value {
        let mut after = stored.as_object().cloned().unwrap_or_default();
        for property in self.editable(stored, mime_type) {
            let key = &property.key;
            if property.is_alternative() && sent.decorative == Some(true) {
                after.insert(key.clone(), Value::from(""));
                continue;
            }
            let text = sent.text(key);
            if text.is_none() && !(sent.decorative == Some(false) && is_decorative(property, after.get(key))) {
                continue;
            }
            let value = if self.has_languages(property) {
                let texts = self.merged(after.get(key), text);
                (!texts.is_empty()).then_some(Value::Object(texts))
            } else {
                let text = text.and_then(Value::as_str).map(str::trim);
                text.filter(|text| !text.is_empty()).map(Value::from)
            };
            // A text that is gone takes its key along, since an empty alternative text says that the image is decorative.
            match value {
                Some(value) => after.insert(key.clone(), value),
                None => after.remove(key),
            };
        }
        Value::Object(after)
    }

    /// What is wrong with the texts that the media `name` would have.
    pub(crate) fn problem(&self, stored: &Value, mime_type: &str, sent: Sent<'_>, name: &str) -> Option<String> {
        let editable: Vec<_> = self.editable(stored, mime_type).collect();
        let is_misplaced = |property: &&MediaProperty| {
            sent.text(&property.key)
                .is_some_and(|text| !text.is_null() && text.is_object() != self.has_languages(property))
        };
        if sent.is_broken() || editable.iter().any(is_misplaced) {
            return Some(lang::get!("The media's texts aren't valid."));
        }
        let after = self.apply(stored, mime_type, sent);
        for property in editable {
            let value = after.get(&property.key);
            let texts = self.labelled(property, value);
            if property.required && !is_decorative(property, value) && texts[0].1.is_none() {
                return Some(lang::get!(
                    ":property of :name is required.",
                    property = texts[0].0,
                    name = name
                ));
            }
            let before = self.labelled(property, stored.get(&property.key));
            for ((label, text), (_, old)) in texts.iter().zip(&before) {
                let length = text.map_or(0, |text| text.chars().count());
                // A longer text of the application's own stays as long as nobody changes it.
                if text != old && u32::try_from(length).unwrap_or(u32::MAX) > property.max_length {
                    return Some(lang::get!(
                        ":property of :name is longer than :count characters.",
                        property = label,
                        name = name,
                        count = property.max_length
                    ));
                }
            }
        }
        None
    }

    /// The texts of `stored` that `other` doesn't have, in words.
    pub(crate) fn changed(&self, stored: &Value, other: &Value, mime_type: &str) -> Vec<String> {
        let mut words = Vec::new();
        for property in self.editable(stored, mime_type) {
            let (value, was) = (stored.get(&property.key), other.get(&property.key));
            if is_decorative(property, value) && !is_decorative(property, was) {
                words.push(format!("{}: {}", property.label.text(), lang::get!("Decorative image")));
            }
            let texts = self
                .labelled(property, value)
                .into_iter()
                .zip(self.labelled(property, was));
            for ((label, text), (_, old)) in texts {
                if let Some(text) = text
                    && Some(text) != old
                {
                    words.push(format!("{label}: {text}"));
                }
            }
        }
        words
    }

    pub(crate) fn has_alternative_text(&self) -> bool {
        self.alternative_text().is_some()
    }

    /// Whether the image has an alternative text in every language or is decorative, and `None` for another file.
    pub(crate) fn describes(&self, stored: &Value, mime_type: &str) -> Option<bool> {
        let property = self.alternative_text()?;
        if !mime_type.starts_with("image/") {
            return None;
        }
        let value = stored.get(&property.key).filter(|value| !value.is_null());
        Some(value.is_some_and(|value| {
            let is_whole = |locale: &str| value.get(locale).is_some_and(|text| !text.is_null());
            !self.has_languages(property)
                || value.as_str() == Some("")
                || self.locales.iter().all(|(locale, _)| is_whole(locale))
        }))
    }

    /// The images with an alternative text, among them the decorative ones, or those that lack one in any language.
    pub(crate) fn condition(&self, described: bool) -> Option<Condition> {
        let property = self.alternative_text()?;
        let path = || MediaRecord::data.path(format!("custom_properties->{}", property.key));
        let lacks = if self.has_languages(property) {
            let any = self.locales.iter().map(|(locale, _)| {
                MediaRecord::data
                    .path(format!("custom_properties->{}->{locale}", property.key))
                    .is_null()
            });
            db::any([path().is_null(), db::all([path().ne(""), db::any(any)])])
        } else {
            path().is_null()
        };
        let image = MediaRecord::data.path("mime_type").starts_with("image/");
        Some(db::all([image, if described { !lacks } else { lacks }]))
    }

    /// The media whose texts contain `search`.
    pub(crate) fn containing(&self, search: &str) -> Vec<Condition> {
        let paths = self.properties.iter().flat_map(|property| {
            let path = format!("custom_properties->{}", property.key);
            if self.has_languages(property) {
                let each = self.locales.iter().map(|(locale, _)| format!("{path}->{locale}"));
                each.collect()
            } else {
                vec![path]
            }
        });
        paths
            .map(|path| MediaRecord::data.path(path).contains(search))
            .collect()
    }

    /// The fields that the form of the texts draws.
    pub(crate) fn properties(&self) -> Vec<MediaPropertyProps> {
        let fields = self.properties.iter().map(|property| MediaPropertyProps {
            key: property.key.clone(),
            label: property.label.clone(),
            helper_text: property.helper_text.clone(),
            multiline: property.multiline,
            max_length: property.max_length,
            required: property.required,
            translatable: self.has_languages(property),
            decorative: property.is_alternative(),
        });
        fields.collect()
    }

    /// The languages of the fields that have several texts.
    pub(crate) fn languages(&self) -> Vec<MediaLanguage> {
        if !self.properties.iter().any(|property| self.has_languages(property)) {
            return Vec::new();
        }
        let languages = self.locales.iter().map(|(code, label)| MediaLanguage {
            code: code.clone(),
            label: label.clone(),
        });
        languages.collect()
    }

    fn alternative_text(&self) -> Option<&MediaProperty> {
        self.properties.iter().find(|property| property.is_alternative())
    }

    fn has_languages(&self, property: &MediaProperty) -> bool {
        property.translatable && !self.locales.is_empty()
    }

    fn editable<'a>(&'a self, stored: &'a Value, mime_type: &'a str) -> impl Iterator<Item = &'a MediaProperty> {
        self.properties.iter().filter(move |property| {
            let value = stored.get(&property.key);
            (!property.is_alternative() || mime_type.starts_with("image/"))
                && (is_text(value) || self.has_languages(property) && value.is_some_and(is_translated))
        })
    }

    /// The text of each language, where one from before the property had several is the main language's.
    fn each<'a>(&'a self, value: Option<&'a Value>) -> impl Iterator<Item = (&'a str, &'a Label, Option<&'a str>)> {
        self.locales.iter().enumerate().map(move |(place, (locale, label))| {
            let text = match value {
                Some(Value::Object(texts)) => filled(texts.get(locale)),
                _ if place == 0 => filled(value),
                _ => None,
            };
            (locale.as_str(), label, text)
        })
    }

    /// The texts of `value` with the sent ones, and with those of languages that the panel doesn't have.
    fn merged(&self, value: Option<&Value>, sent: Option<&Value>) -> Map<String, Value> {
        let mut texts = match value {
            Some(Value::Object(texts)) => texts.clone(),
            value => {
                let main = self.locales.first().zip(value);
                main.map(|((locale, _), text)| (locale.clone(), text.clone()))
                    .into_iter()
                    .collect()
            }
        };
        for (locale, _) in &self.locales {
            if let Some(text) = sent.and_then(|sent| sent.get(locale)) {
                texts.insert(locale.clone(), Value::from(text.as_str().unwrap_or_default().trim()));
            }
        }
        texts.retain(|_, text| filled(Some(text)).is_some());
        texts
    }

    /// Each text by its label, which names the language of one that has several.
    fn labelled<'a>(&'a self, property: &MediaProperty, value: Option<&'a Value>) -> Vec<(String, Option<&'a str>)> {
        let label = property.label.text();
        if !self.has_languages(property) {
            return vec![(label, filled(value))];
        }
        self.each(value)
            .map(|(_, language, text)| (format!("{label} ({})", language.text()), text))
            .collect()
    }
}

/// The text that stands for the image `name`, and the line under it, in the reader's language.
pub(crate) fn shown(name: &str, texts: Option<&Properties>, decorative: Option<bool>) -> (String, Option<String>) {
    let mut name = if decorative == Some(true) {
        String::new()
    } else {
        name.to_owned()
    };
    let mut lines = Vec::new();
    for (key, text) in texts.into_iter().flatten() {
        let Some(text) = in_readers_language(text) else {
            continue;
        };
        match role_of(key) {
            Role::Alternative => name = text.into_owned(),
            Role::UnderImage => lines.push(text),
            Role::Own => {}
        }
    }
    (name, (!lines.is_empty()).then(|| lines.join(" · ")))
}

fn in_readers_language(text: &Value) -> Option<Cow<'_, str>> {
    let Value::Object(texts) = text else {
        return filled(Some(text)).map(Cow::Borrowed);
    };
    filled(texts.get(&halogen::i18n::locale()))
        .or_else(|| texts.values().find_map(|text| filled(Some(text))))
        .map(Cow::Borrowed)
}

/// The texts of one media in the Media page's window, a custom element of the plugin's module.
pub(crate) struct MediaTexts;

impl CustomField for MediaTexts {
    const COMPONENT: &'static str = "MediaTexts";
    type Props = MediaTextsProps;
    type Value = MediaTextsValue;
}

/// The texts of a media as its form has them. A save reads its properties and whether the image is decorative.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MediaTextsValue {
    /// The media's MIME type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// The texts of the media by their keys. One that a write leaves out stays, and null removes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "properties_schema")]
    pub properties: Option<Map<String, Value>>,
    /// Whether the image needs no alternative text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorative: Option<bool>,
}

impl MediaTextsValue {
    pub(crate) fn of(media: &Media, texts: &Texts) -> Self {
        let (properties, decorative) = texts.of(&media.custom_properties, &media.mime_type);
        Self {
            mime_type: Some(media.mime_type.clone()),
            properties,
            decorative,
        }
    }

    pub(crate) fn sent(&self) -> Sent<'_> {
        Sent {
            properties: self.properties.as_ref(),
            decorative: self.decorative,
        }
    }
}

impl FormValue for MediaTextsValue {
    type Input = Self;

    fn decode(value: Value) -> Option<Self> {
        serde_json::from_value(value).ok()
    }

    fn encode(input: Self) -> Value {
        serde_json::to_value(input).unwrap_or(Value::Null)
    }

    fn json_schema() -> Schema {
        SchemaGenerator::default().into_root_schema_for::<Self>()
    }
}

/// What `MediaTexts` receives as `props`, which `resources/js/halogen/media-texts.schema.json` describes.
#[derive(Clone, Debug, Default, Serialize)]
pub struct MediaTextsProps {
    /// The texts that the user gives the media, in their order.
    pub properties: Vec<MediaPropertyProps>,
    /// The languages of a text that has several, the main one first.
    pub languages: Vec<MediaLanguage>,
    /// The field's words.
    pub labels: MediaTextsLabels,
}

impl MediaTextsProps {
    pub(crate) fn of(texts: &Texts) -> Self {
        Self {
            properties: texts.properties(),
            languages: texts.languages(),
            labels: MediaTextsLabels::default(),
        }
    }
}

/// A field of a media's texts, as the element receives it.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPropertyProps {
    /// The custom property's key.
    pub key: String,
    /// The text's name.
    pub label: Label,
    /// What the field says under its input.
    pub helper_text: Option<Label>,
    /// Whether it takes several lines.
    pub multiline: bool,
    /// The longest text, in characters.
    pub max_length: u32,
    /// Whether a save asks for it.
    pub required: bool,
    /// Whether it has a text in each of the languages.
    pub translatable: bool,
    /// Whether it is the alternative text, which a decorative image goes without.
    pub decorative: bool,
}

/// A content language of the panel, as the element receives it.
#[derive(Clone, Debug, Serialize)]
pub struct MediaLanguage {
    /// Its tag, such as `en`.
    pub code: String,
    /// Its name.
    pub label: Label,
}

/// The words of the texts' form.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaTextsLabels {
    pub decorative: Label,
    pub decorative_help: Label,
    pub not_editable: Label,
}

impl Default for MediaTextsLabels {
    fn default() -> Self {
        Self {
            decorative: "Decorative image".into(),
            decorative_help: "A screen reader skips it.".into(),
            not_editable: "The application keeps this text in another form, so it can't be edited here.".into(),
        }
    }
}
