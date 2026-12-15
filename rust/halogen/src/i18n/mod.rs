//! The panel's messages, looked up by key in the catalog of the request's locale, and the time zone
//! that it shows and reads dates in.
//!
//! Every text that Halogen shows, on the server or in the renderer, is a message in a catalog: a
//! flat JSON object from keys, such as `resources.created`, to messages, such as `"Created."`. A
//! message names its values as `:name`, and one that depends on a count has a form for each of the
//! locale's CLDR plural categories, under `key.one`, `key.other` and so on, which the renderer picks
//! with `Intl.PluralRules`. The server's own counted messages, such as an import's, have `one` and
//! `other` forms alone.
//!
//! Halogen ships the `en` catalog, which every other locale falls back to key by key. A host adds a
//! locale, or rewords some of Halogen's messages, with
//! [`Panel::translations`](crate::Panel::translations), and the request's locale comes from
//! [`Panel::locale`](crate::Panel::locale) or [`Panel::locale_with`](crate::Panel::locale_with). A
//! panel that offers several, with [`Panel::locales`](crate::Panel::locales), lists them in the user
//! menu, where the user's choice is kept in the browser, which [`chosen_locale`] reads.
//! laravel-rust has no translation module yet (upstream ask U7), so Halogen keeps its own.
//!
//! The application's own messages, such as its labels, are a [`Catalog`] of its own, whose keys are
//! an enum's variants, which [`Panel::catalog`](crate::Panel::catalog) registers.
//!
//! The request's [`timezone`] comes from [`Panel::timezone`](crate::Panel::timezone) or
//! [`Panel::timezone_with`](crate::Panel::timezone_with), and its [`formatting_locale`], which
//! writes its numbers, amounts of money and dates, is the request's locale unless
//! [`Panel::formatting_locale`](crate::Panel::formatting_locale) or
//! [`Panel::formatting_locale_with`](crate::Panel::formatting_locale_with) picks another.

use std::collections::BTreeMap;
use std::fmt::{Display, Write};

use laravel::http::Request;
use serde_json::{Map, Value};

use crate::hash::content_hash;

mod catalog;
mod format;
mod timezone;

#[cfg(test)]
pub(crate) use catalog::tests::Forge as TestCatalog;
pub use catalog::{Catalog, Label, Messages};
pub(crate) use catalog::{CatalogCheck, problems as catalog_problems};
pub use format::formatting_locale;
pub(crate) use format::{is_currency, set_formatting_locale, tag_problem};
pub use halogen_macros::Catalog;
pub use timezone::timezone;
pub(crate) use timezone::{UTC, set_timezone, timezone_name, zone_problem};

/// The locale of the catalog that Halogen ships.
pub(crate) const FALLBACK: &str = "en";

/// The context key of the request's locale. It is hidden, so that it stays out of the logs, and the
/// jobs that the request dispatches inherit it.
const LOCALE: &str = "halogen.locale";

/// The cookie that keeps the locale that a user chose in the user menu, in the panel's path.
pub(crate) const LOCALE_COOKIE: &str = "halogen_locale";

const PLURAL_CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// The locale that the user chose in the panel's user menu, which the browser keeps: what a
/// [`Panel::locale_with`](crate::Panel::locale_with) reads for a guest, or for a user whose own
/// setting is unset.
///
/// ```ignore
/// .locale_with(|request, user: Option<&User>| user.map(|user| user.locale.clone()).or_else(|| chosen_locale(request)))
/// ```
pub fn chosen_locale(request: &Request) -> Option<String> {
    request.cookie(LOCALE_COOKIE)
}

/// The panel's catalogs, by BCP 47 tag, and the locales that its user menu offers.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Translator {
    catalogs: BTreeMap<String, BTreeMap<String, String>>,
    version: String,
    offered: Vec<String>,
}

impl Default for Translator {
    fn default() -> Self {
        let mut translator = Self {
            catalogs: BTreeMap::new(),
            version: String::new(),
            offered: Vec::new(),
        };
        translator
            .add(FALLBACK, include_str!("../../resources/lang/en.json"))
            .expect("the `en` messages are a catalog");
        translator
    }
}

