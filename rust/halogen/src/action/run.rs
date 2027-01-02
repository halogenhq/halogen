use std::any::TypeId;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::{Access, Authenticatable};
use laravel::rate_limit;
use schemars::Schema;
use serde::Serialize;
use serde_json::{Map, Value};

use super::definition::RateLimit;
use super::input::Input;
use super::result::{ActionResult, is_downloading};
use super::{ActionOf, own_ability};
use crate::accounts::confirmation;
use crate::activity_log::runs;
use crate::entries::InfolistAccess;
use crate::events::{ActionRan, BulkActionRan, PageActionRan, PanelActionRan, ResourceActionRan};
use crate::form::input::{check_current_passwords, check_relationships, stop_precognition_after_step};
use crate::form::options::{form_option_labels, grant_select_modals, related_models, related_resources, selects};
use crate::form::{
    FieldAccess, FieldStates, FormSpec, ItemKeys, Operation, StoredFiles, UploadTarget, adds_choices,
    html_entry_problem, save_buttons_problem, store_files, takes_uploads,
};
use crate::http::precognition::Precognition;
use crate::macro_support::{dispatch_write, hooked, written_by};
use crate::panel::{self, AnyPanel};
use crate::resource::{BoxFuture, ErasedRecord, starting_values};
use crate::schema::{self, props::OptionLabels};
use crate::{PanelUser, PolicyAbility};

/// What a run of an action takes from its caller: the values of the action's modal, by field, and what a Precognition
/// request asks to check of them, in place of the run. Nothing about it travels in the request's context.
#[derive(Debug, Clone, Default)]
pub struct RunInput {
    pub(crate) values: Map<String, Value>,
    pub(crate) check: Option<Precognition>,
    // Whether a bulk run's outcome names only the records that its user may view, as what a program reads does.
    pub(crate) names_viewed: bool,
}

impl RunInput {
    /// The run of `values`.
    pub fn new(values: Map<String, Value>) -> Self {
        Self {
            values,
            ..Self::default()
        }
    }

    /// The run that a request sends, with `check`, what its Precognition headers ask, which its handler reads.
    pub(crate) fn sent(values: Map<String, Value>, check: Option<Precognition>) -> Self {
        Self {
            values,
            check,
            ..Self::default()
        }
    }

    /// The run of `values` that checks them as the run would, and runs nothing.
    pub(crate) fn checking(values: Map<String, Value>) -> Self {
        Self {
            values,
            check: Some(Precognition::whole()),
            ..Self::default()
        }
    }

    pub(crate) fn naming_viewed(self, names_viewed: bool) -> Self {
        Self { names_viewed, ..self }
    }

    /// The modal's values, by field.
    pub fn values(&self) -> &Map<String, Value> {
        &self.values
    }

    /// Whether the run checks its input alone, and stops before it writes.
    pub fn is_check(&self) -> bool {
        self.check.is_some()
    }

    /// Stops a check with the `204` that its endpoint answers, once what comes before the write passed. A run goes on.
    ///
    /// # Errors
    ///
    /// The `204` of a check.
    pub fn stop_check(&self) -> laravel::Result<()> {
        Precognition::stop(self.check.as_ref())
    }
}

// What a record action's type does, which the engine runs on the record and the valid input it found.
pub(super) trait Runner<U>: Send + Sync {
    // The action's own `authorize`, which `authorize` asks the panel's hooks about first.
    fn ability(&self) -> Option<PolicyAbility>;

    fn action_type(&self) -> TypeId;

    fn authorize<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'_>) -> BoxFuture<'a, Access>;

    // Fails for values that the action's input can't hold, as `run` does before it runs.
    fn check(&self, values: Map<String, Value>) -> laravel::Result<()>;

    fn run<'a>(
        &'a self,
        user: &'a U,
        record: &'a mut ErasedRecord<'static>,
        values: Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'a, ActionResult>>;

    fn json_schema(&self) -> Schema;
}

pub(super) struct Typed<A, R>(pub(super) PhantomData<fn() -> (A, R)>);

impl<A: ActionOf<R>, R: 'static> Runner<A::User> for Typed<A, R> {
    fn ability(&self) -> Option<PolicyAbility> {
        own_ability::<A>(true)
    }

    fn action_type(&self) -> TypeId {
        TypeId::of::<A>()
    }

    fn authorize<'a>(&'a self, user: &'a A::User, record: &'a ErasedRecord<'_>) -> BoxFuture<'a, Access> {
        match record.downcast_ref() {
            Ok(record) => hooked(self.ability(), Some(user), Box::pin(A::authorize(user, record))),
            Err(error) => failed(error),
        }
    }

    fn check(&self, values: Map<String, Value>) -> laravel::Result<()> {
        A::Input::decode(values).map(drop)
    }

    fn run<'a>(
        &'a self,
        user: &'a A::User,
        record: &'a mut ErasedRecord<'static>,
        values: Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        let input = A::Input::decode(values)?;
        Ok(Box::pin(A::handle(record.downcast_mut()?, user, input)))
    }

    fn json_schema(&self) -> Schema {
        A::Input::json_schema()
    }
}

