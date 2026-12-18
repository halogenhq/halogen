use std::any::TypeId;
use std::sync::{Arc, OnceLock};

use laravel::context::Context;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::{Field, FormSpec};
use crate::i18n::{self, Label};
use crate::schema::{ContentLocale, FormLocales, RECORD_LOCALES};

// Hidden, as the locale is, and the jobs that the request dispatches inherit them.
const CONTENT_LOCALES: &str = "halogen.content_locales";
const SHOWN_LOCALE: &str = "halogen.content_locale";

// The request's own, since a driver isn't data that a job could carry.
type RequestDriver = Arc<OnceLock<Arc<dyn TranslationDriver>>>;

async fn request_driver() -> Option<RequestDriver> {
    Context::current()?;
    Some(laravel::once_for((), |()| async { RequestDriver::default() }).await)
}

/// The value that a translatable field's column holds in one content locale, and the locale that
/// holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Translation {
    /// The value.
    pub value: Value,
    /// The locale that holds it: the one asked for, or the one that the driver fell back to.
    pub locale: String,
}

/// Reads and writes a translatable field's column, a JSON object from content locale to value. A
/// plugin implements it over its translations package and hands it to
/// [`Panel::translation_driver`](crate::Panel::translation_driver), so that Halogen names no
/// package. Each method takes its locale, since laravel-rust keeps none of its own.
pub trait TranslationDriver: Send + Sync + 'static {
    /// Whether `column` of the model `model` holds translations, which the boot asks of each
    /// translatable field.
    fn is_translatable(&self, model: TypeId, column: &str) -> bool;

    /// What `translations`, the column's value, holds in `locale`, or with `fallback` in the
    /// locale that the package falls back to. `None` when neither holds a value.
    fn get_translation(&self, translations: &Value, locale: &str, fallback: bool) -> Option<Translation>;

    /// Sets `locale`'s value in `translations` to `value`.
    ///
    /// # Errors
    ///
    /// When the package refuses the value.
    fn set_translation(&self, translations: &mut Value, locale: &str, value: Value) -> laravel::Result<()>;

    /// Removes `locale`'s value from `translations`.
    ///
    /// # Errors
    ///
    /// When the package can't change the value.
    fn forget_translation(&self, translations: &mut Value, locale: &str) -> laravel::Result<()>;

    /// The locale that a read with the fallback falls back to, which a list's search looks in beside
    /// the shown one, or `None` when reads don't fall back.
    fn fallback_locale(&self) -> Option<&str>;
}

#[derive(Debug, Clone)]
pub(crate) struct ContentLocaleSpec {
    pub(crate) code: String,
    pub(crate) label: Label,
}

/// The panel's content locales as the request sees them: each labelled in its locale, and the
/// one that a form shows first, the request's own locale when the panel lists it. The one that the
/// request's tables and infolists show is `asked`, its `?locale=`, when the panel lists it, else
/// that first one. `driver` reads their values.
pub(crate) async fn share(
    locales: &[ContentLocaleSpec],
    asked: Option<&str>,
    driver: Option<&Arc<dyn TranslationDriver>>,
) {
    if locales.is_empty() {
        return;
    }
    let available: Vec<ContentLocale> = locales
        .iter()
        .map(|locale| ContentLocale {
            code: locale.code.clone(),
            label: locale.label.text(),
        })
        .collect();
    let codes: Vec<&str> = available.iter().map(|locale| locale.code.as_str()).collect();
    let active = active(&codes, &i18n::locale()).to_owned();
    let shown = asked
        .and_then(|asked| codes.iter().find(|code| code.eq_ignore_ascii_case(asked)))
        .map_or_else(|| active.clone(), |code| (*code).to_owned());
    laravel::context::add_hidden(CONTENT_LOCALES, FormLocales { available, active });
    laravel::context::add_hidden(SHOWN_LOCALE, shown);
    if let (Some(driver), Some(shared)) = (driver, request_driver().await) {
        let _ = shared.set(Arc::clone(driver));
    }
}

/// The `?locale=` of a request's query string.
pub(crate) fn asked_locale(query: &str) -> Option<String> {
    form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == "locale")
        .map(|(_, value)| value.into_owned())
}

