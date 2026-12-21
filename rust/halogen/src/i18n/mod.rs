//! The panel's messages, looked up by key in the catalog of the request's locale, and the time zone
//! that it shows and reads dates in.
//!
//! Every text that Halogen shows, on the server or in the renderer, is a message in a catalog: a
//! flat JSON object from keys, such as `resources.created`, to messages, such as `"Created."`. A
//! message names its values as `:name`, and one that depends on a count has a form for each of the
//! locale's CLDR plural categories, under `key.one`, `key.other` and so on, which the renderer picks
//! with `Intl.PluralRules` and the server with the same rules, and which falls back to its `other`
//! form.
//!
//! Halogen ships `en` and `vi`. Every locale falls back to `en` key by key. A host adds a
//! locale, or rewords some of Halogen's messages, with
//! [`Panel::translations`](crate::Panel::translations), and the request's locale comes from
//! [`Panel::locale`](crate::Panel::locale) or [`Panel::locale_with`](crate::Panel::locale_with). A
//! panel that offers several, with [`Panel::locales`](crate::Panel::locales), lists them in the user
//! menu, where the user's choice is kept in the browser, which [`chosen_locale`] reads.
//! laravel-rust has no translation module yet (upstream ask U7), so Halogen keeps its own.
//!
//! The application's own messages, such as its labels, are a [`Catalog`] of its own, whose keys are
//! an enum's variants, which [`Panel::catalog`](crate::Panel::catalog) registers. A panel gives a
//! catalog, such as a plugin's, the application's own messages of a locale with
//! [`Panel::catalog_translations`](crate::Panel::catalog_translations).
//!
//! A field, a column, an entry or a filter that sets no label takes its column's name from the
//! panel's catalog, under `validation.attributes.<column>` as Laravel's attribute map names it, with
//! its first letter in upper case, and its validation messages name it as the label does. A column
//! that the catalog doesn't name reads as its name in words, as `first_name` reads "First name".
//!
//! The request's [`timezone`] comes from [`Panel::timezone`](crate::Panel::timezone) or
//! [`Panel::timezone_with`](crate::Panel::timezone_with), and its [`formatting_locale`], which
//! writes its numbers, amounts of money and dates, is the request's locale unless
//! [`Panel::formatting_locale`](crate::Panel::formatting_locale) or
//! [`Panel::formatting_locale_with`](crate::Panel::formatting_locale_with) picks another.

use std::collections::BTreeMap;
use std::fmt::{Display, Write};
use std::sync::{Arc, OnceLock};

use icu_plurals::{PluralCategory, PluralRules};
use laravel::http::Request;

use crate::public_file::Contents;

mod catalog;
mod format;
mod timezone;

#[cfg(test)]
pub(crate) use catalog::tests::Forge as TestCatalog;
pub use catalog::{Catalog, Label, Messages};
pub(crate) use catalog::{
    CatalogCheck, CatalogLabels, CatalogTranslations, carrying_translations, carrying_translations_through,
    problems as catalog_problems, translating,
};
pub use format::formatting_locale;
pub(crate) use format::{is_currency, set_formatting_locale, tag_problem};
pub use halogen_macros::Catalog;
pub use timezone::timezone;
pub(crate) use timezone::{UTC, set_timezone, time_zone, timezone_name, zone_problem};

pub(crate) const FALLBACK: &str = "en";

// Hidden, so that it stays out of the logs, and the jobs that the request dispatches inherit it.
const LOCALE: &str = "halogen.locale";

pub(crate) const LOCALE_COOKIE: &str = "halogen_locale";

// Laravel's attribute map: what a host calls each column, by its name, which the request also carries under it.
const ATTRIBUTES: &str = "validation.attributes.";

// What the activity log calls each event, by its name.
pub(crate) const ACTIVITY_EVENT: &str = "activity.event.";

const PLURAL_CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

