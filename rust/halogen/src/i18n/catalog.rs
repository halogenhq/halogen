use std::collections::BTreeMap;
use std::fmt::Display;

use serde::{Serialize, Serializer};

use crate::schema::{SelectOption, ValueLabel};

/// An application's catalog of messages, keyed by the variants of a unit-only enum, which
/// `#[derive(halogen::Catalog)]` implements with each locale's messages: a flat JSON object from
/// keys to messages, as Halogen's own catalogs are. A variant's key is its name in snake case, as
/// `meetups_this_week` for `MeetupsThisWeek`, or its `#[key("..")]`.
///
/// ```ignore
/// #[derive(Clone, Copy, halogen::Catalog)]
/// #[catalog(en = include_str!("../lang/forge/en.json"), vi = include_str!("../lang/forge/vi.json"))]
/// pub enum Forge {
///     Calendar,
///     StartsAt,
///     #[key("meetups.this_week")]
///     MeetupsThisWeek,
/// }
///
/// TextColumn::new(Meetup::starts_at).label(Forge::StartsAt)
/// ```
///
/// A variant passes for a label wherever a builder takes one, and resolves in the request's locale
/// as the panel renders it, or else in `en`; its `Display` and [`message`](Catalog::message) do the
/// same in the application's own code. A counted message has a form for each of the locale's CLDR
/// plural categories under the key, as `meetups.held.one` and `meetups.held.other`, which
/// [`message_count`](Catalog::message_count) picks. [`Panel::catalog`](crate::Panel::catalog)
/// registers the catalog, so that the panel fails to boot when one of its locales lacks a key's
/// message, or a counted message its `other` form.
pub trait Catalog: Copy + Send + Sync + 'static {
    /// Every key of the catalog.
    const KEYS: &'static [Self];

    /// Each locale's messages, by BCP 47 tag, as JSON.
    const LOCALES: &'static [(&'static str, &'static str)];

    /// The key's name in the catalogs, such as `meetups.this_week`.
    fn key(self) -> &'static str;

    /// The catalog's messages, parsed once.
    fn messages() -> &'static Messages;

    /// The key's message in the request's locale, or else in `en`, or else the key itself.
    fn message(self) -> String {
        Self::messages().message(&super::locale(), self.key()).to_owned()
    }

    /// The key's [`message`](Catalog::message), with each `:name` replaced by the value that
    /// `replacements` gives `name`, as Halogen's own messages are.
    fn message_with(self, replacements: &[(&str, &dyn Display)]) -> String {
        super::replace(Self::messages().message(&super::locale(), self.key()), replacements)
    }

    /// The key's message for `count` in the request's locale, in the form that the locale's CLDR plural rules
    /// give the count, as the renderer's `Intl.PluralRules` does: `key.one`, `key.few` or `key.other` in
    /// the catalog, its `other` form when it has none of the count's, and `en`'s when the locale has
    /// none, with `:count` and each `:name` of `replacements` replaced.
    ///
    /// ```ignore
    /// // "checks.failed.one": ":count check failed.", "checks.failed.other": ":count checks failed."
    /// Health::ChecksFailed.message_count(3, &[])
    /// ```
    fn message_count(self, count: u64, replacements: &[(&str, &dyn Display)]) -> String {
        let message = Self::messages().plural_message(&super::locale(), self.key(), count);
        let mut values: Vec<(&str, &dyn Display)> = vec![("count", &count)];
        values.extend_from_slice(replacements);
        super::replace(message, &values)
    }
}

/// The messages of a [`Catalog`], by locale, which `#[derive(Catalog)]` parses once from the
/// catalog's `LOCALES`.
#[derive(Debug)]
pub struct Messages(Result<BTreeMap<String, BTreeMap<String, String>>, String>);

impl Messages {
    /// Parses each locale's JSON object of messages. A locale whose JSON isn't one keeps the panel
    /// from booting, and its keys show as they are.
    pub fn new(locales: &[(&str, &str)]) -> Self {
        let parsed = locales
            .iter()
            .map(|(locale, json)| {
                serde_json::from_str(json)
                    .map(|messages| (locale.replace('_', "-"), messages))
                    .map_err(|error| format!("its `{locale}` messages aren't a JSON object of messages: {error}"))
            })
            .collect();
        Self(parsed)
    }