pub(crate) fn current() -> Option<FormLocales> {
    Context::current().and_then(|_| laravel::context::get_hidden(CONTENT_LOCALES))
}

/// The content locale that the request's tables and infolists show.
pub(crate) fn shown() -> Option<String> {
    Context::current().and_then(|_| laravel::context::get_hidden(SHOWN_LOCALE))
}

/// The panel's translation driver, in a request of a panel that has one.
pub(crate) async fn driver() -> Option<Arc<dyn TranslationDriver>> {
    request_driver().await?.get().cloned()
}

/// Puts in `values` the value of each of `names` in the request's content locale, as [`translate`]
/// does, in a request of a panel with a translation driver.
pub(crate) async fn translate_shown(values: &mut Map<String, Value>, names: &[&str]) {
    if names.is_empty() {
        return;
    }
    if let (Some(driver), Some(locale)) = (driver().await, shown()) {
        translate(values, names, &*driver, &locale);
    }
}

/// The locales whose values a search of a translatable column looks in: the shown one, then the
/// driver's fallback.
pub(crate) async fn searched_locales() -> Vec<String> {
    let mut locales: Vec<String> = shown().into_iter().collect();
    if let Some(fallback) = driver().await.as_deref().and_then(TranslationDriver::fallback_locale)
        && current().is_some_and(|known| known.available.iter().any(|locale| locale.code == fallback))
        && !locales.iter().any(|locale| locale == fallback)
    {
        locales.push(fallback.to_owned());
    }
    locales
}

/// Puts in `values`, a row's or an infolist's, the value of each of `names` in `locale`, as `driver`
/// reads it with its fallback, and under [`RECORD_LOCALES`] the locale that gave each value that
/// came from the fallback.
pub(crate) fn translate(values: &mut Map<String, Value>, names: &[&str], driver: &dyn TranslationDriver, locale: &str) {
    let mut fallbacks = Map::new();
    for name in names {
        let Some(value) = values.get_mut(*name) else {
            continue;
        };
        *value = match driver.get_translation(value, locale, true) {
            Some(translation) => {
                if translation.locale != locale {
                    fallbacks.insert((*name).to_owned(), Value::String(translation.locale));
                }
                translation.value
            }
            None => Value::Null,
        };
    }
    if !fallbacks.is_empty() {
        values.insert(RECORD_LOCALES.into(), Value::Object(fallbacks));
    }
}

/// The locale whose value an expression reads, and the one that a field requires unless it names
/// others: the panel's first.
pub(crate) fn first() -> Option<String> {
    current().and_then(|locales| locales.available.into_iter().next().map(|locale| locale.code))
}

pub(crate) fn codes() -> Vec<String> {
    current().map_or_else(Vec::new, |locales| {
        locales.available.into_iter().map(|locale| locale.code).collect()
    })
}

// The request's locale when the panel lists it, else its language's, else the panel's first.
fn active<'a>(codes: &[&'a str], locale: &str) -> &'a str {
    let language = |tag: &str| tag.split(['-', '_']).next().unwrap_or(tag).to_ascii_lowercase();
    codes
        .iter()
        .find(|code| code.eq_ignore_ascii_case(locale))
        .or_else(|| codes.iter().find(|code| language(code) == language(locale)))
        .or_else(|| codes.first())
        .copied()
        .unwrap_or_default()
}

pub(crate) fn translatable_names<'a>(fields: impl IntoIterator<Item = &'a Field>) -> Vec<&'static str> {
    fields
        .into_iter()
        .filter(|field| field.is_translatable())
        .map(Field::name)
        .collect()
}

/// `values` as an expression reads them: each translatable field's value in the panel's first
/// content locale.
pub(crate) fn expression_values<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &Map<String, Value>,
) -> Option<Map<String, Value>> {
    let names = translatable_names(fields);
    if names.is_empty() {
        return None;
    }
    Some(crate::schema::in_locale(values, &names, &first().unwrap_or_default()))
}

impl FormSpec {
    /// Whether a field of the form keeps a value for each content locale.
    pub(crate) fn has_translatable(&self) -> bool {
        self.fields().any(Field::is_translatable)
    }

