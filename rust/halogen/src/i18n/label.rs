use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Display;

use laravel::lang;
use laravel::str::Str;
use serde::{Serialize, Serializer};

use crate::schema::{SelectOption, ValueLabel};

/// Words that a builder shows, such as a field's label, a heading or a button: their English text, which each
/// request reads in its locale from the application's `lang` files, as `lang::get!` does.
///
/// ```ignore
/// // lang/vi.json: { "Starts": "Bắt đầu", "Comment by :author": "Bình luận của :author" }
/// TextColumn::new(Meetup::starts_at).label("Starts")
/// Label::with("Comment by :author", &[("author", &comment.author_name)])
/// ```
///
/// Text without a translation reads as written. A label serializes as its [`text`](Self::text), so a custom
/// component's `Props` may hold one: the panel serializes the props as it builds the request's schema. The text
/// keeps the `:name` placeholders that have no value, which the component fills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label(Text);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Text {
    Words {
        text: String,
        values: Vec<(String, String)>,
    },
    Count {
        count: u64,
        singular: String,
        plural: String,
        values: Vec<(String, String)>,
    },
    // A column's name, which the panel's catalog may call something.
    Attribute(String),
    // Words that a locale already gave.
    Translated(String),
}

fn owned(values: &[(&str, &dyn Display)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.to_string()))
        .collect()
}

fn fill(text: &str, values: &[(String, String)]) -> String {
    let values: Vec<(&str, &dyn Display)> = values
        .iter()
        .map(|(name, value)| (name.as_str(), value as &dyn Display))
        .collect();
    super::replace(text, &values)
}

impl Label {
    /// Words with the values of their `:name` placeholders: `Label::with("Comment by :author", &[("author",
    /// &comment.author_name)])`.
    pub fn with(text: impl Into<String>, values: &[(&str, &dyn Display)]) -> Self {
        Self(Text::Words {
            text: text.into(),
            values: owned(values),
        })
    }

    /// Words whose form depends on a count, as `lang::choice!` takes them, the English singular and the English
    /// plural, which is the key of the translation: `Label::count(failed, ":count check failed", ":count checks
    /// failed", &[])`.
    pub fn count(
        count: u64,
        singular: impl Into<String>,
        plural: impl Into<String>,
        values: &[(&str, &dyn Display)],
    ) -> Self {
        Self(Text::Count {
            count,
            singular: singular.into(),
            plural: plural.into(),
            values: owned(values),
        })
    }

    /// The label of the column `name`, which sets none: what the panel's catalog calls it, or else its name in words.
    pub(crate) fn attribute(name: &str) -> Self {
        Self(Text::Attribute(name.to_owned()))
    }

    /// The label's text in the request's locale, or as written outside the application.
    pub fn text(&self) -> String {
        if laravel::context::Context::current().is_none() {
            return self.english();
        }
        match &self.0 {
            Text::Words { text, values } => fill(&translate(text), values),
            Text::Count {
                count,
                singular,
                plural,
                values,
            } => {
                let text = lang::choice!(count, singular, plural, count = ":count");
                if text == *singular || text == *plural {
                    missed(plural);
                }
                let mut values = values.clone();
                values.push(("count".to_owned(), count.to_string()));
                fill(&text, &values)
            }
            Text::Attribute(name) => super::attribute_label(&super::locale(), name).unwrap_or_else(|| {
                let words = super::attribute_label(super::FALLBACK, name)
                    .unwrap_or_else(|| crate::model_column::label_for(name));
                let lowercase = words.to_lowercase();
                // Laravel's validation names a field by its lowercase words.
                [&words, &lowercase]
                    .into_iter()
                    .map(|words| (words, lang::get!(words)))
                    .find(|(words, text)| text != *words)
                    .map_or_else(|| translate(&words), |(_, text)| text.upper_first())
            }),
            Text::Translated(text) => text.clone(),
        }
    }

    /// The label's text in `locale`.
    pub(crate) fn text_in(&self, locale: &str) -> String {
        super::in_locale(locale, || self.text())
    }

    /// The label's words before any translation, which name what it labels in every locale.
    pub(crate) fn english(&self) -> String {
        match &self.0 {
            Text::Words { text, values } => fill(text, values),
            Text::Count {
                count,
                singular,
                plural,
                values,
            } => {
                let mut values = values.clone();
                values.push(("count".to_owned(), count.to_string()));
                fill(if *count == 1 { singular } else { plural }, &values)
            }
            Text::Attribute(name) => crate::model_column::label_for(name),
            Text::Translated(text) => text.clone(),
        }
    }

    /// The label with its words in `locale`, which every locale then reads.
    pub(crate) fn translated_in(&self, locale: &str) -> Self {
        Self(Text::Translated(self.text_in(locale)))
    }

    /// The label's words, for one without placeholders or a count, from which others may derive.
    pub(crate) fn words(&self) -> Option<&str> {
        match &self.0 {
            Text::Words { text, values } if values.is_empty() => Some(text),
            _ => None,
        }
    }
}

fn translate(text: &str) -> String {
    let translated = lang::get!(text);
    if translated == text {
        missed(text);
    }
    translated
}

thread_local! {
    static MISSES: RefCell<Option<BTreeSet<String>>> = const { RefCell::new(None) };
}

fn missed(text: &str) {
    MISSES.with_borrow_mut(|misses| {
        if let Some(misses) = misses
            && text.chars().any(char::is_alphabetic)
        {
            misses.insert(text.to_owned());
        }
    });
}