impl Translator {
    /// Adds `locale`'s messages, or replaces the messages of the keys they name.
    ///
    /// # Errors
    ///
    /// When `locale` isn't a language tag, when `json` isn't an object of strings, or when it names
    /// a key that Halogen has no message for, such as a misspelt one.
    pub(crate) fn add(&mut self, locale: &str, json: &str) -> Result<(), String> {
        let tag = locale.replace('_', "-");
        let is_tag = !tag.is_empty()
            && tag
                .split('-')
                .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric()));
        if !is_tag {
            return Err(format!("`{locale}` isn't a language tag, such as `vi` or `pt-BR`"));
        }
        let messages: BTreeMap<String, String> = serde_json::from_str(json)
            .map_err(|error| format!("the `{tag}` translations aren't a JSON object of messages: {error}"))?;
        if let Some(fallback) = self.catalogs.get(FALLBACK) {
            let unknown: Vec<_> = messages
                .keys()
                .filter(|key| !is_known(fallback, key))
                .map(|key| format!("`{key}`"))
                .collect();
            if !unknown.is_empty() {
                return Err(format!(
                    "the `{tag}` translations name messages that Halogen doesn't have: {}",
                    unknown.join(", "),
                ));
            }
        }
        let tag = self.find(&tag).map_or(tag, str::to_owned);
        self.catalogs.entry(tag).or_default().extend(messages);

        self.version = content_hash(serde_json::to_string(&self.catalogs).map_err(|error| error.to_string())?);
        Ok(())
    }

    /// The tag of the catalog for `requested`, such as `vi` for `vi-VN`: the catalog of the same tag,
    /// or else of its language. Tags compare case-insensitively, and `_` stands for `-`.
    pub(crate) fn negotiate(&self, requested: &str) -> Option<&str> {
        let requested = requested.trim().replace('_', "-");
        self.find(&requested)
            .or_else(|| self.find(requested.split('-').next()?))
    }

    /// The problems that keep the panel from booting: its [`locale`](crate::Panel::locale), or one of
    /// the [`locales`](crate::Panel::locales) that its user menu offers, has no messages, or the
    /// locales it offers leave its own out, so that the menu would show none of them chosen.
    pub(crate) fn locale_problems(&self, locale: &str) -> Vec<String> {
        let missing = |what: &str, tag: &str| {
            format!("{what} `{tag}` has no messages: add them with `Panel::translations(\"{tag}\", ..)`")
        };
        let mut problems = Vec::new();
        if self.negotiate(locale).is_none() {
            problems.push(missing("the panel's locale", locale));
        }
        for offered in &self.offered {
            if self.negotiate(offered).is_none() {
                problems.push(missing("the user menu's locale", offered));
            }
        }
        if let Some(own) = self.negotiate(locale)
            && !self.offered.is_empty()
            && !self.offered.iter().any(|offered| self.negotiate(offered) == Some(own))
        {
            problems.push(format!(
                "the panel's locales {:?} leave out its own locale `{locale}`: add it to `Panel::locales`",
                self.offered
            ));
        }
        problems
    }

    /// Offers `locales` in the user menu, in their order.
    pub(crate) fn offer(&mut self, locales: Vec<String>) {
        self.offered = locales;
    }

    /// The tags of the catalogs of the locales that the user menu offers, as the request's locale is
    /// named, or none when it offers fewer than two, so that a panel in one language shows no choice.
    pub(crate) fn offered(&self) -> Vec<&str> {
        match self.offered.len() {
            0 | 1 => Vec::new(),
            _ => self
                .offered
                .iter()
                .map(|offered| self.negotiate(offered).unwrap_or(offered))
                .collect(),
        }
    }

    /// The tag of the catalog of the offered locale that `requested` stands for, such as `vi` for
    /// `VI`, if the menu offers one.
    pub(crate) fn offered_locale(&self, requested: &str) -> Option<&str> {
        let tag = self.negotiate(requested)?;
        self.offered().contains(&tag).then_some(tag)
    }

    /// The tags of the locales that the panel has messages for, `en` among them.
    pub(crate) fn locales(&self) -> Vec<&str> {
        self.catalogs.keys().map(String::as_str).collect()
    }

    fn find(&self, tag: &str) -> Option<&str> {
        self.catalogs
            .keys()
            .find(|locale| locale.eq_ignore_ascii_case(tag))
            .map(String::as_str)
    }

    /// The message of `key` in `locale`, or else in `en`, or else the key itself.
    pub(crate) fn message<'a>(&'a self, locale: &str, key: &'a str) -> &'a str {
        [locale, FALLBACK]
            .into_iter()
            .find_map(|locale| self.catalogs.get(locale)?.get(key))
            .map_or(key, String::as_str)
    }

    /// The form of the plural message `key` for `count` in `locale`, or else in `en`: `key.one` for
    /// one and `key.other` for any other count, or `key.other` alone in a catalog that has no `one`
    /// form, as Vietnamese, which has no plural. The server knows no other plural rule, so a message
    /// that needs `few` or `many` is the renderer's, which picks with `Intl.PluralRules`.
    pub(crate) fn plural_message<'a>(&'a self, locale: &str, key: &'a str, count: usize) -> &'a str {
        let category = if count == 1 { "one" } else { "other" };
        let form = |locale: &str, category: &str| self.catalogs.get(locale)?.get(&format!("{key}.{category}"));
        form(locale, category)
            .or_else(|| form(locale, "other"))
            .or_else(|| form(FALLBACK, category))
            .map_or(key, String::as_str)
    }

    /// `locale`'s messages over `en`'s: the catalog that the renderer looks its messages up in.
    pub(crate) fn catalog(&self, locale: &str) -> Map<String, Value> {
        let mut catalog = Map::new();
        for locale in [FALLBACK, locale] {
            for (key, message) in self.catalogs.get(locale).into_iter().flatten() {
                catalog.insert(key.clone(), Value::String(message.clone()));
            }
        }
        catalog
    }

    /// Changes whenever a catalog does, so that a browser that kept a catalog knows when to fetch it again.
    pub(crate) fn version(&self) -> &str {
        &self.version
    }
}