    // An edit sends the locales that it changes: those that its map leaves out keep the record's values, so that the
    // required ones pass and the write keeps them.
    pub(crate) fn fill_translations(&self, input: &mut Map<String, Value>, record: Option<&Map<String, Value>>) {
        let Some(record) = record else { return };
        for field in self.fields().filter(|field| field.is_translatable()) {
            let (Some(Value::Object(sent)), Some(Value::Object(stored))) =
                (input.get_mut(field.name()), record.get(field.name()))
            else {
                continue;
            };
            for (locale, value) in stored {
                if !sent.contains_key(locale) {
                    sent.insert(locale.clone(), value.clone());
                }
            }
        }
    }

    // A value that isn't a map of locales is no translatable field's.
    pub(crate) fn check_translations(&self, input: &Map<String, Value>, errors: &mut InvalidInput) {
        for field in self.fields().filter(|field| field.is_translatable()) {
            if let Some(value) = input.get(field.name())
                && !matches!(value, Value::Object(_) | Value::Null)
            {
                let label = field.field_rules().attribute(&field.label());
                errors.add(field.name(), format!("The {label} field is invalid."));
            }
        }
    }

    /// Writes each translatable field's valid values over what `record` stores through `driver`:
    /// the value of each of `locales`, the panel's, a blank one removing the locale, and the
    /// locales that the panel doesn't list as they are.
    pub(crate) fn write_translations(
        &self,
        input: &mut Map<String, Value>,
        record: Option<&Map<String, Value>>,
        driver: &dyn TranslationDriver,
        locales: &[String],
    ) -> laravel::Result<()> {
        for field in self.fields().filter(|field| field.is_translatable()) {
            let Some(sent) = input.get_mut(field.name()) else {
                continue;
            };
            let mut written = match record.and_then(|record| record.get(field.name())) {
                Some(stored @ Value::Object(_)) => stored.clone(),
                _ => Value::Object(Map::new()),
            };
            let Value::Object(mut sent_map) = sent.take() else {
                *sent = written;
                continue;
            };
            for locale in locales {
                match sent_map.remove(locale) {
                    Some(value) if !is_blank(&value) => driver.set_translation(&mut written, locale, value)?,
                    Some(_) => driver.forget_translation(&mut written, locale)?,
                    None => {}
                }
            }
            *sent = written;
        }
        Ok(())
    }
}

pub(crate) fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        _ => false,
    }
}

/// A translatable field, column or entry of a resource, which the boot checks.
pub(crate) struct Translated<'a> {
    /// Who declares it, as "`products`'s form".
    pub(crate) owner: String,
    pub(crate) model: TypeId,
    pub(crate) name: &'static str,
    pub(crate) required_locales: &'a [String],
}