/// The texts that the labels read by `build` have no translation of in the current locale.
pub(crate) fn untranslated(build: impl FnOnce()) -> BTreeSet<String> {
    MISSES.set(Some(BTreeSet::new()));
    build();
    MISSES.take().unwrap_or_default()
}

impl Serialize for Label {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text())
    }
}

/// The label's [`text`](Label::text) in the request's locale.
impl Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

impl From<String> for Label {
    fn from(text: String) -> Self {
        Self::with(text, &[])
    }
}

impl From<&str> for Label {
    fn from(text: &str) -> Self {
        Self::with(text, &[])
    }
}

impl From<&String> for Label {
    fn from(text: &String) -> Self {
        Self::with(text, &[])
    }
}

/// The labels of some keys, such as the values of a column, which each request reads in its locale.
#[derive(Debug, Clone, Default)]
pub(crate) struct KeyLabels<K>(Vec<(K, Label)>);

impl<K: PartialEq> KeyLabels<K> {
    /// Keeps `label` as the label of `key`, in place of an earlier one, and returns its English words, which the
    /// declared schema holds.
    pub(crate) fn add(&mut self, key: K, label: Label) -> String {
        self.0.retain(|(known, _)| *known != key);
        let words = label.english();
        self.0.push((key, label));
        words
    }

    /// The label of `key`, or else `words`.
    pub(crate) fn label_or(&self, key: &K, words: &str) -> Label {
        self.get(key).cloned().unwrap_or_else(|| Label::from(words))
    }

    /// The text of `key` in the request's locale.
    pub(crate) fn text(&self, key: &K) -> Option<String> {
        self.get(key).map(Label::text)
    }

    fn get(&self, key: &K) -> Option<&Label> {
        self.0.iter().find(|(known, _)| known == key).map(|(_, label)| label)
    }
}

impl KeyLabels<serde_json::Value> {
    /// Words each of `labels` in the request's locale.
    pub(crate) fn relabel(&self, labels: &mut [ValueLabel]) {
        for label in labels {
            if let Some(text) = self.text(&label.value) {
                label.label = text;
            }
        }
    }
}

impl KeyLabels<String> {
    /// Words each of `options` in the request's locale.
    pub(crate) fn relabel_options(&self, options: &mut [SelectOption]) {
        for option in options {
            if let Some(text) = self.text(&option.value) {
                option.label = text;
            }
        }
    }

    /// Words each label of `labels`, by its value, in the request's locale.
    pub(crate) fn relabel_map(&self, labels: &mut serde_json::Map<String, serde_json::Value>) {
        for (value, label) in labels.iter_mut() {
            if let Some(text) = self.text(value) {
                *label = serde_json::Value::String(text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::localized;
    use super::*;

    #[test]
    fn outside_the_application_a_label_reads_as_written() {
        assert_eq!(Label::from("Calendar").text(), "Calendar");
        assert_eq!(
            Label::with(":count meetups this week", &[("count", &3)]).text(),
            "3 meetups this week"
        );
        assert_eq!(
            serde_json::to_value([Label::from(":count meetups this week"), Label::from("Starts")]).unwrap(),
            serde_json::json!([":count meetups this week", "Starts"])
        );
    }

    #[laravel::test(app = localized)]
    fn a_label_reads_in_the_requests_locale(_app: laravel::Application) {
        assert_eq!(Label::from("Calendar").text(), "Calendar");
        assert_eq!(Label::from("Calendar").text_in("vi-VN"), "Lịch");
        super::super::set_locale("vi");
        assert_eq!(Label::from("Calendar").text(), "Lịch");
        assert_eq!(Label::from("Agenda").text(), "Agenda");
        assert_eq!(
            Label::with(":count meetups this week", &[("count", &2)]).text(),
            "2 buổi gặp tuần này"
        );
        assert_eq!(
            Label::from("Calendar").translated_in("vi").text_in("en"),
            "Lịch",
            "words that a locale gave stay"
        );
    }

    #[laravel::test(app = localized)]
    fn a_counted_label_takes_the_form_of_its_count(_app: laravel::Application) {
        let held = |count| {
            Label::count(
                count,
                ":count meetup at :venue",
                ":count meetups at :venue",
                &[("venue", &"Hub")],
            )
        };
        assert_eq!(held(1).text(), "1 meetup at Hub");
        assert_eq!(held(12).text(), "12 meetups at Hub");
        assert_eq!(held(1).text_in("vi"), "1 buổi gặp tại Hub");
        assert_eq!(held(1).english(), "1 meetup at Hub");
        assert_eq!(held(3), held(3));
        assert_ne!(held(3), held(1));
    }

    #[laravel::test(app = localized)]
    fn an_unlabelled_column_reads_its_words_from_the_files(_app: laravel::Application) {
        super::super::set_locale("vi");
        assert_eq!(Label::attribute("starts_at").text(), "Bắt đầu");
        assert_eq!(
            Label::attribute("last_name").text(),
            "Họ",
            "by the words that validation names it by"
        );
        assert_eq!(Label::attribute("ends_at").text(), "Ends at");
    }

    #[laravel::test(app = localized)]
    fn the_labels_without_a_translation_are_gathered(_app: laravel::Application) {
        super::super::set_locale("vi");
        let gathered = untranslated(|| {
            for text in ["Calendar", "Agenda", "—"] {
                Label::from(text).text();
            }
            Label::attribute("ends_at").text();
        });
        assert_eq!(gathered.into_iter().collect::<Vec<_>>(), ["Agenda", "Ends at"]);
        Label::from("Room").text();
        assert!(untranslated(|| ()).is_empty());
    }
}
