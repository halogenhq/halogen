//! The panel's messages, looked up by key in the catalog of the request's locale, and the time zone
//! that it shows and reads dates in.
//!
//! Every text that Halogen shows, on the server or in the renderer, is a message in a catalog: a
//! flat JSON object from keys, such as `resources.created`, to messages, such as `"Created"`. A
//! message names its values as `:name`, and one that depends on a count has a form for each of the
//! locale's CLDR plural categories, under `key.one`, `key.other` and so on, which the renderer picks
//! with `Intl.PluralRules` and the server with the same rules, and which falls back to its `other`
//! form.
//!
//! Halogen ships `en` and `vi`. A host adds a locale, or rewords some of Halogen's messages, with
//! [`Panel::translations`](crate::Panel::translations). A message that a locale lacks is looked up by its English
//! text in the application's `lang` files, where `halogen:lang` writes them, and else reads in English.
//!
//! The request's locale is the framework's, which the panel sets from [`Panel::locale`](crate::Panel::locale) or
//! [`Panel::locale_with`](crate::Panel::locale_with), so the application's own `lang::get!`, its mail and the jobs
//! that the request dispatches read in it too. A panel that offers several, with
//! [`Panel::locales`](crate::Panel::locales), lists them in the user menu, where the user's choice is kept in the
//! browser, which [`chosen_locale`] reads.
//!
//! The words that a host gives a builder are [`Label`]s, which each request reads from the application's `lang`
//! files, and `halogen:doctor` lists those that a panel's locale lacks.
//!
//! A field, a column, an entry or a filter that sets no label takes its column's name from the
//! panel's catalog, under `validation.attributes.<column>` as Laravel's attribute map names it, with
//! its first letter in upper case, and its validation messages name it as the label does. A column
//! that the catalog doesn't name reads as its name in words, as `first_name` reads "First name", which the
//! application's `lang` files may translate.
//!
//! The request's [`timezone`] comes from [`Panel::timezone`](crate::Panel::timezone) or
//! [`Panel::timezone_with`](crate::Panel::timezone_with), and its [`formatting_locale`], which
//! writes its numbers, amounts of money and dates, is the request's locale unless
//! [`Panel::formatting_locale`](crate::Panel::formatting_locale) or
//! [`Panel::formatting_locale_with`](crate::Panel::formatting_locale_with) picks another.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Write};
use std::sync::{Arc, OnceLock};

use icu_plurals::{PluralCategory, PluralRules};
use laravel::http::Request;
use laravel::str::Str;

use crate::public_file::Contents;

mod files;
mod format;
mod label;
mod timezone;

pub(crate) use files::{is_translated, written};
pub use format::formatting_locale;
pub(crate) use format::{currency_of, is_currency, set_formatting_locale, tag_of};
pub use label::Label;
pub(crate) use label::{KeyLabels, untranslated};
pub use timezone::timezone;
pub(crate) use timezone::{UTC, set_timezone, time_zone, timezone_name, zone_problem};

pub(crate) const FALLBACK: &str = "en";

pub(crate) const LOCALE_COOKIE: &str = "halogen_locale";

// Laravel's attribute map: what a host calls each column, by its name, which the request also carries under it.
const ATTRIBUTES: &str = "validation.attributes.";

// What the activity log calls each event, by its name.
pub(crate) const ACTIVITY_EVENT: &str = "activity.event.";

pub(crate) const PLURAL_CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

// As `Intl.PluralRules` names it, so that the server and the renderer pick the same form; `other` where the rules don't
// read the locale.
pub(crate) fn plural_category(locale: &str, count: u64) -> &'static str {
    let rules = icu_locale_core::Locale::try_from_str(locale)
        .ok()
        .and_then(|locale| PluralRules::try_new_cardinal(locale.into()).ok());
    rules.map_or("other", |rules| category_name(rules.category_for(count)))
}

