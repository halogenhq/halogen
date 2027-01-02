use std::any::Any;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::Field;
use super::fields::select::{LabelsFn, SearchFn, SearchOptions};
use crate::form::field::another_user;
use crate::form::{FileRules, KeptUpload};
use crate::macro_support::hooked;
use crate::panel::Decider;
use crate::resource::BoxFuture;
use crate::resource::engine::related_values::RelatedFiles;
use crate::schema::{CheckboxListOptions, OptionGroup, SelectOption};
use crate::{IntoAbility, PolicyAbility};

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
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a value related to a `{M}`",
    label = "no `impl halogen::form::RelatedValue<{M}>` for this type",
    note = "implement `halogen::form::RelatedValue<{M}>` for `{Self}` with its `Value`, `load` and `save`"
)]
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

    /// The abilities over the record that the value asks, which the panel lists among its resource's. None by default.
    fn abilities(&self) -> Vec<&RelatedAbility<M>> {
        Vec::new()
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

    /// The options that match `search`, a page at a time, with `%` and `_` taken as letters. None of them is
    /// [`disabled`](RelatedOption::disabled): leave out what the user can't choose.
    fn search(&self, search: &str, read: &Read) -> impl Future<Output = laravel::Result<Vec<RelatedOption>>> + Send {
        let _ = (search, read);
        async { Ok(Vec::new()) }
    }

    /// Whether the field offers the options that [`options`](Self::options) gives for each record and request,
    /// which [`CheckboxList::related`](crate::form::CheckboxList::related) checks. None by default, and the list
    /// fails the boot.
    const OPTIONS: bool = false;

    /// The options that the field offers for `record`, the record that the page shows or `None` on create, to the
    /// user and in the locale of `offer`, such as the abilities that a role may hold, grouped by what they guard,
    /// and disabled where the user doesn't hold them. The page loads them through the field's options route, and
    /// a save checks its value against them before [`check`](Self::check): a value that is neither an option nor
    /// held by the record, or a disabled option that the record doesn't hold, is the field's error. A value that
    /// leaves out a disabled option that the record holds reaches `check` and [`save`](Self::save) as sent.
    fn options(
        &self,
        record: Option<&M>,
        offer: &Offer<'_>,
    ) -> impl Future<Output = laravel::Result<RelatedOptions>> + Send {
        let _ = (record, offer);
        async { Ok(RelatedOptions::new()) }
    }

    /// The options of `keys`, which the form holds outside the page of options that it searched.
    fn labels(&self, keys: &[String], read: &Read) -> impl Future<Output = laravel::Result<Vec<RelatedOption>>> + Send {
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
    /// `source` holds, in the copy's save, unless the user may not see or change the field. By default the copy goes without it, as a value whose rows can't be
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

type RecordCheckFn<M> = dyn for<'r> Fn(&'r M) -> BoxFuture<'r, bool> + Send + Sync;

/// An ability over a record that a [`RelatedValue`] asks, such as who may clear a signature, which a plugin's setter
/// takes as a field's `visible_for` takes one without a record:
///
/// ```ignore
/// pub fn clearable_for<U, Mk>(mut self, ability: impl for<'r> IntoAbility<U, &'r M, Mk>) -> Self
/// where
///     U: PanelUser,
/// {
///     self.clearable_for = Some(RelatedAbility::new(ability));
///     self
/// }
/// ```
///
/// Return it from the value's [`abilities`](RelatedValue::abilities). One that [`ability!`](crate::ability) names is
/// then among the panel's, and its [`authorize_with`](crate::Panel::authorize_with) hooks answer it. A function passed
/// as it is runs as written, under no name.
pub struct RelatedAbility<M> {
    check: Arc<RecordCheckFn<M>>,
    named: Option<(PolicyAbility, Decider)>,
}

impl<M: Sync + 'static> RelatedAbility<M> {
    /// The ability that `ability`, a policy's method that takes a record, decides for the panel's users, `U`s.
    pub fn new<U, A, Mk>(ability: A) -> Self
    where
        U: Send + Sync + 'static,
        A: for<'r> IntoAbility<U, &'r M, Mk>,
    {
        let (_, named) = <A as IntoAbility<U, &'static M, Mk>>::into_named(ability);
        let named = named.map(|(ability, function)| {
            (
                PolicyAbility::of_record(ability.owner(), ability.method()),
                Decider::Function(function),
            )
        });
        let name = named.map(|(ability, _)| ability);
        Self {
            check: Arc::new(move |record| {
                Box::pin(async move {
                    let Some(held) = crate::panel_user::request_user().await else {
                        return Ok(false);
                    };
                    let user = held.downcast_ref::<U>().ok_or_else(another_user::<U>)?;
                    let (function, _) = <A as IntoAbility<U, &M, Mk>>::into_named(ability);
                    let check: BoxFuture<'_, Access> = Box::pin(function.check(Some(user), record));
                    Ok(hooked(name, Some(user), check).await?.allowed())
                })
            }),
            named,
        }
    }

    /// Whether the request's user has the ability over `record`, as the panel checks its own: the hooks answer first,
    /// then the policy. Nobody has it outside a request of the panel.
    ///
    /// # Errors
    ///
    /// Fails when the policy's method or a hook fails.
    pub async fn allows(&self, record: &M) -> laravel::Result<bool> {
        (self.check)(record).await
    }
}