// As `Intl.PluralRules` names it, so that the server and the renderer pick the same form; `other` where the rules don't
// read the locale.
pub(crate) fn plural_category(locale: &str, count: u64) -> &'static str {
    let rules = icu_locale_core::Locale::try_from_str(locale)
        .ok()
        .and_then(|locale| PluralRules::try_new_cardinal(locale.into()).ok());
    match rules.map(|rules| rules.category_for(count)) {
        Some(PluralCategory::Zero) => "zero",
        Some(PluralCategory::One) => "one",
        Some(PluralCategory::Two) => "two",
        Some(PluralCategory::Few) => "few",
        Some(PluralCategory::Many) => "many",
        Some(PluralCategory::Other) | None => "other",
    }
}

// The form of `key` for `count` among `forms`, a locale's messages, as the renderer picks it: the key's own message,
// or else its category's form, or else its `other` form.
fn counted<'a>(forms: &'a BTreeMap<String, String>, locale: &str, key: &str, count: u64) -> Option<&'a String> {
    let category = plural_category(locale, count);
    forms
        .get(key)
        .or_else(|| forms.get(&format!("{key}.{category}")))
        .or_else(|| forms.get(&format!("{key}.other")))
}

// A key's message is there in a locale when it is, or when its `other` form is.
fn has_message(forms: &BTreeMap<String, String>, key: &str) -> bool {
    forms.contains_key(key) || forms.contains_key(&format!("{key}.other"))
}

// A plural form of a key that `declared` holds, such as `rows.few` of `rows`.
fn is_form_of(key: &str, declared: impl Fn(&str) -> bool) -> bool {
    key.rsplit_once('.')
        .is_some_and(|(base, category)| PLURAL_CATEGORIES.contains(&category) && declared(base))
}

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

#[derive(Debug, Clone)]
pub(crate) struct Translator {
    catalogs: BTreeMap<String, BTreeMap<String, String>>,
    // Each locale's messages as the module that the browser loads, built for the first page in the locale.
    modules: BTreeMap<String, OnceLock<Arc<Contents>>>,
    offered: Vec<String>,
}

impl Default for Translator {
    fn default() -> Self {
        let mut translator = Self {
            catalogs: BTreeMap::new(),
            modules: BTreeMap::new(),
            offered: Vec::new(),
        };
        translator
            .add(FALLBACK, include_str!("../../resources/lang/en.json"))
            .expect("the `en` messages are a catalog");
        translator
            .add("vi", include_str!("../../resources/lang/vi.json"))
            .expect("the `vi` messages are a catalog");
        let vietnamese = &translator.catalogs["vi"];
        // Vietnamese uses the other form for every count.
        let translated = |key: &str| vietnamese.get(key).is_some_and(|message| !message.is_empty());
        for key in translator.catalogs[FALLBACK].keys() {
            assert!(
                translated(key)
                    || key
                        .strip_suffix(".one")
                        .is_some_and(|base| translated(&format!("{base}.other"))),
                "the `vi` catalog lacks `{key}`"
            );
        }
        translator
    }
}

