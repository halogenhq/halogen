use std::any::TypeId;
use std::sync::{Arc, OnceLock};

use laravel::context::Context;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Map, Value};

use super::{Field, FormInput, FormSpec};
use crate::form::with_attribute;
use crate::i18n::{self, Label};
use crate::resource::attributes::attribute_of;
use crate::resource::engine::model::ModelFacts;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema::{ContentLocale, FormLocales, RECORD_LOCALES};
use crate::table::option_text;

// Hidden, as the locale is, and the jobs that the request dispatches inherit them.
const CONTENT_LOCALES: &str = "halogen.content_locales";
const SHOWN_LOCALE: &str = "halogen.content_locale";

tokio::task_local! {
    // The content locale of a list that the request reads beside its own page, in place of the page's.
    static LIST_LOCALE: String;
}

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

/// Reads and writes a translatable field's column of a record, a JSON object from content locale to
/// value. A plugin implements it over its translations package and hands it to
/// [`Panel::translation_driver`](crate::Panel::translation_driver), so that Halogen names no
/// package. Each method takes its locale, since laravel-rust keeps none of its own, and the record,
/// a record of the resource's model, so that the package runs the model's own mutator, accessor and
/// fallback, and dispatches its events.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a translation driver",
    label = "no `impl halogen::form::TranslationDriver` for this type",
    note = "implement `halogen::form::TranslationDriver` for `{Self}`, or pass the driver of a translations plugin"
)]
pub trait TranslationDriver: Send + Sync + 'static {
    /// Whether `column` of the model `model` holds translations, which the boot asks of each
    /// translatable field.
    fn is_translatable(&self, model: TypeId, column: &str) -> bool;

    /// What `record`'s `column` holds in `locale`, through the model's accessor, or with `fallback`
    /// in the locale that the package falls back to for `record`. `None` when neither holds a value.
    ///
    /// # Errors
    ///
    /// When the column holds no map of locales, or the accessor fails.
    fn get_translation(
        &self,
        record: &ErasedRecord<'_>,
        column: &str,
        locale: &str,
        fallback: bool,
    ) -> laravel::Result<Option<Translation>>;

    /// Sets `locale`'s value of `record`'s `column` to `value` in memory, as the package's setter
    /// does: through the model's mutator, dispatching the package's event. The write that follows
    /// stores the column.
    ///
    /// # Errors
    ///
    /// When the package or the mutator refuses the value, or a listener fails.
    fn set_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
        value: Value,
    ) -> BoxFuture<'a, ()>;

    /// Removes `locale`'s value of `record`'s `column` in memory, as the package does.
    ///
    /// # Errors
    ///
    /// When the package can't change the column.
    fn forget_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        column: &'a str,
        locale: &'a str,
    ) -> BoxFuture<'a, ()>;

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
    let shown = shown_among(&codes, asked, &active);
    laravel::context::add_hidden(CONTENT_LOCALES, FormLocales { available, active });
    laravel::context::add_hidden(SHOWN_LOCALE, shown);
    if let (Some(driver), Some(shared)) = (driver, request_driver().await) {
        let _ = shared.set(Arc::clone(driver));
    }
}

// The locale that a query string asks for with `asked`, when the panel lists it, else the one that a form shows first.
fn shown_among(codes: &[&str], asked: Option<&str>, active: &str) -> String {
    asked
        .and_then(|asked| codes.iter().find(|code| code.eq_ignore_ascii_case(asked)))
        .map_or(active, |code| code)
        .to_owned()
}

/// Runs `work`, which reads the list whose query string is `query`, in the content locale that the list shows.
pub(crate) async fn in_locale_of<F: Future>(query: &str, work: F) -> F::Output {
    in_list_locale(asked_locale(query).as_deref(), work).await
}