/// The plural categories that `locale` counts in, in the order of `PLURAL_CATEGORIES`.
pub(crate) fn plural_categories(locale: &str) -> Vec<&'static str> {
    let rules = icu_locale_core::Locale::try_from_str(&locale.replace('_', "-"))
        .ok()
        .and_then(|locale| PluralRules::try_new_cardinal(locale.into()).ok());
    let Some(rules) = rules else {
        return vec!["other"];
    };
    let used: Vec<&str> = rules.categories().map(category_name).collect();
    PLURAL_CATEGORIES
        .into_iter()
        .filter(|category| used.contains(category))
        .collect()
}

fn category_name(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

/// Whether Halogen ships its own messages in `locale`.
pub(crate) fn is_shipped(locale: &str) -> bool {
    Translator::default().negotiate(locale).is_some()
}

/// Halogen's messages in English, as the `lang` files key them, each with whether it depends on a count.
pub(crate) fn english_texts() -> BTreeMap<String, bool> {
    let translator = Translator::default();
    let english = translator.english();
    let mut texts = BTreeMap::new();
    for (key, text) in english {
        let base = key.rsplit_once('.').map_or("", |(base, _)| base);
        let is_form = is_form_of(key, |known| known == base) && plural_of(english, base).is_some();
        if !is_form || key.ends_with(".other") {
            // A text may be one message with a count and another without.
            *texts.entry(text.clone()).or_default() |= is_form;
        }
    }
    texts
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
                    "the `{tag}` translations name messages that Halogen doesn't have, so correct or remove them: {}",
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

    /// Lets the panel show `locale` when no catalog holds it or its language, whose messages the application's `lang`
    /// files may have.
    pub(crate) fn declare(&mut self, locale: &str) {
        if self.negotiate(locale).is_none() {
            self.catalogs.insert(locale.to_owned(), BTreeMap::new());
            self.modules.insert(locale.to_owned(), OnceLock::new());
        }
    }

    pub(crate) fn negotiate(&self, requested: &str) -> Option<&str> {
        let requested = requested.trim().replace('_', "-");
        self.find(&requested)
            .or_else(|| self.find(requested.split('-').next()?))
    }

    /// The locales of the panel that read in English, since neither a catalog nor the application's `lang` files have
    /// their messages.
    pub(crate) fn wordless(&self, locale: &str) -> Vec<String> {
        let shown: BTreeSet<&str> = self
            .offered
            .iter()
            .map(String::as_str)
            .chain([locale])
            .filter_map(|locale| self.negotiate(locale))
            .collect();
        shown
            .into_iter()
            .filter(|tag| {
                self.of(tag).all(|(_, messages)| messages.is_empty()) && !files::translate_any(tag, self.english())
            })
            .map(|tag| {
                let file = tag.replace('-', "_");
                format!(
                    "The panel's locale `{tag}` has no messages: add them to `lang/{file}.json` with `halogen:lang \
                     {file}`, or with `Panel::translations(\"{tag}\", ..)`."
                )
            })
            .collect()
    }

    /// The translations of Halogen's messages that lost a placeholder of the English, whose value the user then
    /// doesn't see.
    pub(crate) fn misfilled(&self) -> Vec<String> {
        let english = self.english();
        let mut found = BTreeSet::new();
        for locale in self.locales().into_iter().filter(|locale| *locale != FALLBACK) {
            for (key, message) in self.messages(locale) {
                let form = key.rsplit_once('.').filter(|_| is_form_of(&key, |_| true));
                let Some(text) = english
                    .get(&key)
                    .or_else(|| english.get(&format!("{}.other", form?.0)))
                    .filter(|text| **text != message)
                else {
                    continue;
                };
                // A validation message may begin with its `:Attribute`, as Laravel's do.
                let named = placeholders(&if key.starts_with("validation.") {
                    message.to_lowercase()
                } else {
                    message.clone()
                });
                // "One reply" says its count.
                let spells_count = form.is_some_and(|(_, category)| ["zero", "one", "two"].contains(&category));
                let lost: Vec<String> = placeholders(text)
                    .into_iter()
                    .filter(|name| !named.contains(name) && !(spells_count && name == "count"))
                    .map(|name| format!("`:{name}`"))
                    .collect();
                if !lost.is_empty() {
                    found.insert(format!(
                        "The `{locale}` translation of \"{text}\" lacks {}: \"{message}\".",
                        lost.join(", "),
                    ));
                }
            }
        }
        found.into_iter().collect()
    }

    pub(crate) fn offer_problem(&self, locale: &str) -> Option<String> {
        let own = self.negotiate(locale)?;
        let is_left_out =
            !self.offered.is_empty() && !self.offered.iter().any(|offered| self.negotiate(offered) == Some(own));
        is_left_out.then(|| {
            format!(
                "the panel's locales {:?} leave out its own locale `{locale}`: add it to `Panel::locales`",
                self.offered
            )
        })
    }

    pub(crate) fn offer(&mut self, locales: Vec<String>) {
        for locale in &locales {
            self.declare(locale);
        }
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

    fn english(&self) -> &BTreeMap<String, String> {
        static NONE: BTreeMap<String, String> = BTreeMap::new();
        self.catalogs.get(FALLBACK).unwrap_or(&NONE)
    }

    /// The catalogs that `locale` reads its messages from before English: its own, then its language's.
    fn of<'a>(&'a self, locale: &str) -> impl Iterator<Item = (&'a str, &'a BTreeMap<String, String>)> + use<'a> {
        let language = locale.split('-').next().filter(|language| *language != locale);
        [Some(locale), language]
            .map(|tag| tag.and_then(|tag| self.find(tag)))
            .into_iter()
            .flatten()
            .map(|tag| (tag, &self.catalogs[tag]))
    }

    pub(crate) fn message(&self, locale: &str, key: &str) -> String {
        self.lookup(locale, key).map_or_else(|| key.to_owned(), Cow::into_owned)
    }

    /// What the catalog of `locale` calls each column in Laravel's attribute map, by the column's name.
    pub(crate) fn attributes(&self, locale: &str) -> impl Iterator<Item = (&str, &str)> {
        self.find(locale)
            .and_then(|tag| self.catalogs.get(tag))
            .into_iter()
            .flatten()
            .filter_map(|(key, attribute)| Some((key.strip_prefix(ATTRIBUTES)?, attribute.as_str())))
    }

    /// `key`'s message in `locale`: the catalogs', or else the application's `lang` files' of its English text, or else
    /// that text, if there is one.
    pub(crate) fn lookup(&self, locale: &str, key: &str) -> Option<Cow<'_, str>> {
        if let Some(message) = self.of(locale).find_map(|(_, messages)| messages.get(key)) {
            return Some(Cow::Borrowed(message.as_str()));
        }
        let english = self.english().get(key)?;
        Some(files::translate(locale, english).map_or(Cow::Borrowed(english.as_str()), Cow::Owned))
    }

    pub(crate) fn plural_message(&self, locale: &str, key: &str, count: u64) -> String {
        if let Some(message) = self
            .of(locale)
            .find_map(|(tag, messages)| counted(messages, tag, key, count))
        {
            return message.clone();
        }
        let english = self.english();
        plural_of(english, key)
            .and_then(|(one, other)| files::translate_count(locale, one, other, count))
            .or_else(|| counted(english, FALLBACK, key, count).cloned())
            .unwrap_or_else(|| key.to_owned())
    }

    /// Every message of `locale`, those that it lacks in English.
    pub(crate) fn messages(&self, locale: &str) -> BTreeMap<String, String> {
        let english = self.english();
        let mut messages = english.clone();
        let mut own = BTreeMap::new();
        for (_, held) in self.of(locale) {
            for (key, message) in held {
                own.entry(key).or_insert(message);
            }
        }
        for (key, text) in english {
            let base = key.rsplit_once('.').map_or("", |(base, _)| base);
            match plural_of(english, base).filter(|_| is_form_of(key, |known| known == base)) {
                None if !own.contains_key(key) => {
                    if let Some(translated) = files::translate(locale, text) {
                        messages.insert(key.clone(), translated);
                    }
                }
                Some((one, other))
                    if key.ends_with(".other") && !own.keys().any(|form| is_form_of(form, |known| known == base)) =>
                {
                    for (category, form) in files::plural_forms(locale, one, other) {
                        messages.insert(format!("{base}.{category}"), form);
                    }
                }
                _ => {}
            }
        }
        messages.extend(own.into_iter().map(|(key, message)| (key.clone(), message.clone())));
        messages
    }

    /// The ES module whose default export is the messages of `locale` over those of `en`, or `None` for a locale that
    /// the panel doesn't show.
    pub(crate) fn module(&self, locale: &str) -> Option<&Arc<Contents>> {
        let module = self.modules.get(locale)?;
        Some(module.get_or_init(|| {
            let messages = serde_json::to_string(&self.messages(locale)).expect("a map of strings is JSON");
            Arc::new(Contents::new(format!("export default {messages};\n").into_bytes()))
        }))
    }
}