    fn message<'a>(&'a self, locale: &str, key: &'a str) -> &'a str {
        let Ok(locales) = &self.0 else {
            return key;
        };
        [locale, super::FALLBACK]
            .into_iter()
            .find_map(|locale| self.find(locale).and_then(|tag| locales[tag].get(key)))
            .map_or(key, String::as_str)
    }

    fn plural_message<'a>(&'a self, locale: &str, key: &'a str, count: u64) -> &'a str {
        let Ok(locales) = &self.0 else {
            return key;
        };
        [locale, super::FALLBACK]
            .into_iter()
            .find_map(|locale| {
                let tag = self.find(locale)?;
                super::counted(&locales[tag], tag, key, count)
            })
            .map_or(key, String::as_str)
    }

    fn find(&self, locale: &str) -> Option<&str> {
        self.0
            .as_ref()
            .ok()?
            .keys()
            .find(|tag| tag.eq_ignore_ascii_case(locale))
            .map(String::as_str)
    }
}

pub(crate) type CatalogCheck = fn(&[&str]) -> Vec<String>;

pub(crate) fn problems<C: Catalog>(locales: &[&str]) -> Vec<String> {
    let name = std::any::type_name::<C>().rsplit("::").next().unwrap_or_default();
    let messages = C::messages();
    let catalogs = match &messages.0 {
        Ok(catalogs) => catalogs,
        Err(problem) => return vec![format!("the `{name}` catalog: {problem}")],
    };
    let keys: Vec<&str> = C::KEYS.iter().map(|key| key.key()).collect();
    let mut problems = Vec::new();
    for locale in locales {
        if messages.find(locale).is_none() {
            problems.push(format!(
                "the `{name}` catalog has no `{locale}` messages, a locale of the panel: add them to its `#[catalog(..)]`"
            ));
        }
    }
    // Each locale that the catalog holds covers its keys, whether or not the panel shows it.
    for (tag, catalog) in catalogs {
        let missing: Vec<_> = keys
            .iter()
            .filter(|key| !super::has_message(catalog, key))
            .map(|key| format!("`{key}`"))
            .collect();
        if !missing.is_empty() {
            problems.push(format!(
                "the `{name}` catalog's `{tag}` messages lack {}",
                missing.join(", ")
            ));
        }
    }
    for (tag, catalog) in catalogs {
        let unknown: Vec<_> = catalog
            .keys()
            .filter(|key| !keys.contains(&key.as_str()) && !super::is_form_of(key, |base| keys.contains(&base)))
            .map(|key| format!("`{key}`"))
            .collect();
        if !unknown.is_empty() {
            problems.push(format!(
                "the `{name}` catalog's `{tag}` messages name keys that it doesn't declare: {}",
                unknown.join(", ")
            ));
        }
    }
    problems
}

/// The text of a label: words as they are, or a key of a [`Catalog`], which resolves in the
/// request's locale each time the panel renders it. A builder's `label` takes either, as
/// `label("Starts")` or `label(Forge::StartsAt)`.
///
/// A label serializes as its [`text`](Self::text), so a custom component's `Props` may hold one,
/// such as a plugin's words from its own catalog: the panel serializes the props as it builds the
/// request's schema, in the request's locale. The text keeps its `:name` placeholders, which the
/// component fills.
#[derive(Clone)]
pub struct Label(Text);

#[derive(Clone)]
enum Text {
    Words(String),
    // A column's name, which the panel's catalog may call something.
    Attribute(String),
    Key {
        key: &'static str,
        messages: fn() -> &'static Messages,
        // A counted message's count, and the values of the placeholders, which resolve with the message.
        count: Option<u64>,
        values: Vec<(String, String)>,
    },
}

impl Label {
    /// A counted message of a catalog, as [`Catalog::message_count`] words it, in the request's
    /// locale each time the panel renders it: `Label::count(Health::ChecksFailed, failed, &[])`.
    pub fn count<C: Catalog>(key: C, count: u64, replacements: &[(&str, &dyn Display)]) -> Self {
        Self::of(key, Some(count), replacements)
    }