/// Whether `en` has a message for `key`, or for the plural message that `key` is a form of.
fn is_known(fallback: &BTreeMap<String, String>, key: &str) -> bool {
    fallback.contains_key(key)
        || key.rsplit_once('.').is_some_and(|(base, category)| {
            PLURAL_CATEGORIES.contains(&category) && fallback.contains_key(&format!("{base}.other"))
        })
}

/// Replaces each `:name` in `message` with the value that `replacements` gives `name`, in one pass,
/// so that a value can't bring in another placeholder. An unknown `:name` stays as it is.
pub(crate) fn replace(message: &str, replacements: &[(&str, &dyn Display)]) -> String {
    let mut text = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(colon) = rest.find(':') {
        text.push_str(&rest[..colon]);
        let after = &rest[colon + 1..];
        let length = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        match replacements.iter().find(|(name, _)| *name == &after[..length]) {
            Some((_, value)) if length > 0 => {
                let _ = write!(text, "{value}");
                rest = &after[length..];
            }
            _ => {
                text.push(':');
                rest = after;
            }
        }
    }
    text.push_str(rest);
    text
}

/// The locale of the current request, as the panel's `SetLocale` middleware resolved it, or `en`
/// outside a panel's request.
pub(crate) fn locale() -> String {
    hidden(LOCALE).unwrap_or_else(|| FALLBACK.to_owned())
}

/// The hidden context value `key`, or none outside the application, such as in a unit test.
fn hidden(key: &str) -> Option<String> {
    laravel::context::Context::current()?;
    laravel::context::get_hidden(key)
}