impl<M> RelatedAbility<M> {
    pub(crate) fn named(&self) -> Option<(PolicyAbility, Decider)> {
        self.named
    }
}

impl<M> Clone for RelatedAbility<M> {
    fn clone(&self) -> Self {
        Self {
            check: Arc::clone(&self.check),
            named: self.named,
        }
    }
}

impl<M> fmt::Debug for RelatedAbility<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RelatedAbility")
            .field("named", &self.named)
            .finish_non_exhaustive()
    }
}

/// What a [`RelatedValue`] reads its values for.
#[derive(Clone)]
pub struct Read {
    user: Option<Arc<dyn Any + Send + Sync>>,
    locale: String,
}

impl Read {
    pub(crate) async fn current() -> Self {
        Self {
            user: crate::panel_user::request_user().await,
            locale: crate::i18n::locale(),
        }
    }

    /// The user who reads, when the panel's users are `U`s. None outside a request, such as in a job.
    pub fn user<U: Any>(&self) -> Option<&U> {
        self.user.as_ref()?.downcast_ref()
    }

    /// The request's locale, in which a value's names show, such as a tag's.
    pub fn locale(&self) -> &str {
        &self.locale
    }
}

/// Whom and what a field's or a column's options are decided for: the request's user and locale, which
/// `disabled_options_with`, as a [`Select`](crate::form::Select) has it, and a [`RelatedValue`]'s
/// [`options`](RelatedValue::options) read.
pub struct Offer<'a> {
    pub(crate) field: &'static str,
    pub(crate) user: &'a (dyn Any + Send + Sync),
    pub(crate) locale: String,
}

impl Offer<'_> {
    /// The field's name, or the column's.
    pub fn field(&self) -> &str {
        self.field
    }

    /// The user whom the options show to, when the panel's users are `U`s. None for a guest.
    pub fn user<U: Any>(&self) -> Option<&U> {
        self.user.downcast_ref()
    }

    /// The request's locale, in which the options' labels read.
    pub fn locale(&self) -> &str {
        &self.locale
    }
}

/// The options that a [`RelatedValue`] offers for a record and a request (see [`RelatedValue::options`]): those
/// without a heading, then groups under their headings, each in the order given. A label and a heading are words in
/// the request's locale, as [`Offer::locale`] gives it.
///
/// ```ignore
/// RelatedOptions::new().group(
///     "Posts",
///     [RelatedOption::new("PostPolicy::update", "Edit").description("PostPolicy::update").disabled()],
/// )
/// ```
#[derive(Debug, Clone, Default)]
pub struct RelatedOptions {
    options: Vec<RelatedOption>,
    groups: Vec<(String, Vec<RelatedOption>)>,
}

impl RelatedOptions {
    /// No options.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `options` without a heading, after those that it has, shown before the groups: [`RelatedOption`]s, or
    /// `(value, label)` pairs.
    pub fn options<O: Into<RelatedOption>>(mut self, options: impl IntoIterator<Item = O>) -> Self {
        self.options.extend(options.into_iter().map(Into::into));
        self
    }

    /// Adds `options` under the heading `label`, after the groups that it has.
    pub fn group<O: Into<RelatedOption>>(
        mut self,
        label: impl Into<String>,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        self.groups
            .push((label.into(), options.into_iter().map(Into::into).collect()));
        self
    }