// The English singular and plural of the counted message `key`.
fn plural_of<'a>(english: &'a BTreeMap<String, String>, key: &str) -> Option<(&'a str, &'a str)> {
    let other = english.get(&format!("{key}.other"))?;
    let one = english.get(&format!("{key}.one")).unwrap_or(other);
    Some((one, other))
}

// The keys that end with a name of the application's own, a column's or an event's, which Halogen can't check.
fn is_open(key: &str) -> bool {
    key.starts_with(ATTRIBUTES) || key.starts_with(ACTIVITY_EVENT)
}

fn is_known(fallback: &BTreeMap<String, String>, key: &str) -> bool {
    fallback.contains_key(key) || is_form_of(key, |base| fallback.contains_key(&format!("{base}.other")))
}

fn placeholders(message: &str) -> BTreeSet<String> {
    message
        .split(':')
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .filter(|name: &String| !name.is_empty())
        .collect()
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

/// The locale of the current request, command or job, as the BCP 47 tag that `Intl` reads, such as `vi` or `pt-BR`: the
/// one that the panel or `lang::set_locale` chose, or `APP_LOCALE`. A plugin's own values show in it, such as a tag's
/// name.
pub fn locale() -> String {
    if laravel::context::Context::current().is_none() {
        return FALLBACK.to_owned();
    }
    laravel::lang::locale().replace('_', "-")
}

fn hidden(key: &str) -> Option<String> {
    laravel::context::Context::current()?;
    laravel::context::get_hidden(key)
}

pub(crate) fn set_locale(locale: &str) {
    laravel::lang::set_locale(locale);
}

/// Runs `work` in `locale`, then puts back the locale that the context had.
pub(crate) fn in_locale<T>(locale: &str, work: impl FnOnce() -> T) -> T {
    if laravel::context::Context::current().is_none() {
        return work();
    }
    let before = laravel::lang::locale();
    if before == locale {
        return work();
    }
    laravel::lang::set_locale(locale);
    let done = work();
    laravel::lang::set_locale(before);
    done
}

/// As [`in_locale`], for work that awaits.
pub(crate) async fn within_locale<T>(locale: &str, work: impl Future<Output = T>) -> T {
    if laravel::context::Context::current().is_none() {
        return work.await;
    }
    let before = laravel::lang::locale();
    laravel::lang::set_locale(locale);
    let done = work.await;
    laravel::lang::set_locale(before);
    done
}

/// Gives the current request the panel's attribute map in `locale`, its language and the fallback locale, as hidden values,
/// which [`attribute_label`] reads and the jobs that the request dispatches inherit.
pub(crate) fn share_attributes(translator: &Translator, locale: &str) {
    let language = locale.split('-').next().unwrap_or(locale);
    for tag in [locale, language, FALLBACK] {
        for (name, attribute) in translator.attributes(tag) {
            laravel::context::add_hidden(&format!("{ATTRIBUTES}{tag}.{name}"), attribute);
        }
    }
}

/// Runs `work` with the panel's attribute map in `locale`, which the next panel that a command reads doesn't get.
pub(crate) fn with_attributes<T>(translator: &Translator, locale: &str, work: impl FnOnce() -> T) -> T {
    share_attributes(translator, locale);
    let done = work();
    let language = locale.split('-').next().unwrap_or(locale);
    for tag in [locale, language, FALLBACK] {
        for (name, _) in translator.attributes(tag) {
            laravel::context::forget_hidden(&format!("{ATTRIBUTES}{tag}.{name}"));
        }
    }
    done
}

/// What the panel's catalogs call the column `name` in `locale` or its language, Laravel's
/// `validation.attributes.<name>`, with its first letter in upper case, if they call it anything.
pub(crate) fn attribute_label(locale: &str, name: &str) -> Option<String> {
    let language = locale.split('-').next().unwrap_or(locale);
    let attribute = [locale, language]
        .into_iter()
        .find_map(|tag| hidden(&format!("{ATTRIBUTES}{tag}.{name}")))?;
    (!attribute.is_empty()).then(|| attribute.upper_first())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::form::Field;

    /// An application whose `lang/vi.json` words a few labels.
    pub(crate) fn localized() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/localized"))
            .create()
    }

    #[laravel::test(app = localized)]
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
            "Họ",
            "a column that the map leaves out reads the lang files"
        );
        let mut labelled = Field::new("first_name", false);
        labelled.set_label("Given name".into());
        assert_eq!(labelled.label(), "Given name", "a label of the field's own wins");
    }

    #[laravel::test(app = localized)]
    fn a_column_that_the_attribute_map_words_has_a_translation(_app: laravel::Application) {
        let mut translator = Translator::default();
        translator
            .add("vi", r#"{ "validation.attributes.stage": "giai đoạn" }"#)
            .expect("the attribute map is a panel's message");
        let stage = Field::new("stage", false);
        let missing = || in_locale("vi", || untranslated(|| drop(stage.label())));
        assert!(with_attributes(&translator, "vi", missing).is_empty());
        assert_eq!(
            missing().into_iter().collect::<Vec<_>>(),
            ["Stage"],
            "another panel's map doesn't count"
        );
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
        assert_eq!(translator.message("vi", "resources.created"), "Đã tạo");
        assert_eq!(translator.message("vi", "resources.saved"), "Đã lưu");
        assert_eq!(translator.message("es", "resources.saved"), "Saved");
        assert_eq!(translator.message("en", "resources.created"), "Created");
        assert_eq!(translator.message("vi", "no.such.key"), "no.such.key");
    }

    #[laravel::test(app = localized)]
    fn a_locale_reads_the_messages_that_no_catalog_has_from_the_applications_files(_app: laravel::Application) {
        let mut translator = Translator::default();
        assert_eq!(translator.negotiate("ru"), None, "a locale that the panel doesn't name");
        translator.declare("ru");
        assert!(translator.wordless("ru").is_empty());
        assert_eq!(translator.message("ru", "resources.created"), "Создано.");
        assert_eq!(translator.message("ru", "resources.saved"), "Saved");
        let key = "imports.completed.body";
        assert_eq!(
            [1, 3, 5].map(|count| translator.plural_message("ru", key, count)),
            [":count строка.", ":count строки.", ":count строк."]
        );
        let catalog = messages(&translator, "ru");
        assert_eq!(catalog["resources.created"], "Создано.");
        assert_eq!(catalog["resources.saved"], "Saved");
        assert_eq!(
            ["one", "few", "many", "other"]
                .map(|category| catalog.get(&format!("{key}.{category}")).map(String::as_str)),
            [
                Some(":count строка."),
                Some(":count строки."),
                Some(":count строк."),
                Some(":count строки")
            ],
            "each form that the browser picks"
        );
        translator.add("ru", r#"{ "resources.created": "Готово." }"#).unwrap();
        assert_eq!(
            translator.message("ru", "resources.created"),
            "Готово.",
            "the panel's own come first"
        );
        assert_eq!(
            translator.message("ru", "resources.notifications.deleted"),
            "Удалено: :label"
        );
    }

    #[laravel::test(app = localized)]
    fn the_locale_is_the_frameworks_as_a_tag(_app: laravel::Application) {
        assert_eq!(locale(), "en");
        laravel::lang::set_locale("pt_BR");
        assert_eq!(locale(), "pt-BR");
        assert_eq!(in_locale("vi", locale), "vi");
        assert_eq!(locale(), "pt-BR");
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
        assert_eq!(messages(&translator, "vi")["resources.saved"], "Đã lưu");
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
        translator.add("vi", r#"{ "resources.created": "Đã tạo" }"#).unwrap();
        let module = translator.module("vi").unwrap();
        assert_eq!(
            std::str::from_utf8(&module.plain).unwrap(),
            "export default {\"resources.created\":\"Đã tạo\"};\n"
        );
        assert_eq!(module.hash, "0eac3fb997105b2d");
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

    #[laravel::test(app = localized)]
    fn a_locale_without_messages_reads_in_english_and_is_named(_app: laravel::Application) {
        let mut translator = Translator::default();
        assert!(translator.wordless("vi-VN").is_empty());
        translator.declare("pt-BR");
        translator.offer(vec!["en".into(), "pt-BR".into()]);
        assert_eq!(translator.message("pt-BR", "resources.created"), "Created");
        assert_eq!(
            translator.wordless("pt-BR"),
            [
                "The panel's locale `pt-BR` has no messages: add them to `lang/pt_BR.json` with `halogen:lang pt_BR`, \
                 or with `Panel::translations(\"pt-BR\", ..)`."
            ]
        );
        translator.add("pt", r#"{ "resources.created": "Criado." }"#).unwrap();
        assert!(translator.wordless("pt-BR").is_empty(), "its language's messages");
    }

    #[test]
    fn a_translation_that_lost_a_placeholder_is_named() {
        let mut translator = Translator::default();
        assert!(translator.misfilled().is_empty(), "the messages that Halogen ships");
        translator
            .add(
                "es",
                r#"{
                    "layout.back": "Volver a :titulo",
                    "layout.environment": "Entorno: :name",
                    "controls.results.one": "Un resultado",
                    "controls.results.many": "Muchos resultados",
                    "validation.unique": ":Attribute ya existe.",
                    "validation.attributes.name": "nombre"
                }"#,
            )
            .unwrap();
        assert_eq!(
            translator.misfilled(),
            [
                "The `es` translation of \":count results\" lacks `:count`: \"Muchos resultados\".",
                "The `es` translation of \"Back to :title\" lacks `:title`: \"Volver a :titulo\".",
            ]
        );
    }

    #[test]
    fn the_user_menu_offers_the_panels_own_locale() {
        let mut translator = Translator::default();
        translator.offer(vec!["vi".into(), "en".into()]);
        assert_eq!(translator.offer_problem("vi"), None);
        assert_eq!(translator.offered(), ["vi", "en"]);
        assert_eq!(translator.offered_locale("VI"), Some("vi"));
        assert_eq!(translator.offered_locale("en-GB"), Some("en"));

        translator.offer(vec!["en".into(), "fr".into()]);
        assert_eq!(translator.offered_locale("fr"), Some("fr"), "without messages too");
        assert_eq!(
            translator.offer_problem("vi").as_deref(),
            Some("the panel's locales [\"en\", \"fr\"] leave out its own locale `vi`: add it to `Panel::locales`")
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
        assert_eq!(catalog["resources.saved"], "Đã lưu");
        assert_eq!(catalog["layout.direction"], "ltr");
        assert_eq!(catalog.len(), messages(&translator, "en").len());
        assert!(translator.module("fr").is_none());
    }

    #[test]
    fn rejects_a_misspelt_key() {
        assert_eq!(
            Translator::default().add("vi", r#"{ "resources.creatd": "Đã tạo" }"#),
            Err("the `vi` translations name messages that Halogen doesn't have, so correct or remove them: `resources.creatd`".to_owned())
        );
    }

    #[test]
    fn accepts_the_words_of_an_event_of_the_applications() {
        let mut translator = Translator::default();
        translator
            .add("vi", r#"{ "activity.event.reindexed": "Đã lập chỉ mục lại" }"#)
            .unwrap();
        let key = format!("{ACTIVITY_EVENT}reindexed");
        assert_eq!(translator.lookup("vi", &key).as_deref(), Some("Đã lập chỉ mục lại"));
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
            ":count row exported"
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
            "Đã xuất :count dòng"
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
