use std::any::Any;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::Field;
use super::fields::select::{LabelsFn, SearchFn, SearchOptions};
use crate::resource::BoxFuture;
use crate::schema::SelectOption;

/// A field's value that rows outside the record's own hold, such as a media collection's files or a
/// type of tags, which a plugin keeps in tables of its own. A field takes it with
/// [`CustomField::related`](crate::custom::CustomField::related), over the resource's model `M`.
///
/// The field is the form's: its rules, its visibility, `editable_for`, `hidden_on` and its conditions
/// decide what reaches [`check`](Self::check) and [`save`](Self::save), as they do a column's, and a
/// reader who doesn't see the field never makes it [`load`](Self::load). The value is JSON under the
/// field's name, in the form's state, the input and the record's attributes, and its JSON Schema is
/// the one that the HTTP API and the MCP server describe.
///
/// A save writes it after the record's row, inside the save's transaction and on its connection, on
/// create and edit, in a relation manager's modals and through the HTTP API and the MCP server. A
/// failure rolls the whole save back. The version of the record's edit page covers the value, so a
/// save that another overtook merges in the form.
pub trait RelatedValue<M>: Send + Sync + 'static {
    /// The value's type, which the form, the input and the attributes hold as JSON.
    type Value: Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static;

    /// The value of each of `records`, in their order.
    fn load(&self, records: &[&M], read: &Read) -> impl Future<Output = laravel::Result<Vec<Self::Value>>> + Send;

    /// Checks the whole value that a save writes, beside the field's own rules, before the save's transaction
    /// and on a precognitive request too, such as that each key that it keeps is one of the field's. An error
    /// names an item by its place, `tags.2`, as a repeater's do, through
    /// [`InvalidInput`](laravel::validation::InvalidInput). Every value passes by default.
    fn check(&self, value: &Self::Value, check: &Check<'_>) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (value, check);
        async { Ok(()) }
    }

    /// What the value can't work with, which the panel's boot reports with the resource and the field, such
    /// as a model whose key isn't an integer, which a plugin's table can't hold. None by default.
    fn problems(&self) -> Vec<String> {
        Vec::new()
    }

    /// Whether the field offers options, which [`search`](Self::search) finds as the user types and
    /// [`labels`](Self::labels) names, through the field's options route, behind the field's visibility and
    /// the user's ability to write it. None by default.
    const SEARCHES: bool = false;

    /// The options whose labels match `search`, a page at a time, as `(key, label)` pairs, with `%` and `_`
    /// taken as letters.
    fn search(&self, search: &str, read: &Read) -> impl Future<Output = laravel::Result<Vec<(String, String)>>> + Send {
        let _ = (search, read);
        async { Ok(Vec::new()) }
    }

    /// The labels of `keys`, which the form holds outside the page of options that it searched, as `(key,
    /// label)` pairs.
    fn labels(
        &self,
        keys: &[String],
        read: &Read,
    ) -> impl Future<Output = laravel::Result<Vec<(String, String)>>> + Send {
        let _ = (keys, read);
        async { Ok(Vec::new()) }
    }

    /// Writes `value` beside `record`, and returns its change for the activity log when it changed, with
    /// what a reader recognizes, such as the tags' names rather than their keys.
    fn save(
        &self,
        record: &M,
        value: Self::Value,
        save: &Save<'_>,
    ) -> impl Future<Output = laravel::Result<Option<Change>>> + Send;
}

/// What a [`RelatedValue`] reads its values for.
#[derive(Debug, Clone)]
pub struct Read {
    pub(crate) locale: String,
}

impl Read {
    pub(crate) fn current() -> Self {
        Self {
            locale: crate::i18n::locale(),
        }
    }

    /// The request's locale, in which a value's names show, such as a tag's.
    pub fn locale(&self) -> &str {
        &self.locale
    }
}

/// What a [`RelatedValue`] checks a save's value for.
pub struct Check<'a> {
    pub(crate) field: &'static str,
    pub(crate) user: &'a (dyn Any + Send + Sync),
    pub(crate) creates: bool,
    pub(crate) locale: String,
}

impl Check<'_> {
    /// The field's name, which an error of one of the value's items starts with, as in `tags.2`.
    pub fn field(&self) -> &str {
        self.field
    }

    /// The user who saves, when the panel's users are `U`s.
    pub fn user<U: Any>(&self) -> Option<&U> {
        self.user.downcast_ref()
    }

    /// Whether the save creates the record.
    pub fn creates(&self) -> bool {
        self.creates
    }

    /// The request's locale.
    pub fn locale(&self) -> &str {
        &self.locale
    }
}

/// What a [`RelatedValue`] writes its value for.
pub struct Save<'a> {
    pub(crate) user: &'a (dyn Any + Send + Sync),
    pub(crate) created: bool,
    pub(crate) locale: String,
}

impl Save<'_> {
    /// The user who saves, when the panel's users are `U`s.
    pub fn user<U: Any>(&self) -> Option<&U> {
        self.user.downcast_ref()
    }

    /// Whether the save created the record.
    pub fn created(&self) -> bool {
        self.created
    }

    /// The request's locale, in which a new name is written, such as a new tag's.
    pub fn locale(&self) -> &str {
        &self.locale
    }
}

/// A [`RelatedValue`]'s change, which the activity log shows: what the value held before the save and after
/// it, in what a reader recognizes.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub(crate) old: Value,
    pub(crate) new: Value,
}

impl Change {
    /// The change from `old` to `new`.
    ///
    /// # Errors
    ///
    /// Fails when either doesn't serialize to JSON.
    pub fn new(old: impl Serialize, new: impl Serialize) -> laravel::Result<Self> {
        Ok(Self {
            old: serde_json::to_value(old)?,
            new: serde_json::to_value(new)?,
        })
    }
}

impl fmt::Debug for Check<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Check")
            .field("creates", &self.creates)
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Save<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Save")
            .field("created", &self.created)
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

/// Gives `field` the options that `value` searches and labels, through the field's options route.
pub(crate) fn offer_options<M, R: RelatedValue<M>>(field: &mut Field, value: &Arc<R>) {
    if !R::SEARCHES {
        return;
    }
    let searching = Arc::clone(value);
    let search: Arc<SearchFn> = Arc::new(move |text: String| -> BoxFuture<'static, Vec<SelectOption>> {
        let value = Arc::clone(&searching);
        Box::pin(async move { Ok(options(value.search(&text, &Read::current()).await?)) })
    });
    let labelling = Arc::clone(value);
    let labels: Arc<LabelsFn> = Arc::new(move |keys: Vec<String>| -> BoxFuture<'static, Vec<SelectOption>> {
        let value = Arc::clone(&labelling);
        Box::pin(async move { Ok(options(value.labels(&keys, &Read::current()).await?)) })
    });
    *field.search_options_mut() = Some(SearchOptions::new(search, labels));
}

fn options(found: Vec<(String, String)>) -> Vec<SelectOption> {
    found
        .into_iter()
        .map(|(key, label)| SelectOption::new(key, label))
        .collect()
}