pub(super) fn failed<'a, T: Send + 'a>(error: laravel::Error) -> BoxFuture<'a, T> {
    Box::pin(std::future::ready(Err(error)))
}

#[track_caller]
pub(crate) fn check_modal(name: &str, form: Option<&FormSpec>) {
    let Some(form) = form else {
        return;
    };
    if let Err(error) = form.check(&[]) {
        panic!("the action `{name}`'s modal: {error}");
    }
    if let Some(problem) = super::form_action::form_actions_problem(form, &format!("the action `{name}`'s modal")) {
        panic!("{problem}");
    }
    if let Some(problem) = save_buttons_problem(form, &format!("the action `{name}`'s modal")) {
        panic!("{problem}");
    }
    if let Some(problem) = html_entry_problem(form, &format!("the action `{name}`'s modal")) {
        panic!("{problem}");
    }
    if let Some(field) = form.fields().find(|field| field.is_unique() && !field.has_unique_in()) {
        panic!(
            "the action `{name}` can't check that `{}` is unique: an action's input has no table, so name the column \
             to check with `unique_in`",
            field.name(),
        );
    }
    if let Some((select, _)) = selects(form.fields()).find(|(_, options)| options.has_table_select()) {
        panic!(
            "the action `{name}`'s modal opens no table to choose from: drop `table_select` from its `{select}` select, \
             which the resource's form can have",
        );
    }
}

/// Refuses the option forms of an action that runs outside a resource, whose modal has no route for them.
#[track_caller]
pub(crate) fn assert_no_option_forms(name: &str, form: Option<&FormSpec>) {
    if let Some((select, _)) = form
        .into_iter()
        .flat_map(|form| selects(form.fields()))
        .find(|(_, options)| options.opens_option_form())
    {
        panic!(
            "the action `{name}`'s modal opens no option form: drop `create_option_form` and `edit_option_form` from \
             its `{select}` select, which only the actions of a resource and of a relation manager can have",
        );
    }
}

/// What one user may see and do in the modal of an action: its fields, the labels of the choices that they start with,
/// the entries of a record action's content, and the modals of its footer actions, in their order.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ModalAccess {
    pub(super) form: FieldAccess,
    #[serde(skip_serializing_if = "OptionLabels::is_empty")]
    pub(super) option_labels: OptionLabels,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) content: Option<InfolistAccess>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) footers: Vec<Self>,
}

impl ModalAccess {
    pub(crate) async fn of<U: Send + Sync + 'static>(form: Option<&FormSpec>, user: &U) -> laravel::Result<Self> {
        let access = modal_access(form, user).await?;
        let start = form
            .map(|form| starting_values(form.fields(), Operation::Create, &access))
            .unwrap_or_default();
        Ok(Self {
            option_labels: option_labels(form, user, &start).await?,
            form: access,
            ..Self::default()
        })
    }

    /// The components of `form`, the modal's, and the labels of the choices that they start with.
    pub(crate) fn shown(&self, form: Option<&FormSpec>) -> (Option<Vec<schema::Component>>, OptionLabels) {
        (modal_with(form, &self.form), self.option_labels.clone())
    }

    pub(super) fn apply(&self, schema: &mut schema::Action, form: Option<&FormSpec>) {
        (schema.schema, schema.option_labels) = self.shown(form);
    }
}

/// What one user may do in the modals of the actions that a place shows, in their order, as
/// `ActionsSpec::access` and `BulkActionsSpec::access` find it: everything that the actions' schema
/// depends on beside what they declare.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ActionsAccess(pub(super) Vec<ModalAccess>);

impl ActionsAccess {
    // An action without its access would show the fields that a policy hides.
    pub(super) fn modals<'a>(&'a self) -> impl FnMut() -> &'a ModalAccess {
        let mut modals = self.0.iter();
        move || modals.next().expect("an access of the same actions, in the same panel")
    }
}

pub(super) async fn modal_access<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
) -> laravel::Result<FieldAccess> {
    match form {
        Some(form) => {
            let mut access = form.access(user).await?;
            grant_select_modals(form, user, &mut access).await?;
            Ok(access)
        }
        None => Ok(FieldAccess::default()),
    }
}

pub(super) fn modal_with(form: Option<&FormSpec>, access: &FieldAccess) -> Option<Vec<schema::Component>> {
    form.map(|form| form.to_schema_for(access).components)
}