    /// A catalog's message with the values of its placeholders, as [`Catalog::message_with`]
    /// words it, in the request's locale each time the panel renders it:
    /// `Label::with(Forge::CommentTitle, &[("author", &comment.author_name)])`.
    pub fn with<C: Catalog>(key: C, replacements: &[(&str, &dyn Display)]) -> Self {
        Self::of(key, None, replacements)
    }

    fn of<C: Catalog>(key: C, count: Option<u64>, replacements: &[(&str, &dyn Display)]) -> Self {
        let values = replacements
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.to_string()))
            .collect();
        Self(Text::Key {
            key: key.key(),
            messages: C::messages,
            count,
            values,
        })
    }

    /// The label of the column `name`, which sets none: what the panel's catalog calls it, or else its name in words.
    pub(crate) fn attribute(name: &str) -> Self {
        Self(Text::Attribute(name.to_owned()))
    }

    /// The label's text in the request's locale.
    pub fn text(&self) -> String {
        self.text_in(&super::locale())
    }

    /// The label's text in `locale`.
    pub(crate) fn text_in(&self, locale: &str) -> String {
        match &self.0 {
            Text::Words(words) => words.clone(),
            Text::Attribute(name) => {
                super::attribute_label(locale, name).unwrap_or_else(|| crate::model_column::label_for(name))
            }
            Text::Key {
                key,
                messages,
                count,
                values,
            } => {
                let message = match count {
                    Some(count) => messages().plural_message(locale, key, *count),
                    None => messages().message(locale, key),
                };
                let mut replacements: Vec<(&str, &dyn Display)> = values
                    .iter()
                    .map(|(name, value)| (name.as_str(), value as &dyn Display))
                    .collect();
                if let Some(count) = count {
                    replacements.push(("count", count));
                }
                super::replace(message, &replacements)
            }
        }
    }

    pub(crate) fn words(&self) -> Option<&str> {
        match &self.0 {
            Text::Words(words) => Some(words),
            Text::Attribute(_) | Text::Key { .. } => None,
        }
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Text::Words(words), Text::Words(others)) | (Text::Attribute(words), Text::Attribute(others)) => {
                words == others
            }
            (
                Text::Key {
                    key,
                    messages,
                    count,
                    values,
                },
                Text::Key {
                    key: other,
                    messages: others,
                    count: other_count,
                    values: other_values,
                },
            ) => key == other && std::ptr::eq(messages(), others()) && count == other_count && values == other_values,
            _ => false,
        }
    }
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

impl std::fmt::Debug for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            Text::Words(words) => f.debug_tuple("Label").field(words).finish(),
            Text::Attribute(name) => f.debug_struct("Label").field("attribute", name).finish(),
            Text::Key { key, count, .. } => f.debug_struct("Label").field("key", key).field("count", count).finish(),
        }
    }
}

impl From<String> for Label {
    fn from(words: String) -> Self {
        Self(Text::Words(words))
    }
}

impl From<&str> for Label {
    fn from(words: &str) -> Self {
        Self(Text::Words(words.to_owned()))
    }
}

impl From<&String> for Label {
    fn from(words: &String) -> Self {
        Self(Text::Words(words.clone()))
    }
}

impl<C: Catalog> From<C> for Label {
    fn from(key: C) -> Self {
        Self::of(key, None, &[])
    }
}

/// The labels that a catalog gives some keys, such as the values of a column, which each request reads in its
/// locale, beside the words of the others, which the schema holds as they are.
#[derive(Debug, Clone, Default)]
pub(crate) struct CatalogLabels<K>(Vec<(K, Label)>);

impl<K: PartialEq> CatalogLabels<K> {
    /// Keeps `label` of `key` when a catalog gives it, in place of an earlier one, and returns its text now.
    pub(crate) fn add(&mut self, key: K, label: Label) -> String {
        self.0.retain(|(known, _)| *known != key);
        let text = label.text();
        if label.words().is_none() {
            self.0.push((key, label));
        }
        text
    }