    pub(crate) fn into_schema(self) -> CheckboxListOptions {
        let mut disabled = Vec::new();
        let mut shown = |options: Vec<RelatedOption>| -> Vec<SelectOption> {
            options
                .into_iter()
                .map(|option| {
                    if option.disabled {
                        disabled.push(option.option.value.clone());
                    }
                    option.option
                })
                .collect()
        };
        let options = shown(self.options);
        let option_groups = self
            .groups
            .into_iter()
            .map(|(label, options)| OptionGroup {
                label,
                options: shown(options),
            })
            .collect();
        CheckboxListOptions {
            options,
            option_groups,
            disabled_options: disabled,
        }
    }
}

/// An option of a [`RelatedValue`]: the value that the field holds and its label, with an optional description, image
/// and props, shown but not to be checked when it is [`disabled`](Self::disabled).
#[derive(Debug, Clone)]
pub struct RelatedOption {
    option: SelectOption,
    disabled: bool,
}

impl RelatedOption {
    /// The option of `value`, labelled `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            option: SelectOption::new(value, label),
            disabled: false,
        }
    }

    /// Shows `text` under the option's label.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.option.description = Some(text.into());
        self
    }

    /// Gives a component of your own the image at `url` to draw beside the label. A checkbox list draws none.
    pub fn image(mut self, url: impl Into<String>) -> Self {
        self.option.image = Some(url.into());
        self
    }

    /// Gives a component of your own `props` beside the label, such as a file's dimensions, for any user who finds the
    /// option to read.
    ///
    /// # Errors
    ///
    /// Fails for props that don't serialize to JSON.
    pub fn props(mut self, props: impl Serialize) -> laravel::Result<Self> {
        self.option.props = Some(serde_json::to_value(props)?);
        Ok(self)
    }

    /// Shows the option but keeps the user from changing it: a save that checks it is refused unless the record
    /// holds it.
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl<V: Into<String>, L: Into<String>> From<(V, L)> for RelatedOption {
    fn from((value, label): (V, L)) -> Self {
        Self::new(value, label)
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
                let message = crate::form::with_attribute(&crate::form::word("validation.in").await, self.field);
                Err(laravel::validation::InvalidInput::new()
                    .with(self.field, message)
                    .into())
            }
        }
    }
}

/// A file that the user uploaded through the panel's upload route for a [`RelatedValue`]'s field, or for a custom field
/// of an action's modal, which the field's value names by the token that the route answered.
#[derive(Debug, Clone)]
pub struct Upload(pub(crate) KeptUpload);

impl Upload {
    /// Takes the file that `token` names, which the user uploaded in the modal of the running action through a custom
    /// field with [`uploads`](crate::custom::HostField::uploads). The field's value holds the token:
    ///
    /// ```ignore
    /// async fn handle(order: &mut Order, _user: &User, input: SignInput) -> laravel::Result<ActionResult> {
    ///     let signature = Upload::take(&input.signature).await?;
    ///     let path = format!("signatures/{}.png", order.id);
    ///     storage::disk("local")?.write_stream(&path, signature.read().await?.stream).await?;
    ///     Ok(ActionResult::success("Delivery signed."))
    /// }
    /// ```
    ///
    /// Store the file elsewhere: the panel deletes its upload once the run succeeds, and keeps it when the run fails,
    /// for the user to run the action again. A [`RelatedValue`] takes its files with [`Save::upload`].
    ///
    /// # Errors
    ///
    /// When `token` names no file that waits for a field of this modal, which is that field's error, when the upload's
    /// disk can't be read, and outside a run whose modal has such a field.
    pub async fn take(token: &str) -> laravel::Result<Self> {
        crate::action::uploads::take(token).await
    }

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

impl fmt::Debug for Read {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Read")
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Offer<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Offer")
            .field("field", &self.field)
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
        Box::pin(async move { Ok(options(value.search(&text, &Read::current().await).await?)) })
    });
    let labelling = Arc::clone(value);
    let labels: Arc<LabelsFn> = Arc::new(move |keys: Vec<String>| -> BoxFuture<'static, Vec<SelectOption>> {
        let value = Arc::clone(&labelling);
        Box::pin(async move { Ok(options(value.labels(&keys, &Read::current().await).await?)) })
    });
    *field.search_options_mut() = Some(SearchOptions::new(search, labels));
}

fn options(found: Vec<RelatedOption>) -> Vec<SelectOption> {
    found.into_iter().map(|found| found.option).collect()
}