pub(super) async fn modal_for<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
) -> laravel::Result<Option<Vec<schema::Component>>> {
    Ok(modal_with(form, &modal_access(form, user).await?))
}

// The modal's fields that the user may change, or the input's `own` schema without a modal.
pub(super) async fn input_json_schema<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
    own: impl FnOnce() -> Schema + Send,
) -> laravel::Result<Schema> {
    match form {
        Some(form) => Ok(form.json_schema(Operation::Create, &form.access(user).await?)),
        None => Ok(own()),
    }
}

pub(super) async fn requires_file<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
) -> laravel::Result<bool> {
    match form.filter(|form| takes_uploads(form)) {
        Some(form) => Ok(form.requires_file(&form.field_access(user).await?)),
        None => Ok(false),
    }
}

#[cfg(feature = "dev-mcp")]
pub(super) fn declared_input(form: Option<&FormSpec>, own: impl FnOnce() -> Schema) -> Schema {
    form.map_or_else(own, |form| form.json_schema(Operation::Create, &FieldAccess::default()))
}

// A check (D29) stops here with a `204` once the input is valid, so the action never runs.
pub(crate) async fn validated<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
    input: RunInput,
) -> laravel::Result<Map<String, Value>> {
    // The request that queued the run or made the download's link took the password.
    if super::queued::is_running() || is_downloading() {
        return without_password(form, user, input).await;
    }
    let Some(form) = form else {
        input.stop_check()?;
        return Ok(Map::new());
    };
    let access = form.access(user).await?;
    let (values, states) = modal_values(form, user, input, &access).await?;
    let shown = form.fields().filter(|field| {
        field.is_current_password() && !field.is_hidden_on(Operation::Create) && !states.is_excluded(field.name())
    });
    check_current_passwords(shown.collect(), user, &values).await?;
    Ok(values)
}

// What `validated` answers for a run whose current password another request takes, with a blank one.
pub(super) async fn without_password<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
    input: RunInput,
) -> laravel::Result<Map<String, Value>> {
    let Some(form) = form else {
        input.stop_check()?;
        return Ok(Map::new());
    };
    let mut access = form.access(user).await?;
    for field in form.fields().filter(|field| field.is_current_password()) {
        access.hide(field.name());
    }
    let (values, _) = modal_values(form, user, input, &access).await?;
    Ok(blank_passwords(Some(form), values))
}

// `values` with a blank current password, for what outlives the request that took it. A typed input's `String` decodes
// from no missing value.
pub(super) fn blank_passwords(form: Option<&FormSpec>, mut values: Map<String, Value>) -> Map<String, Value> {
    for field in form.iter().flat_map(|form| form.fields()) {
        if field.is_current_password() {
            values.insert(field.name().to_owned(), Value::String(String::new()));
        }
    }
    values
}

async fn modal_values<U: Send + Sync + 'static>(
    form: &FormSpec,
    user: &U,
    input: RunInput,
    access: &FieldAccess,
) -> laravel::Result<(Map<String, Value>, FieldStates)> {
    let RunInput {
        values: input, check, ..
    } = input;
    let check = check.as_ref();
    let wording = crate::form::Wording::current().await;
    let confirms =
        check.is_none() && form.requires_confirmation(Operation::Create, &input, None, access, &HashSet::new());
    let (states, mut values) = form.resolve(Operation::Create, input, None, access, &[], &wording)?;
    let rules = laravel::validation::Rules::new();
    // The input is no record, so a `unique_in` check ignores none.
    let unique = crate::page::unique_in(form, None);
    Precognition::asked(
        check,
        form.validate_resolved(Operation::Create, &states, &mut values, access, rules, unique)
            .await,
    )?;
    // The input is no record, so no choice passes for being one that the record holds already.
    let keys = ItemKeys::default();
    Precognition::asked(
        check,
        form.check_dependent_options(Operation::Create, &values, &keys, None)
            .await,
    )?;
    Precognition::asked(check, form.check_search_results(Operation::Create, &values, None).await)?;
    Precognition::asked(
        check,
        form.check_new_tags(Operation::Create, &values, None, access).await,
    )?;
    if let Some(panel) = relating_panel::<U>(form).await? {
        check_relationships(
            form,
            user,
            &values,
            &related_resources(&panel, form),
            None,
            None,
            check,
            Operation::Create,
        )
        .await?;
    }
    stop_precognition_after_step(form, Operation::Create, user, &values, check).await?;
    if confirms {
        confirmation::require_recent::<U>().await?;
    }
    Ok((values, states))
}

// The panel whose resources bound the records that the modal's relationship selects choose, when it has some.
async fn relating_panel<U: Send + Sync + 'static>(form: &FormSpec) -> laravel::Result<Option<Arc<AnyPanel<U>>>> {
    if related_models(form).is_empty() {
        return Ok(None);
    }
    panel::current::<U>().await.map(Some)
}