impl Translator {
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
                .filter(|key| !is_known(fallback, key) && !is_open(key))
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
        // Every locale falls back to `en`, so a message of it changes their modules too.
        self.modules = self
            .catalogs
            .keys()
            .map(|locale| (locale.clone(), OnceLock::new()))
            .collect();
        Ok(())
    }

    pub(crate) fn negotiate(&self, requested: &str) -> Option<&str> {
        let requested = requested.trim().replace('_', "-");
        self.find(&requested)
            .or_else(|| self.find(requested.split('-').next()?))
    }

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

    pub(crate) fn offer(&mut self, locales: Vec<String>) {
        self.offered = locales;
    }

    // None for fewer than two, so that a panel in one language shows no choice.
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

    pub(crate) fn offered_locale(&self, requested: &str) -> Option<&str> {
        let tag = self.negotiate(requested)?;
        self.offered().contains(&tag).then_some(tag)
    }

    pub(crate) fn locales(&self) -> Vec<&str> {
        self.catalogs.keys().map(String::as_str).collect()
    }

    fn find(&self, tag: &str) -> Option<&str> {
        self.catalogs
            .keys()
            .find(|locale| locale.eq_ignore_ascii_case(tag))
            .map(String::as_str)
    }

    pub(crate) fn message<'a>(&'a self, locale: &str, key: &'a str) -> &'a str {
        self.lookup(locale, key).unwrap_or(key)
    }

    /// What the catalog of `locale` calls each column in Laravel's attribute map, by the column's name.
    pub(crate) fn attributes(&self, locale: &str) -> impl Iterator<Item = (&str, &str)> {
        self.find(locale)
            .and_then(|tag| self.catalogs.get(tag))
            .into_iter()
            .flatten()
            .filter_map(|(key, attribute)| Some((key.strip_prefix(ATTRIBUTES)?, attribute.as_str())))
    }

    /// `key`'s message in `locale`, or else in the fallback locale, if either has one.
    pub(crate) fn lookup(&self, locale: &str, key: &str) -> Option<&str> {
        [locale, FALLBACK]
            .into_iter()
            .find_map(|locale| self.catalogs.get(locale)?.get(key))
            .map(String::as_str)
    }

    pub(crate) fn plural_message<'a>(&'a self, locale: &str, key: &'a str, count: u64) -> &'a str {
        [locale, FALLBACK]
            .into_iter()
            .find_map(|locale| counted(self.catalogs.get(locale)?, locale, key, count))
            .map_or(key, String::as_str)
    }

    pub(crate) fn messages(&self, locale: &str) -> BTreeMap<String, String> {
        [FALLBACK, locale]
            .into_iter()
            .filter_map(|locale| self.catalogs.get(locale))
            .flatten()
            .map(|(key, message)| (key.clone(), message.clone()))
            .collect()
    }

    /// The ES module whose default export is the messages of `locale` over those of `en`, or `None` for a locale
    /// without messages.
    pub(crate) fn module(&self, locale: &str) -> Option<&Arc<Contents>> {
        let module = self.modules.get(locale)?;
        Some(module.get_or_init(|| {
            let messages = serde_json::to_string(&self.messages(locale)).expect("a map of strings is JSON");
            Arc::new(Contents::new(format!("export default {messages};\n").into_bytes()))
        }))
    }
}

// The keys that end with a name of the application's own, a column's or an event's, which Halogen can't check.
fn is_open(key: &str) -> bool {
    key.starts_with(ATTRIBUTES) || key.starts_with(ACTIVITY_EVENT)
}

fn is_known(fallback: &BTreeMap<String, String>, key: &str) -> bool {
    fallback.contains_key(key) || is_form_of(key, |base| fallback.contains_key(&format!("{base}.other")))
}

// In one pass, so that a value can't bring in another placeholder.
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

/// The locale that the panel answers the current request in, such as `vi`, in which a plugin's own values show,
/// such as a tag's name, and the fallback locale outside a request.
pub fn locale() -> String {
    hidden(LOCALE).unwrap_or_else(|| FALLBACK.to_owned())
}

fn hidden(key: &str) -> Option<String> {
    laravel::context::Context::current()?;
    laravel::context::get_hidden(key)
}

pub(crate) fn set_locale(locale: &str) {
    laravel::context::add_hidden(LOCALE, locale);
}

/// The locale that the current request's panel set, if any.
pub(crate) fn current_locale() -> Option<String> {
    hidden(LOCALE)
}

pub(crate) fn forget_locale() {
    laravel::context::forget_hidden(LOCALE);
}

/// Gives the current request the panel's attribute map in `locale` and in the fallback locale, as hidden values,
/// which [`attribute_label`] reads and the jobs that the request dispatches inherit.
pub(crate) fn share_attributes(translator: &Translator, locale: &str) {
    for tag in [locale, FALLBACK] {
        for (name, attribute) in translator.attributes(tag) {
            laravel::context::add_hidden(&format!("{ATTRIBUTES}{tag}.{name}"), attribute);
        }
    }
}