    /// The label of `key`: the catalog's, when it gives one, or else `words`.
    pub(crate) fn label_or(&self, key: &K, words: &str) -> Label {
        self.0
            .iter()
            .find(|(known, _)| known == key)
            .map_or_else(|| Label::from(words), |(_, label)| label.clone())
    }

    /// The text of `key` in the request's locale, when a catalog gives it.
    pub(crate) fn text(&self, key: &K) -> Option<String> {
        self.0
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, label)| label.text())
    }
}

impl CatalogLabels<serde_json::Value> {
    /// Words each of `labels` whose value a catalog labels in the request's locale.
    pub(crate) fn relabel(&self, labels: &mut [ValueLabel]) {
        for label in labels {
            if let Some(text) = self.text(&label.value) {
                label.label = text;
            }
        }
    }
}

impl CatalogLabels<String> {
    /// Words each of `options` whose value a catalog labels in the request's locale.
    pub(crate) fn relabel_options(&self, options: &mut [SelectOption]) {
        for option in options {
            if let Some(text) = self.text(&option.value) {
                option.label = text;
            }
        }
    }

    /// Words each label of `labels`, by its value, that a catalog gives in the request's locale.
    pub(crate) fn relabel_map(&self, labels: &mut serde_json::Map<String, serde_json::Value>) {
        for (value, label) in labels.iter_mut() {
            if let Some(text) = self.text(value) {
                *label = serde_json::Value::String(text);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::LazyLock;

    use super::*;

    #[derive(Clone, Copy)]
    pub(crate) enum Forge {
        Calendar,
        MeetupsThisWeek,
        MeetupsHeld,
    }

    impl Catalog for Forge {
        const KEYS: &'static [Self] = &[Self::Calendar, Self::MeetupsThisWeek, Self::MeetupsHeld];
        const LOCALES: &'static [(&'static str, &'static str)] = &[
            (
                "en",
                r#"{
                    "calendar": "Calendar",
                    "meetups.this_week": ":count meetups this week",
                    "meetups.held.one": ":count meetup at :venue",
                    "meetups.held.other": ":count meetups at :venue"
                }"#,
            ),
            (
                "vi",
                r#"{
                    "calendar": "Lịch",
                    "meetups.this_week": ":count buổi gặp tuần này",
                    "meetups.held.other": ":count buổi gặp tại :venue"
                }"#,
            ),
        ];

        fn key(self) -> &'static str {
            match self {
                Self::Calendar => "calendar",
                Self::MeetupsThisWeek => "meetups.this_week",
                Self::MeetupsHeld => "meetups.held",
            }
        }