pub(crate) fn set_locale(locale: &str) {
    laravel::context::add_hidden(LOCALE, locale);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translator() -> Translator {
        let mut translator = Translator::default();
        translator
            .add(
                "vi",
                r#"{ "resources.created": "Đã tạo.", "table.pagination.results.other": ":count" }"#,
            )
            .unwrap();
        translator
    }

    /// The string literals of `code`, but those in comments, raw strings and character literals.
    fn literals(code: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut chars = code.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '/' if chars.peek() == Some(&'/') => {
                    chars.by_ref().find(|&c| c == '\n');
                }
                'r' if {
                    let mut ahead = chars.clone();
                    ahead.find(|&c| c != '#') == Some('"')
                } =>
                {
                    let hashes = chars.by_ref().take_while(|&c| c != '"').count();
                    let end = format!("\"{}", "#".repeat(hashes));
                    let mut raw = String::new();
                    while !raw.ends_with(&end) {
                        let Some(c) = chars.next() else { break };
                        raw.push(c);
                    }
                }
                '\'' => {
                    let mut ahead = chars.clone();
                    if ahead.next() == Some('\\') {
                        chars.next();
                        chars.next();
                        chars.by_ref().find(|&c| c == '\'');
                    } else if ahead.next() == Some('\'') {
                        chars.next();
                        chars.next();
                    }
                }
                '"' => {
                    let mut literal = String::new();
                    while let Some(c) = chars.next() {
                        match c {
                            '\\' => literal.extend(chars.next()),
                            '"' => break,
                            c => literal.push(c),
                        }
                    }
                    found.push(literal);
                }
                _ => {}
            }
        }
        found
    }

    /// Every key that the crate's own code looks up, a literal in one of the catalog's namespaces such as
    /// `resources.created`, has a message in `en`: the catalog is the renderer's too, and each backend checks the keys
    /// it looks up against it.
    #[test]
    fn the_catalog_has_every_key_that_halogen_looks_up() {
        let english = &Translator::default().catalogs[FALLBACK];
        let namespaces: Vec<&str> = english.keys().filter_map(|key| key.split('.').next()).collect();
        let is_key = |literal: &str| {
            literal.contains('.')
                && !literal.ends_with(".json")
                && namespaces.contains(&literal.split('.').next().unwrap_or_default())
                && literal.split('.').all(|part| {
                    !part.is_empty()
                        && part
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                })
        };
        let mut missing = Vec::new();
        let mut directories = vec![std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))];
        while let Some(directory) = directories.pop() {
            for entry in std::fs::read_dir(&directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    directories.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs")
                    && path.file_name().is_some_and(|name| name != "tests.rs")
                {
                    let code = std::fs::read_to_string(&path).unwrap();
                    let code = code.split("#[cfg(test)]").next().unwrap_or_default();
                    for key in literals(code).into_iter().filter(|literal| is_key(literal)) {
                        if !is_known(english, &key) && !english.contains_key(&format!("{key}.other")) {
                            missing.push(format!("{}: {key}", path.display()));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "no message in the `en` catalog for {missing:#?}");
    }

    #[test]
    fn looks_messages_up_in_the_locale_then_in_english() {
        let translator = translator();
        assert_eq!(translator.message("vi", "resources.created"), "Đã tạo.");
        assert_eq!(translator.message("vi", "resources.saved"), "Saved.");
        assert_eq!(translator.message("en", "resources.created"), "Created.");
        assert_eq!(translator.message("vi", "no.such.key"), "no.such.key");
    }

    #[test]
    fn overrides_english_and_changes_the_version() {
        let mut translator = Translator::default();
        let version = translator.version().to_owned();
        translator.add("en", r#"{ "resources.created": "Added." }"#).unwrap();
        assert_eq!(translator.message("en", "resources.created"), "Added.");
        assert_ne!(translator.version(), version);
    }

    #[test]
    fn the_version_is_the_same_on_every_build() {
        let mut translator = Translator {
            catalogs: BTreeMap::new(),
            version: String::new(),
            offered: Vec::new(),
        };
        translator.add("vi", r#"{ "resources.created": "Đã tạo." }"#).unwrap();
        assert_eq!(translator.version(), "df43b6f04ab509a5");
    }

    #[test]
    fn negotiates_a_tag_or_its_language() {
        let mut translator = translator();
        translator.add("pt_BR", "{}").unwrap();
        assert_eq!(translator.negotiate("vi-VN"), Some("vi"));
        assert_eq!(translator.negotiate("VI"), Some("vi"));
        assert_eq!(translator.negotiate("pt-br"), Some("pt-BR"));
        assert_eq!(translator.negotiate("pt_BR"), Some("pt-BR"));
        assert_eq!(translator.negotiate("fr-FR"), None);
    }

    #[test]
    fn a_panel_locale_without_messages_fails_the_boot() {
        let translator = translator();
        assert!(translator.locale_problems("vi-VN").is_empty());
        assert_eq!(
            translator.locale_problems("fr"),
            ["the panel's locale `fr` has no messages: add them with `Panel::translations(\"fr\", ..)`"]
        );
    }

    #[test]
    fn the_user_menu_offers_locales_with_messages_and_the_panels_own() {
        let mut translator = translator();
        translator.offer(vec!["vi".into(), "en".into()]);
        assert!(translator.locale_problems("vi").is_empty());
        assert_eq!(translator.offered(), ["vi", "en"]);
        assert_eq!(translator.offered_locale("VI"), Some("vi"));
        assert_eq!(translator.offered_locale("en-GB"), Some("en"));

        translator.offer(vec!["en".into(), "fr".into()]);
        assert_eq!(
            translator.locale_problems("vi"),
            [
                "the user menu's locale `fr` has no messages: add them with `Panel::translations(\"fr\", ..)`",
                "the panel's locales [\"en\", \"fr\"] leave out its own locale `vi`: add it to `Panel::locales`",
            ]
        );
        assert_eq!(translator.offered_locale("vi"), None);

        translator.offer(vec!["vi".into()]);
        assert!(translator.offered().is_empty(), "one locale offers no choice");
    }

    #[test]
    fn shares_the_locales_messages_over_englishs() {
        let catalog = translator().catalog("vi");
        assert_eq!(catalog["resources.created"], "Đã tạo.");
        assert_eq!(catalog["resources.saved"], "Saved.");
        assert_eq!(catalog["layout.direction"], "ltr");
        assert_eq!(catalog.len(), Translator::default().catalog(FALLBACK).len());
    }

    #[test]
    fn rejects_a_misspelt_key() {
        assert_eq!(
            Translator::default().add("vi", r#"{ "resources.creatd": "Đã tạo." }"#),
            Err("the `vi` translations name messages that Halogen doesn't have: `resources.creatd`".to_owned())
        );
    }

    #[test]
    fn accepts_every_plural_form_of_a_plural_message() {
        Translator::default()
            .add(
                "ar",
                r#"{ "table.pagination.results.few": ":count", "layout.direction": "rtl" }"#,
            )
            .unwrap();
    }

    #[test]
    fn picks_a_plural_messages_form_for_its_count() {
        let mut translator = Translator::default();
        translator
            .add(
                "vi",
                r#"{ "imports.completed.body.other": ":count dòng đã được nhập." }"#,
            )
            .unwrap();
        let key = "imports.completed.body";
        assert_eq!(translator.plural_message(FALLBACK, key, 1), ":count row imported.");
        assert_eq!(translator.plural_message(FALLBACK, key, 2), ":count rows imported.");
        assert_eq!(translator.plural_message(FALLBACK, key, 0), ":count rows imported.");
        assert_eq!(
            translator.plural_message("vi", key, 1),
            ":count dòng đã được nhập.",
            "a language without a plural has its `other` form alone"
        );
        assert_eq!(
            translator.plural_message("vi", "exports.completed.body", 1),
            ":count row exported."
        );
    }

    #[test]
    fn rejects_a_catalog_that_isnt_an_object_of_strings() {
        let error = Translator::default()
            .add("vi", r#"{ "resources.created": 1 }"#)
            .unwrap_err();
        assert!(error.contains("aren't a JSON object of messages"), "{error}");
    }

    #[test]
    fn rejects_a_tag_that_isnt_one() {
        let error = Translator::default().add("v i", "{}").unwrap_err();
        assert!(error.starts_with("`v i` isn't a language tag"), "{error}");
    }

    #[test]
    fn replaces_placeholders_in_one_pass() {
        let message = "Deleted :deleted, skipped :skipped: :unknown at 10:30.";
        assert_eq!(
            replace(message, &[("deleted", &4), ("skipped", &":deleted")]),
            "Deleted 4, skipped :deleted: :unknown at 10:30."
        );
        assert_eq!(
            replace("Page :page of :pages", &[("page", &1), ("pages", &3)]),
            "Page 1 of 3"
        );
    }

    #[test]
    fn every_english_message_is_a_string_and_ltr() {
        let translator = Translator::default();
        assert_eq!(translator.message(FALLBACK, "layout.direction"), "ltr");
        assert!(
            translator
                .catalog(FALLBACK)
                .values()
                .all(|message| !message.as_str().unwrap_or_default().is_empty())
        );
    }
}