/// What the panel's catalog calls the column `name` in `locale`, or else in the fallback locale, Laravel's
/// `validation.attributes.<name>`, with its first letter in upper case, if it calls it anything.
pub(crate) fn attribute_label(locale: &str, name: &str) -> Option<String> {
    let attribute = [locale, FALLBACK]
        .into_iter()
        .find_map(|tag| hidden(&format!("{ATTRIBUTES}{tag}.{name}")))?;
    let mut chars = attribute.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

/// Runs `build` in the fallback locale, for what every request shares whichever request builds it, such as the API's
/// document.
pub(crate) fn in_fallback_locale<T>(build: impl FnOnce() -> T) -> T {
    let locale = hidden(LOCALE);
    if locale.is_some() {
        laravel::context::forget_hidden(LOCALE);
    }
    let built = build();
    if let Some(locale) = locale {
        set_locale(&locale);
    }
    built
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::Field;

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn a_label_that_nothing_sets_reads_the_panels_attribute_map(_app: laravel::Application) {
        let mut translator = Translator::default();
        translator
            .add("vi", r#"{ "validation.attributes.first_name": "tên" }"#)
            .expect("the attribute map is a panel's message");
        share_attributes(&translator, "vi");
        let first_name = Field::new("first_name", false);
        assert_eq!(
            first_name.label(),
            "First name",
            "the column's words where the locale has no entry"
        );
        set_locale("vi");
        assert_eq!(first_name.label(), "Tên");
        assert_eq!(
            first_name.field_rules().attribute(&first_name.label()),
            "tên",
            "the messages name the field as the map writes it"
        );
        assert_eq!(
            Field::new("last_name", false).label(),
            "Last name",
            "a column that the map leaves out"
        );
        let mut labelled = Field::new("first_name", false);
        labelled.set_label("Given name".into());
        assert_eq!(labelled.label(), "Given name", "a label of the field's own wins");
    }

    fn messages(translator: &Translator, locale: &str) -> BTreeMap<String, String> {
        let module = &translator.module(locale).expect("a module").plain;
        let messages = module
            .strip_prefix(b"export default ")
            .and_then(|rest| rest.strip_suffix(b";\n"));
        serde_json::from_slice(messages.expect("a default export")).expect("a map of strings")
    }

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
        let translator = Translator::default();
        assert_eq!(translator.message("vi", "resources.created"), "Đã tạo.");
        assert_eq!(translator.message("vi", "resources.saved"), "Đã lưu.");
        assert_eq!(translator.message("es", "resources.saved"), "Saved.");
        assert_eq!(translator.message("en", "resources.created"), "Created.");
        assert_eq!(translator.message("vi", "no.such.key"), "no.such.key");
    }

    #[test]
    fn rewording_english_changes_the_modules_that_fall_back_to_it() {
        let mut translator = Translator::default();
        translator.add("es", "{}").unwrap();
        let hashes =
            |translator: &Translator| ["en", "es"].map(|locale| translator.module(locale).unwrap().hash.clone());
        let before = hashes(&translator);
        translator.add("en", r#"{ "resources.saved": "Kept." }"#).unwrap();
        assert_eq!(translator.message("en", "resources.saved"), "Kept.");
        assert_eq!(messages(&translator, "es")["resources.saved"], "Kept.");
        assert_eq!(messages(&translator, "vi")["resources.saved"], "Đã lưu.");
        let after = hashes(&translator);
        assert!(
            before[0] != after[0] && before[1] != after[1],
            "{before:?} and {after:?}"
        );
    }

    // The digits are SHA-256's of the module, worked out outside this process: a hash that another process of the
    // deploy wouldn't give loads the messages again.
    #[test]
    fn a_module_is_the_same_in_every_process() {
        let mut translator = Translator {
            catalogs: BTreeMap::new(),
            modules: BTreeMap::new(),
            offered: Vec::new(),
        };
        translator.add("vi", r#"{ "resources.created": "Đã tạo." }"#).unwrap();
        let module = translator.module("vi").unwrap();
        assert_eq!(
            std::str::from_utf8(&module.plain).unwrap(),
            "export default {\"resources.created\":\"Đã tạo.\"};\n"
        );
        assert_eq!(module.hash, "964546de96076533");
    }

    #[test]
    fn negotiates_a_tag_or_its_language() {
        let mut translator = Translator::default();
        translator.add("pt_BR", "{}").unwrap();
        assert_eq!(translator.negotiate("vi-VN"), Some("vi"));
        assert_eq!(translator.negotiate("VI"), Some("vi"));
        assert_eq!(translator.negotiate("pt-br"), Some("pt-BR"));
        assert_eq!(translator.negotiate("pt_BR"), Some("pt-BR"));
        assert_eq!(translator.negotiate("fr-FR"), None);
    }

    #[test]
    fn a_panel_locale_without_messages_fails_the_boot() {
        let translator = Translator::default();
        assert!(translator.locale_problems("vi-VN").is_empty());
        assert_eq!(
            translator.locale_problems("fr"),
            ["the panel's locale `fr` has no messages: add them with `Panel::translations(\"fr\", ..)`"]
        );
    }

    #[test]
    fn the_user_menu_offers_locales_with_messages_and_the_panels_own() {
        let mut translator = Translator::default();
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
    fn a_host_rewords_one_vietnamese_message_and_keeps_the_rest() {
        let mut translator = Translator::default();
        translator.add("vi", r#"{ "resources.created": "Đã thêm." }"#).unwrap();
        assert_eq!(translator.message("vi", "resources.created"), "Đã thêm.");
        let catalog = messages(&translator, "vi");
        assert_eq!(catalog["resources.created"], "Đã thêm.");
        assert_eq!(catalog["resources.saved"], "Đã lưu.");
        assert_eq!(catalog["layout.direction"], "ltr");
        assert_eq!(catalog.len(), messages(&translator, "en").len());
        assert!(translator.module("fr").is_none());
    }

    #[test]
    fn rejects_a_misspelt_key() {
        assert_eq!(
            Translator::default().add("vi", r#"{ "resources.creatd": "Đã tạo." }"#),
            Err("the `vi` translations name messages that Halogen doesn't have: `resources.creatd`".to_owned())
        );
    }

    #[test]
    fn accepts_the_words_of_an_event_of_the_applications() {
        let mut translator = Translator::default();
        translator
            .add("vi", r#"{ "activity.event.reindexed": "Đã lập chỉ mục lại" }"#)
            .unwrap();
        let key = format!("{ACTIVITY_EVENT}reindexed");
        assert_eq!(translator.lookup("vi", &key), Some("Đã lập chỉ mục lại"));
        assert_eq!(translator.lookup("en", &key), None, "an event that `vi` alone words");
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
        assert_eq!(
            translator.plural_message("es", "exports.completed.body", 1),
            ":count row exported."
        );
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
            "Đã xuất :count dòng."
        );
    }

    #[test]
    fn picks_the_form_that_the_locales_cldr_rules_give_a_count() {
        let mut translator = Translator::default();
        let forms = r#"{
            "imports.completed.body.one": "one",
            "imports.completed.body.few": "few",
            "imports.completed.body.many": "many",
            "imports.completed.body.other": "other"
        }"#;
        translator.add("ru", forms).unwrap();
        let picked = |count| translator.plural_message("ru", "imports.completed.body", count);
        assert_eq!(
            [1, 21, 3, 24, 5, 11, 0].map(picked),
            ["one", "one", "few", "few", "many", "many", "many"]
        );
        assert_eq!(plural_category("en", 1), "one");
        assert_eq!(plural_category("ar", 0), "zero");
        assert_eq!(plural_category("not a locale", 1), "other");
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
    fn both_catalogs_hold_nonempty_messages_and_read_left_to_right() {
        let translator = Translator::default();
        assert_eq!(translator.locales(), ["en", "vi"]);
        for locale in translator.locales() {
            assert_eq!(translator.message(locale, "layout.direction"), "ltr");
            assert!(translator.catalogs[locale].values().all(|message| !message.is_empty()));
        }
    }
}