        fn messages() -> &'static Messages {
            static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(Forge::LOCALES));
            &MESSAGES
        }
    }

    #[derive(Clone, Copy)]
    enum Broken {
        Calendar,
        Agenda,
    }

    impl Catalog for Broken {
        const KEYS: &'static [Self] = &[Self::Calendar, Self::Agenda];
        const LOCALES: &'static [(&'static str, &'static str)] = &[
            (
                "en",
                r#"{ "calendar": "Calendar", "agenda": "Agenda", "calender": "Calendar" }"#,
            ),
            ("vi", r#"{ "calendar": "Lịch" }"#),
        ];

        fn key(self) -> &'static str {
            match self {
                Self::Calendar => "calendar",
                Self::Agenda => "agenda",
            }
        }

        fn messages() -> &'static Messages {
            static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(Broken::LOCALES));
            &MESSAGES
        }
    }

    #[test]
    fn a_key_resolves_in_the_locale_then_in_english() {
        let messages = Forge::messages();
        assert_eq!(messages.message("vi", "calendar"), "Lịch");
        assert_eq!(
            messages.message("vi-VN", "calendar"),
            "Calendar",
            "the request's locale is a tag of the panel's"
        );
        assert_eq!(messages.message("VI", "calendar"), "Lịch");
        assert_eq!(messages.message("fr", "calendar"), "Calendar");
        assert_eq!(messages.message("fr", "agenda"), "agenda");
    }

    #[test]
    fn outside_a_request_a_key_is_english() {
        assert_eq!(Forge::Calendar.message(), "Calendar");
        assert_eq!(
            Forge::MeetupsThisWeek.message_with(&[("count", &3)]),
            "3 meetups this week"
        );
        assert_eq!(Label::from(Forge::Calendar).text(), "Calendar");
        assert_eq!(Label::from("Starts").text(), "Starts");
    }

    #[test]
    fn a_label_serializes_as_its_text_with_its_placeholders() {
        assert_eq!(
            serde_json::to_value([Label::from(Forge::MeetupsThisWeek), Label::from("Starts")]).unwrap(),
            serde_json::json!([":count meetups this week", "Starts"])
        );
    }

    #[test]
    fn a_counted_message_takes_the_form_of_its_count() {
        assert_eq!(
            Forge::MeetupsHeld.message_count(1, &[("venue", &"Hub")]),
            "1 meetup at Hub"
        );
        assert_eq!(
            Forge::MeetupsHeld.message_count(12, &[("venue", &"Hub")]),
            "12 meetups at Hub"
        );
        let messages = Forge::messages();
        assert_eq!(
            messages.plural_message("vi", "meetups.held", 1),
            ":count buổi gặp tại :venue",
            "a language without a plural has its `other` form alone"
        );
        assert_eq!(
            messages.plural_message("fr", "meetups.held", 1),
            ":count meetup at :venue"
        );
    }

    #[test]
    fn a_label_resolves_a_counted_message_and_its_values_as_it_renders() {
        let held = Label::count(Forge::MeetupsHeld, 3, &[("venue", &"Hub")]);
        assert_eq!(held.text(), "3 meetups at Hub");
        assert_eq!(
            Label::with(Forge::MeetupsThisWeek, &[("count", &2)]).text(),
            "2 meetups this week"
        );
        assert!(held.matches(&Label::count(Forge::MeetupsHeld, 3, &[("venue", &"Hub")])));
        assert!(!held.matches(&Label::count(Forge::MeetupsHeld, 1, &[("venue", &"Hub")])));
        assert!(!held.matches(&Label::from(Forge::MeetupsHeld)));
    }

    #[test]
    fn a_label_matches_the_same_words_or_the_same_key() {
        assert!(Label::from("Desk").matches(&Label::from(String::from("Desk"))));
        assert!(Label::from(Forge::Calendar).matches(&Label::from(Forge::Calendar)));
        assert!(!Label::from(Forge::Calendar).matches(&Label::from(Forge::MeetupsThisWeek)));
        assert!(
            !Label::from(Forge::Calendar).matches(&Label::from("Calendar")),
            "a key is the same label in every locale, words in one"
        );
        assert!(
            !Label::from(Forge::Calendar).matches(&Label::from(Broken::Calendar)),
            "another catalog's key is another label"
        );
    }

    #[test]
    fn a_complete_catalog_boots() {
        assert_eq!(problems::<Forge>(&["en", "vi"]), Vec::<String>::new());
    }

    #[test]
    fn a_key_missing_from_a_locale_of_the_panel_fails_the_boot() {
        assert_eq!(
            problems::<Broken>(&["en", "vi", "fr"]),
            [
                "the `Broken` catalog has no `fr` messages, a locale of the panel: add them to its `#[catalog(..)]`",
                "the `Broken` catalog's `vi` messages lack `agenda`",
                "the `Broken` catalog's `en` messages name keys that it doesn't declare: `calender`",
            ]
        );
    }

    #[test]
    fn a_locale_that_the_catalog_holds_covers_its_keys_though_the_panel_doesnt_show_it() {
        assert_eq!(
            problems::<Broken>(&["en"]),
            [
                "the `Broken` catalog's `vi` messages lack `agenda`",
                "the `Broken` catalog's `en` messages name keys that it doesn't declare: `calender`",
            ]
        );
    }

    #[test]
    fn a_locale_that_isnt_json_fails_the_boot() {
        let messages = Messages::new(&[("en", "[]")]);
        assert_eq!(messages.message("en", "calendar"), "calendar");
        assert!(
            messages
                .0
                .unwrap_err()
                .starts_with("its `en` messages aren't a JSON object of messages")
        );
    }
}
