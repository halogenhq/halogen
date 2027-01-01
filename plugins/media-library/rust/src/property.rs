use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

use halogen::i18n::Label;

// Spatie's own settings of a media's file and of a zip.
const RESERVED: [&str; 2] = ["custom_headers", "zip_filename_prefix"];

/// What a property is to the image that it describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// It stands for an image that a reader doesn't see.
    Alternative,
    /// A View page shows it under the image.
    UnderImage,
    /// A text of the application's own.
    Own,
}

// An image entry makes its images of the field's JSON alone, which has the texts by their keys.
static ROLES: RwLock<BTreeMap<String, Role>> = RwLock::new(BTreeMap::new());

pub(crate) fn role_of(key: &str) -> Role {
    let roles = ROLES.read().unwrap_or_else(PoisonError::into_inner);
    roles.get(key).copied().unwrap_or(Role::Own)
}

/// A text that a media carries, such as its credit. Spatie keeps it as the custom property of the same key.
///
/// ```ignore
/// MediaCollection::new(photos()).properties([
///     MediaProperty::alternative_text().required(),
///     MediaProperty::caption(),
///     MediaProperty::credit(),
///     MediaProperty::new("licence"),
/// ])
/// ```
#[derive(Clone, Debug)]
pub struct MediaProperty {
    pub(crate) key: String,
    pub(crate) label: Label,
    pub(crate) helper_text: Option<Label>,
    pub(crate) multiline: bool,
    pub(crate) max_length: u32,
    pub(crate) required: bool,
    pub(crate) translatable: bool,
    pub(crate) role: Role,
}

impl MediaProperty {
    /// A text of your own under `key`, such as `licence`, which also gives the default label.
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        let words = key.replace(['_', '-'], " ");
        let mut letters = words.chars();
        let label: String = letters
            .next()
            .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect());
        Self::with_role(key, label, Role::Own)
    }

    /// What an image shows, for a reader who doesn't see it. A decorative image has none. Its key is `alt`.
    pub fn alternative_text() -> Self {
        Self::with_role("alt", "Alternative text", Role::Alternative)
    }

    /// A caption of several lines, under `caption`.
    pub fn caption() -> Self {
        Self::with_role("caption", "Caption", Role::UnderImage)
            .multiline()
            .max_length(1000)
    }

    /// Who made the media, under `credit`.
    pub fn credit() -> Self {
        Self::with_role("credit", "Credit", Role::UnderImage)
    }

    fn with_role(key: impl Into<String>, label: impl Into<Label>, role: Role) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            helper_text: None,
            multiline: false,
            max_length: 255,
            required: false,
            translatable: false,
            role,
        }
    }

    /// The key of the custom property, where the application keeps the text under another.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Names the text, in the application's translations too.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = label.into();
        self
    }

    /// Explains the text under its input.
    pub fn helper_text(mut self, text: impl Into<Label>) -> Self {
        self.helper_text = Some(text.into());
        self
    }

    /// Takes several lines.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }

    /// Takes at most `characters`, 255 by default and 1,000 for a caption.
    pub fn max_length(mut self, characters: u32) -> Self {
        self.max_length = characters;
        self
    }

    /// Refuses a save while a media lacks the text, one from before it too. A decorative image needs no alternative
    /// text.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Takes a text in each of the panel's content languages, each under its tag, as `alt.en`. Without content languages
    /// it takes one text. A required one needs the main language's.
    pub fn translatable(mut self) -> Self {
        self.translatable = true;
        self
    }

    pub(crate) fn is_alternative(&self) -> bool {
        self.role == Role::Alternative
    }

    /// Remembers what the keys of `properties` stand for.
    pub(crate) fn declare(properties: &[Self]) {
        let mut roles = ROLES.write().unwrap_or_else(PoisonError::into_inner);
        for property in properties {
            roles.insert(property.key.clone(), property.role);
        }
    }

    /// What the keys of `properties` can't be.
    pub(crate) fn problems(properties: &[Self]) -> Vec<String> {
        let mut problems = Vec::new();
        for (place, Self { key, .. }) in properties.iter().enumerate() {
            let is_plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-');
            if properties[..place].iter().any(|other| other.key == *key) {
                problems.push(format!("two properties have the key `{key}`"));
            }
            if key.is_empty() || !key.chars().all(is_plain) {
                problems.push(format!(
                    "a property has the key `{key}`: a key has letters, digits, dashes and underscores"
                ));
            }
            if RESERVED.contains(&key.as_str()) {
                problems.push(format!("a property has the key `{key}`, which Spatie reads for itself"));
            }
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_one_of_its_own() {
        assert!(MediaProperty::problems(&[MediaProperty::caption(), MediaProperty::new("photo_credit")]).is_empty());
        let refused = [
            (
                vec![MediaProperty::caption(), MediaProperty::new("caption")],
                "two properties",
            ),
            (vec![MediaProperty::credit().key("texts.credit")], "`texts.credit`"),
            (vec![MediaProperty::new("")], "a key has letters"),
            (vec![MediaProperty::new("custom_headers")], "Spatie reads"),
        ];
        for (properties, problem) in refused {
            let problems = MediaProperty::problems(&properties);
            assert!(problems.len() == 1 && problems[0].contains(problem), "{problems:?}");
        }
    }

    #[test]
    fn a_text_of_your_own_is_labelled_by_its_key() {
        assert_eq!(MediaProperty::new("photo_credit").label.text(), "Photo credit");
    }
}