/// Runs `work`, which reads a list whose query asks for the content locale `asked`, in the one that the list shows.
pub(crate) async fn in_list_locale<F: Future>(asked: Option<&str>, work: F) -> F::Output {
    let Some(locales) = current() else {
        return work.await;
    };
    let codes: Vec<&str> = locales.available.iter().map(|locale| locale.code.as_str()).collect();
    let shown = shown_among(&codes, asked, &locales.active);
    LIST_LOCALE.scope(shown, work).await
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
    if let Ok(locale) = LIST_LOCALE.try_with(Clone::clone) {
        return Some(locale);
    }
    Context::current().and_then(|_| laravel::context::get_hidden(SHOWN_LOCALE))
}

/// The panel's translation driver, in a request of a panel that has one.
pub(crate) async fn driver() -> Option<Arc<dyn TranslationDriver>> {
    request_driver().await?.get().cloned()
}

/// The panel's translation driver and the content locale that the request's tables and infolists
/// show, in a request of a panel with a translation driver.
pub(crate) async fn shown_in() -> Option<(Arc<dyn TranslationDriver>, String)> {
    Some((driver().await?, shown()?))
}

/// The content locale whose value names a record of the model `model` by its `column`, when the panel's driver translates
/// the column.
pub(crate) async fn title_locale(model: TypeId, column: &str) -> Option<String> {
    let (driver, locale) = shown_in().await?;
    driver.is_translatable(model, column).then_some(locale)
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

/// Puts in `values`, `record`'s row or infolist, the value of each of `names` in `locale`, as
/// `driver` reads it from `record` with its fallback, and under [`RECORD_LOCALES`] the locale that
/// gave each value that came from the fallback.
pub(crate) fn translate(
    values: &mut Map<String, Value>,
    record: &ErasedRecord<'_>,
    names: &[&str],
    driver: &dyn TranslationDriver,
    locale: &str,
) -> laravel::Result<()> {
    let mut fallbacks = Map::new();
    for name in names {
        let Some(value) = values.get_mut(*name) else {
            continue;
        };
        *value = match driver.get_translation(record, name, locale, true)? {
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
    Ok(())
}

/// `record`'s value of `column` in the locale that the request shows, as text, with `driver`'s fallback, or an empty text
/// without one. `None` when `driver` doesn't translate the column, or when `held`, the record's attribute, has no values
/// by locale, as one that its model keeps from the wire has none.
pub(crate) fn text_of(
    driver: &dyn TranslationDriver,
    record: &ErasedRecord<'_>,
    column: &str,
    held: impl FnOnce() -> laravel::Result<Value>,
) -> laravel::Result<Option<String>> {
    if !driver.is_translatable(record.model(), column) || !held()?.is_object() {
        return Ok(None);
    }
    let translation = driver.get_translation(record, column, &shown_or_own(), true)?;
    Ok(Some(
        translation
            .and_then(|translation| option_text(&translation.value))
            .unwrap_or_default(),
    ))
}

/// The value of `locales` that [`text_of`] would give in `shown`, for a map that no record holds.
pub(crate) fn text_in(driver: &dyn TranslationDriver, shown: &str, locales: &Map<String, Value>) -> String {
    [Some(shown), driver.fallback_locale()]
        .into_iter()
        .flatten()
        .find_map(|locale| option_text(locales.get(locale)?))
        .unwrap_or_default()
}

/// What shows in `shown` of `held`, the values by locale of a related record's translated column: their [`text_in`], or
/// `null` without one. Of a list of them, the texts of those that have one.
pub(crate) fn related_text(driver: &dyn TranslationDriver, shown: &str, held: Value) -> Value {
    match held {
        Value::Object(locales) => Some(text_in(driver, shown, &locales))
            .filter(|text| !text.is_empty())
            .into(),
        Value::Array(several) => several
            .into_iter()
            .map(|held| related_text(driver, shown, held))
            .filter(|text| !text.is_null())
            .collect(),
        held => held,
    }
}

pub(crate) fn shown_or_own() -> String {
    shown().unwrap_or_else(i18n::locale)
}

/// The title that a write event carries of `record`: `title`, or else the value of `column`, which titles it, when the
/// request's driver translates that column. For the writes that the application calls on a resource's type, which knows
/// no panel.
pub async fn event_title<M: Serialize + 'static>(
    record: &ErasedRecord<'_>,
    title: Option<String>,
    column: Option<&'static str>,
) -> laravel::Result<Option<String>> {
    let (None, Some(column)) = (&title, column) else {
        return Ok(title);
    };
    match driver().await {
        Some(driver) => {
            let held = || attribute_of(record.downcast_ref::<M>()?, column);
            Ok(text_of(&*driver, record, column, held)?.filter(|title| !title.is_empty()))
        }
        None => Ok(None),
    }
}

/// Puts in `attributes`, `record`'s, the map of each of `localized`'s columns with its value in the
/// locale that comes with it, as `driver` reads it from `record` without its fallback.
pub(crate) fn localize(
    attributes: &mut Map<String, Value>,
    record: &ErasedRecord<'_>,
    localized: &[(&'static str, String)],
    driver: &dyn TranslationDriver,
) -> laravel::Result<()> {
    let mut maps: Map<String, Value> = Map::new();
    for (column, locale) in localized {
        let value = driver
            .get_translation(record, column, locale, false)?
            .map_or(Value::Null, |translation| translation.value);
        if let Value::Object(map) = maps.entry(*column).or_insert_with(|| Value::Object(Map::new())) {
            map.insert(locale.clone(), value);
        }
    }
    attributes.extend(maps);
    Ok(())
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
    pub(crate) fn check_translations(
        &self,
        input: &Map<String, Value>,
        errors: &mut InvalidInput,
        wording: &crate::form::Wording,
    ) {
        for field in self.fields().filter(|field| field.is_translatable()) {
            if let Some(value) = input.get(field.name())
                && !matches!(value, Value::Object(_) | Value::Null)
            {
                let label = field.field_rules().attribute(&field.label());
                errors.add(
                    field.name(),
                    with_attribute(&wording.message("validation.invalid"), &label),
                );
            }
        }
    }

    /// Takes out of `input` each translatable field's map of locales that the write holds, for
    /// [`Translating`] to set on the record.
    pub(crate) fn take_translations(&self, input: &mut FormInput) -> Vec<(&'static str, Map<String, Value>)> {
        self.fields()
            .filter(|field| field.is_translatable())
            .filter_map(|field| match input.remove(field.name())? {
                Value::Object(sent) => Some((field.name(), sent)),
                _ => None,
            })
            .collect()
    }
}

/// The translatable columns of a write with the maps of locales that it sends, which the panel's
/// driver sets on a copy of the record: the value of each content locale that differs from the
/// stored one, a blank one removing the locale. A locale that the panel doesn't list keeps its stored
/// value, and an unchanged one isn't set again, so that its mutator doesn't run on a value that it
/// gave.
pub(crate) struct Translating {
    driver: Arc<dyn TranslationDriver>,
    locales: Vec<String>,
    sent: Vec<(&'static str, Map<String, Value>)>,
}

impl Translating {
    /// The write's translations, which `form` takes out of `input`. `None` when the form writes no
    /// translatable field.
    ///
    /// # Errors
    ///
    /// A `500` when the panel has no translation driver, which its boot refuses.
    pub(crate) async fn take(form: &FormSpec, input: &mut FormInput) -> laravel::Result<Option<Self>> {
        if !form.has_translatable() {
            return Ok(None);
        }
        let sent = form.take_translations(input);
        if sent.is_empty() {
            return Ok(None);
        }
        let driver = driver()
            .await
            .ok_or_else(|| laravel::abort_with(500, "a translatable field needs the panel's `translation_driver`"))?;
        Ok(Some(Self {
            driver,
            locales: codes(),
            sent,
        }))
    }

    /// The columns' empty maps, which a create inserts before [`values`](Self::values) sets them on
    /// the record that it created.
    pub(crate) fn empty(&self) -> Map<String, Value> {
        self.sent
            .iter()
            .map(|(column, _)| ((*column).to_owned(), Value::Object(Map::new())))
            .collect()
    }

    /// The values that the driver leaves in each column of a copy of `record`, as `model` reads them,
    /// once it has set the write's translations over what `record` holds.
    pub(crate) async fn values(
        &self,
        model: &ModelFacts,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Map<String, Value>> {
        let mut copy = model.record().copy(record)?;
        let mut values = Map::new();
        for (column, sent) in &self.sent {
            for (locale, change) in changes(&model.record().attribute(record, column)?, sent, &self.locales) {
                match change {
                    Some(value) => self.driver.set_translation(&mut copy, column, locale, value).await?,
                    None => self.driver.forget_translation(&mut copy, column, locale).await?,
                }
            }
            values.insert((*column).to_owned(), model.record().attribute(&copy, column)?);
        }
        Ok(values)
    }
}

// What a write changes of `held`, a column's stored map, with `sent`: each of `locales` whose value it sets, or with
// `None`, removes.
fn changes<'a>(held: &Value, sent: &Map<String, Value>, locales: &'a [String]) -> Vec<(&'a str, Option<Value>)> {
    locales
        .iter()
        .filter_map(|locale| {
            let stored = held.get(locale);
            match sent.get(locale)? {
                value if is_blank(value) => stored.is_some().then_some((locale.as_str(), None)),
                value if stored == Some(value) => None,
                value => Some((locale.as_str(), Some(value.clone()))),
            }
        })
        .collect()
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
    use laravel::validation::{Rules, ValidationError};
    use serde_json::json;

    use super::*;
    use crate::form::rules::locale_rules_in;
    use crate::form::{Form, SchemaError, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::testing::FakeTranslations;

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
        let input = object(value);
        let rules = locale_rules_in(
            Rules::new(),
            field,
            field.is_required(),
            input.get(field.name()),
            locales(),
            &crate::form::Wording::english(),
        );
        match ready(rules.validate(&input)) {
            Ok(()) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().clone().into_iter().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn a_locales_value_of_another_type_gives_one_message() {
        let form =
            Form::<Post>::new().components((TextInput::new(Post::HEADLINE).translatable().email().max_length(5),));
        let failed = errors(&form, json!({ "headline": { "en": 2026 } }));
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].0, "headline.en");
        assert_eq!(failed[0].1.len(), 1, "{failed:?}");
        assert!(failed[0].1[0].ends_with("must be a string."), "{failed:?}");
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
    fn a_save_sets_the_changed_locales_and_removes_the_blank_ones() {
        let held = json!({ "en": "Hello", "vi": "Chào", "fr": "Bonjour" });
        let sent = object(json!({ "en": "Hi", "vi": null, "fr": "Salut", "de": "Hallo" }));
        let locales = ["en".to_owned(), "vi".to_owned(), "de".to_owned()];
        assert_eq!(
            changes(&held, &sent, &locales),
            [("en", Some(json!("Hi"))), ("vi", None), ("de", Some(json!("Hallo")))],
            "a locale that the panel doesn't list keeps its stored value"
        );
        let unchanged = object(json!({ "en": "Hello", "vi": "  ", "de": null }));
        assert!(
            changes(&json!({ "en": "Hello" }), &unchanged, &locales).is_empty(),
            "an unchanged locale isn't set again, and a blank one that nothing holds isn't removed"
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
        form.spec.check_translations(
            &object(json!({ "headline": "Hello" })),
            &mut errors,
            &crate::form::Wording::english(),
        );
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

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Towel {
        slug: String,
        summary: Value,
        tagline: Value,
        note: Value,
    }

    struct TowelColumn(&'static str);

    impl crate::model_column::ModelColumn<Towel> for TowelColumn {
        type Value = Value;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    #[test]
    fn a_shown_value_comes_from_its_locale_or_the_fallback_which_marks_it() {
        let names = ["summary", "tagline", "note"];
        let driver = names
            .into_iter()
            .fold(FakeTranslations::new().fallback("en"), |driver, name| {
                driver.translates(TowelColumn(name))
            });
        let towel = Towel {
            slug: "towel".into(),
            summary: json!({ "en": "Linen", "vi": "Vải lanh" }),
            tagline: json!({ "en": "Woven tight" }),
            note: Value::Null,
        };
        let mut row = object(serde_json::to_value(&towel).unwrap());
        translate(&mut row, &ErasedRecord::new("towels", &towel), &names, &driver, "vi").unwrap();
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