pub(super) async fn option_labels<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
    values: &Map<String, Value>,
) -> laravel::Result<OptionLabels> {
    let Some(form) = form.filter(|form| !values.is_empty() || adds_choices(form.fields())) else {
        return Ok(OptionLabels::default());
    };
    let panel = relating_panel::<U>(form).await?;
    form_option_labels(panel.as_deref(), user, form, values, Operation::Create).await
}

// A run that takes no uploads fails here: its files can't be ones that the user uploaded.
async fn store_modal_files(
    form: Option<&FormSpec>,
    values: &mut Map<String, Value>,
    uploads: Option<&UploadTarget>,
) -> laravel::Result<StoredFiles> {
    let Some(form) = form.filter(|form| takes_uploads(form)) else {
        return Ok(StoredFiles::default());
    };
    let target = uploads.ok_or_else(|| {
        laravel::Error::msg("this action's modal uploads files, which only a resource's or a page's actions take")
    })?;
    store_files(form, target, values, None, None, &ItemKeys::default()).await
}

pub(super) async fn validated_with_files<U: Send + Sync + 'static>(
    form: Option<&FormSpec>,
    user: &U,
    input: RunInput,
    uploads: Option<&UploadTarget>,
) -> laravel::Result<(Map<String, Value>, StoredFiles)> {
    let mut values = validated(form, user, input).await?;
    let files = store_modal_files(form, &mut values, uploads).await?;
    Ok((values, files))
}

#[track_caller]
pub(crate) fn assert_no_uploads(name: &str, form: Option<&FormSpec>, place: &str) {
    if form.is_some_and(takes_uploads) {
        panic!("the action `{name}` can't upload files: {place} take no uploads, only a resource's and a page's do");
    }
}

// A check runs nothing, so the Precognition middleware's own throttle bounds it.
pub(super) async fn throttle<U: PanelUser>(
    rate_limit: Option<&RateLimit>,
    user: &U,
    scope: &str,
    check: Option<&Precognition>,
) -> laravel::Result<()> {
    let (Some(rate_limit), None) = (rate_limit, check) else {
        return Ok(());
    };
    let (path, actor, _) = crate::macro_support::written_by(user)?;
    let key = format!("halogen.action:{path}|{scope}|{actor}");
    let Some(notification) = &rate_limit.notification else {
        let panel = panel::current::<U>().await?;
        return crate::http::throttle(&panel, &key, rate_limit.limit).await;
    };
    let Err(too_many) = rate_limit::attempt(&key, rate_limit.limit).await? else {
        return Ok(());
    };
    notification(too_many.retry_after()).send()?;
    Err(too_many.into())
}

pub(crate) async fn ran_on_resource<U: Authenticatable>(user: &U, resource: &str, action: &str) -> laravel::Result<()> {
    let (panel, actor, origin) = written_by(user)?;
    dispatch_write(ResourceActionRan {
        panel,
        resource: resource.to_owned(),
        actor,
        origin,
        action: action.to_owned(),
    })
    .await
}

// What an action that the panel added to a resource changed of the record, it wrote through no form that the panel can
// compare, but what it reported.
pub(crate) async fn ran_on_record<U: Authenticatable>(
    user: &U,
    resource: &str,
    action: &str,
    (key, title): (Value, Option<String>),
    is_bulk: bool,
) -> laravel::Result<()> {
    let (panel, actor, origin) = written_by(user)?;
    let (resource, action) = (resource.to_owned(), action.to_owned());
    if is_bulk {
        return dispatch_write(BulkActionRan {
            panel,
            resource,
            key,
            title,
            actor,
            origin,
            action,
            changes: Vec::new(),
            action_changes: super::changes::reported(),
            batch: runs::batch().unwrap_or_default(),
        })
        .await;
    }
    dispatch_write(ActionRan {
        panel,
        resource,
        key,
        title,
        actor,
        origin,
        action,
        changes: Vec::new(),
        action_changes: super::changes::reported(),
    })
    .await
}

pub(crate) async fn ran_on_page<U: Authenticatable>(user: &U, page: &str, action: &str) -> laravel::Result<()> {
    let (panel, actor, origin) = written_by(user)?;
    dispatch_write(PageActionRan {
        panel,
        page: page.to_owned(),
        actor,
        origin,
        action: action.to_owned(),
    })
    .await
}

pub(super) async fn ran_on_panel<U: Authenticatable>(user: &U, action: &str) -> laravel::Result<()> {
    let (panel, actor, origin) = written_by(user)?;
    dispatch_write(PanelActionRan {
        panel,
        actor,
        origin,
        action: action.to_owned(),
    })
    .await
}
