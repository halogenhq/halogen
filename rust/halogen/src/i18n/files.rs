// Halogen's messages in the application's `lang` files, by their English text, as Laravel's own are.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use laravel::context::Context;
use laravel::lang;
use serde_json::Value;

use super::{in_locale, plural_category};

pub(super) fn translate(locale: &str, english: &str) -> Option<String> {
    Context::current()?;
    let translated = in_locale(locale, || lang::get!(english));
    (translated != english).then_some(translated)
}

/// Whether the `lang` files of the application or of a package translate the text into `locale`, if only as it is.
pub(crate) fn is_translated(locale: &str, english: &str) -> bool {
    // One that nothing translates reads as its singular.
    Context::current().is_some() && !in_locale(locale, || lang::choice!(1, "", english)).is_empty()
}

// With `:count` left for the caller to fill.
pub(super) fn translate_count(locale: &str, one: &str, other: &str, count: impl Display) -> Option<String> {
    Context::current()?;
    let translated = in_locale(locale, || lang::choice!(count, one, other, count = ":count"));
    (translated != one && translated != other).then_some(translated)
}

pub(super) fn translate_any(locale: &str, english: &BTreeMap<String, String>) -> bool {
    english.iter().any(|(key, text)| match key.strip_suffix(".other") {
        Some(_) => translate_count(locale, text, text, 2).is_some(),
        None => translate(locale, text).is_some(),
    })
}

/// The translated form of each plural category of `locale`, which the browser picks by its count. The files answer a
/// count, so each category is asked for by the largest count that it holds, which no exact form such as `=0` covers, and
/// `other` by a fraction where no whole number takes it.
pub(super) fn plural_forms(locale: &str, one: &str, other: &str) -> BTreeMap<&'static str, String> {
    let counts: BTreeMap<&str, u64> = (0..=200)
        .chain([1_000_000])
        .map(|count| (plural_category(locale, count), count))
        .collect();
    let mut forms: BTreeMap<&str, String> = counts
        .into_iter()
        .filter_map(|(category, count)| Some((category, translate_count(locale, one, other, count)?)))
        .collect();
    if !forms.contains_key("other")
        && let Some(form) = translate_count(locale, one, other, 1.5)
    {
        forms.insert("other", form);
    }
    forms
}

/// The texts that the application's own file of `locale`, or of its language, holds a translation of, those that it
/// translates as they are included.
pub(crate) fn written(locale: &str) -> BTreeSet<String> {
    let language = locale.split('-').next().unwrap_or(locale);
    let directory = laravel::config().app.base_path.join("lang");
    let files = std::fs::read_dir(directory).into_iter().flatten().flatten();
    files
        .filter(|file| {
            file.path().extension().is_some_and(|extension| extension == "json")
                && file.path().file_stem().is_some_and(|name| {
                    let name = name.to_string_lossy().replace('_', "-");
                    [locale, language]
                        .iter()
                        .any(|locale| name.eq_ignore_ascii_case(locale))
                })
        })
        .filter_map(|file| serde_json::from_slice::<BTreeMap<String, Value>>(&std::fs::read(file.path()).ok()?).ok())
        .flatten()
        .filter(|(_, translation)| translation.as_str() != Some(""))
        .map(|(text, _)| text)
        .collect()
}