/// Why the panel's content locales or a translatable field, column or entry can't work, which the
/// panel reports as it boots.
pub(crate) fn problems(
    locales: &[ContentLocaleSpec],
    driver: Option<&dyn TranslationDriver>,
    translated: &[Translated<'_>],
) -> Vec<String> {
    let mut problems = Vec::new();
    for (position, locale) in locales.iter().enumerate() {
        if let Some(problem) = i18n::tag_problem(&locale.code) {
            problems.push(format!("the panel's content locales: {problem}"));
        }
        if locales[..position]
            .iter()
            .any(|other| other.code.eq_ignore_ascii_case(&locale.code))
        {
            problems.push(format!(
                "the panel names the content locale `{}` twice: name each once",
                locale.code
            ));
        }
        if locale.label.words().is_some_and(|words| words.trim().is_empty()) {
            problems.push(format!(
                "the panel's content locale `{}` has no label: name it, as `content_locale(\"{}\", \"English\")`",
                locale.code, locale.code
            ));
        }
    }
    let Some(Translated { owner, name, .. }) = translated.first() else {
        return problems;
    };
    if locales.is_empty() {
        problems.push(format!(
            "{owner}'s `{name}` is translatable, and the panel names no content locale: name each with \
             `Panel::content_locale(\"en\", \"English\")`"
        ));
    }
    let Some(driver) = driver else {
        problems.push(format!(
            "{owner}'s `{name}` is translatable, and the panel has no translation driver to read and write its \
             values: install a translations plugin, or give one with `Panel::translation_driver(..)`"
        ));
        return problems;
    };
    for Translated {
        owner,
        model,
        name,
        required_locales,
    } in translated
    {
        if !driver.is_translatable(*model, name) {
            problems.push(format!(
                "{owner}'s `{name}` is translatable, and the panel's translation driver doesn't translate the \
                 column: declare it among the model's translatable columns"
            ));
        }
        for locale in *required_locales {
            if !locales.iter().any(|known| known.code == *locale) {
                problems.push(format!(
                    "{owner}'s `{name}` requires a value in `{locale}`, which isn't one of the panel's content \
                     locales: add it with `Panel::content_locale(\"{locale}\", ..)`"
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rules, ValidationError};
    use serde_json::json;

    use super::*;
    use crate::form::rules::locale_rules_in;
    use crate::form::{Form, SchemaError, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::testing::FakeTranslations;

    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn locales() -> Vec<ContentLocale> {
        [("en", "English"), ("vi", "Vietnamese")]
            .map(|(code, label)| ContentLocale {
                code: code.into(),
                label: label.into(),
            })
            .to_vec()
    }

    fn object(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    fn errors(form: &Form<Post>, value: Value) -> Vec<(String, Vec<String>)> {
        let field = form.fields().next().unwrap();
        let rules = locale_rules_in(Rules::new(), field, field.is_required(), locales());
        match ready(rules.validate(&object(value))) {
            Ok(()) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().clone().into_iter().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn each_locale_takes_the_fields_rules_and_names_its_errors() {
        let form =
            Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable().required().max_length(5),));
        assert_eq!(
            errors(&form, json!({ "headline": { "vi": "Xin chào" } })),
            [
                (
                    "headline.en".to_owned(),
                    vec!["The headline (English) field is required.".to_owned()]
                ),
                (
                    "headline.vi".to_owned(),
                    vec!["The headline (Vietnamese) field must not be greater than 5 characters.".to_owned()]
                ),
            ]
        );
        assert!(
            errors(&form, json!({ "headline": { "en": "Hello", "vi": null } })).is_empty(),
            "only the first locale is required"
        );
    }

    #[test]
    fn a_field_requires_the_locales_that_it_names() {
        let form = Form::<Post>::new().components((TextInput::new(Post::HEADLINE)
            .translatable()
            .required_locales(["en", "vi"]),));
        let failed: Vec<String> = errors(&form, json!({ "headline": { "en": "Hello" } }))
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(failed, ["headline.vi"]);
    }

    #[test]
    fn a_save_writes_the_panels_locales_and_keeps_the_others() {
        let form = Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable(),));
        let stored = object(json!({ "headline": { "en": "Hello", "vi": "Chào", "fr": "Bonjour" } }));
        let mut input = object(json!({ "headline": { "en": "Hi", "vi": null, "fr": "Salut" } }));
        let codes = ["en".to_owned(), "vi".to_owned()];
        form.spec
            .write_translations(&mut input, Some(&stored), &FakeTranslations::new(), &codes)
            .unwrap();
        assert_eq!(
            Value::Object(input),
            json!({ "headline": { "en": "Hi", "fr": "Bonjour" } }),
            "a blank locale is removed, and one that the panel doesn't list keeps its stored value"
        );
    }

    #[test]
    fn an_edit_keeps_the_locales_that_its_map_leaves_out() {
        let form = Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable(),));
        let stored = object(json!({ "headline": { "en": "Hello", "vi": "Chào" } }));
        let mut input = object(json!({ "headline": { "vi": "Xin chào" } }));
        form.spec.fill_translations(&mut input, Some(&stored));
        assert_eq!(
            Value::Object(input),
            json!({ "headline": { "vi": "Xin chào", "en": "Hello" } })
        );
    }

    #[test]
    fn a_value_that_isnt_a_map_is_invalid() {
        let form = Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable(),));
        let mut errors = InvalidInput::new();
        form.spec
            .check_translations(&object(json!({ "headline": "Hello" })), &mut errors);
        assert_eq!(errors.errors()["headline"], ["The headline field is invalid."]);
    }

    #[test]
    fn each_locales_value_is_cleaned_and_a_blank_one_removes_it() {
        let form = Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable(),));
        let field = form.fields().next().unwrap();
        assert_eq!(
            field.dehydrate_state(json!({ "en": "  Hello ", "vi": "  " })),
            json!({ "en": "Hello", "vi": null })
        );
    }

    #[test]
    fn a_text_field_over_json_is_translatable_and_a_translatable_one_writes_json() {
        let check = |form: Form<Post>| form.spec.check(&[]);
        assert!(check(Form::new().components((TextInput::new(Post::HEADLINE).translatable(),))).is_ok());
        assert_eq!(
            check(Form::new().components((TextInput::new(Post::HEADLINE),))),
            Err(SchemaError::UntranslatedColumn { field: ["headline"] })
        );
        assert_eq!(
            check(Form::new().components((TextInput::new(Post::TITLE).translatable(),))),
            Err(SchemaError::UntranslatableColumn { field: ["title"] })
        );
        assert_eq!(
            check(Form::new().components((TextInput::new(Post::HEADLINE).translatable().unique(),))),
            Err(SchemaError::UniqueTranslations { field: ["headline"] })
        );
    }

    #[test]
    fn the_boot_asks_for_locales_a_driver_and_a_translated_column() {
        let form =
            Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable().required_locales(["fr"]),));
        let field = form.fields().next().unwrap();
        let fields = [Translated {
            owner: "`posts`'s form".to_owned(),
            model: TypeId::of::<Post>(),
            name: field.name(),
            required_locales: field.required_locales(),
        }];
        let english = ContentLocaleSpec {
            code: "en".into(),
            label: "English".into(),
        };
        let problems = problems(&[], None, &fields);
        assert!(problems[0].contains("names no content locale"), "{problems:?}");
        assert!(problems[1].contains("has no translation driver"), "{problems:?}");
        let driver = FakeTranslations::new();
        let problems = super::problems(std::slice::from_ref(&english), Some(&driver), &fields);
        assert!(problems[0].contains("doesn't translate the column"), "{problems:?}");
        assert!(problems[1].contains("requires a value in `fr`"), "{problems:?}");
        let driver = FakeTranslations::new().translates(Post::HEADLINE);
        let locales = [english.clone(), english];
        assert_eq!(
            super::problems(&locales, Some(&driver), &fields[..0]),
            ["the panel names the content locale `en` twice: name each once"]
        );
    }

    #[test]
    fn an_expression_reads_the_first_locale() {
        let form = Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable(),));
        let values = object(json!({ "headline": { "en": "Hello", "vi": "Xin chào" } }));
        assert_eq!(
            crate::schema::in_locale(&values, &translatable_names(form.fields()), "vi"),
            object(json!({ "headline": "Xin chào" }))
        );
    }

    #[test]
    fn a_form_starts_in_the_requests_locale_or_its_language_or_the_first() {
        let codes = ["en", "vi", "pt-BR"];
        assert_eq!(active(&codes, "vi"), "vi");
        assert_eq!(active(&codes, "VI"), "vi");
        assert_eq!(active(&codes, "vi-VN"), "vi");
        assert_eq!(active(&codes, "pt"), "pt-BR");
        assert_eq!(active(&codes, "fr"), "en");
    }

    #[test]
    fn a_shown_value_comes_from_its_locale_or_the_fallback_which_marks_it() {
        let driver = FakeTranslations::new().fallback("en");
        let mut row = object(json!({
            "slug": "towel",
            "summary": { "en": "Linen", "vi": "Vải lanh" },
            "tagline": { "en": "Woven tight" },
            "note": null,
        }));
        translate(&mut row, &["summary", "tagline", "note"], &driver, "vi");
        assert_eq!(
            Value::Object(row),
            json!({
                "slug": "towel",
                "summary": "Vải lanh",
                "tagline": "Woven tight",
                "note": null,
                "$locales": { "tagline": "en" },
            })
        );
    }

    #[test]
    fn a_list_shows_the_locale_that_its_query_names_when_the_panel_lists_it() {
        assert_eq!(asked_locale("search=towel&locale=vi").as_deref(), Some("vi"));
        assert_eq!(asked_locale("posts%5Blocale%5D=vi"), None);
    }

    #[test]
    fn blank_text_and_null_remove_a_locale() {
        assert!(is_blank(&Value::Null));
        assert!(is_blank(&json!("  ")));
        assert!(!is_blank(&json!("Xin chào")));
        assert!(!is_blank(&json!(0)));
    }
}
