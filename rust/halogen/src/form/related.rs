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
use crate::form::{FileRules, KeptUpload};
use crate::resource::BoxFuture;
use crate::resource::engine::related_values::RelatedFiles;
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

    /// Checks the whole value that a save writes beside `record`, the record that an edit changes or `None` on
    /// create, before the save writes anything and on a precognitive request too: such as that each key that it
    /// keeps is one of the field's, or that each item that it names belongs to `record` rather than to another
    /// record. An edit's `record` is the one that its save writes, read again with its row locked when the save
    /// checks a version or a form lock. An error names an item by its place, `tags.2`, as a repeater's do, through
    /// [`InvalidInput`](laravel::validation::InvalidInput). Every value passes by default.
    fn check(
        &self,
        record: Option<&M>,
        value: &Self::Value,
        check: &Check<'_>,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (record, value, check);
        async { Ok(()) }
    }

    /// What of `value` versions the record's edit page, which a save from that page compares with what the save
    /// reads: the value's JSON by default. A value whose [`load`](Self::load) gives what changes on each read, such as
    /// a signed URL that expires, versions what changes with its rows alone, such as their keys and their order, or a
    /// save a few seconds later would be taken for one that another save overtook.
    fn version(&self, value: &Self::Value) -> Value {
        serde_json::to_value(value).unwrap_or_default()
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

    /// Gives `copy`, which a [`ReplicateAction`](crate::action::ReplicateAction) made of `source`, the value that
    /// `source` holds, in the copy's save. By default the copy goes without it, as a value whose rows can't be
    /// shared, such as files, would.
    fn replicate(&self, source: &M, copy: &M, save: &Save<'_>) -> impl Future<Output = laravel::Result<()>> + Send {
        let _ = (source, copy, save);
        async { Ok(()) }
    }

    /// Whether an import's column may write the value, which [`import`](Self::import) reads from the column's cell.
    /// None by default, and the boot refuses an import column of the field.
    const IMPORTS: bool = false;

    /// The value that an import's `cell` writes, which the save then checks and writes as any other. An error names
    /// the field, through [`InvalidInput`](laravel::validation::InvalidInput), and fails the row.
    fn import(&self, cell: &str, check: &Check<'_>) -> impl Future<Output = laravel::Result<Self::Value>> + Send {
        let _ = (cell, check);
        async { Err(laravel::Error::msg("the field takes no import")) }
    }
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
    pub(crate) files: Option<&'a RelatedFiles>,
    pub(crate) rules: Option<&'a FileRules>,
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

    /// The file that `token` names, which the user uploaded for this field through the panel's upload route, in this
    /// session, and which waits still for the save: none for a token that names no such file, which is the field's
    /// error. An import has none.
    ///
    /// # Errors
    ///
    /// When the upload's disk can't be read.
    pub async fn upload(&self, token: &str) -> laravel::Result<Option<Upload>> {
        let Some(files) = self.files else {
            return Ok(None);
        };
        let found: Option<KeptUpload> = files.find(self.field, token, self.rules).await?;
        Ok(found.map(Upload))
    }
}

/// What a [`RelatedValue`] writes its value for.
pub struct Save<'a> {
    pub(crate) user: &'a (dyn Any + Send + Sync),
    pub(crate) created: bool,
    pub(crate) locale: String,
    pub(crate) field: &'static str,
    pub(crate) files: &'a RelatedFiles,
    pub(crate) rules: Option<&'a FileRules>,
}

impl Save<'_> {
    /// The field's name, which an error of one of the value's items starts with, as in `photos.1`.
    pub fn field(&self) -> &str {
        self.field
    }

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

    /// Runs `undo` once the save's transaction has rolled back, as after a later field's error, to remove what the
    /// save wrote that the transaction doesn't hold, such as a media's file on its disk. A save without a transaction
    /// never runs it.
    pub fn on_rollback(&self, undo: impl Future<Output = ()> + Send + 'static) {
        self.files.push(Box::pin(undo));
    }

    /// Takes the file that `token` names, which [`Check::upload`] found for the save: the panel deletes its upload once
    /// the save commits, and keeps it when the save rolls back, for the user to save again.
    ///
    /// # Errors
    ///
    /// When `token` names no file that waits for this field, which [`check`](RelatedValue::check) refuses first, or
    /// when the upload's disk can't be read.
    pub async fn upload(&self, token: &str) -> laravel::Result<Upload> {
        match self.files.take(self.field, token, self.rules).await? {
            Some(upload) => Ok(Upload(upload)),
            None => {
                let message = crate::form::word("validation.in")
                    .await
                    .replace(":attribute", self.field);
                Err(laravel::validation::InvalidInput::new()
                    .with(self.field, message)
                    .into())
            }
        }
    }
}

/// A file that the user uploaded for a [`RelatedValue`]'s field through the panel's upload route, which the value
/// names by the token that the route answered.
#[derive(Debug, Clone)]
pub struct Upload(KeptUpload);

impl Upload {
    /// The file's name on the user's device.
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// Opens the file: its contents as a stream, with its size and MIME type, never read into memory whole.
    ///
    /// # Errors
    ///
    /// When the file is gone, or its disk can't be read.
    pub async fn read(&self) -> laravel::Result<laravel::storage::ReadFile> {
        crate::form::disk(self.0.disk.as_deref())?
            .read_stream(&self.0.path)
            .await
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
