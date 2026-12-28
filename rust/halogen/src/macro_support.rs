//! What the code that Halogen's macros generate names: `#[halogen::resource]`,
//! `#[halogen::relation_manager]`, `#[halogen::page]`, `#[derive(halogen::DatabaseNotificationStore)]` and the
//! derives.
//!
//! An application never names these items: it reaches them through what the macros generate, and
//! the builders, traits and test helpers of the other modules are its API. They are public because
//! the generated code lives in the application's crate, and they change with the macros, outside the
//! stability promise of the rest of the crate.

pub use crate::accounts::app_authentication::remaining_recovery_codes;
pub use crate::action::actions::ActionsSpec;
pub use crate::action::bulk::{BulkActionsSpec, BulkOutcome};
pub use crate::action::followed::{FollowedRun, RETRY_AFTER, end_run};
pub use crate::action::form_action::{FormActionEntry, form_actions_problem};
pub use crate::action::input::{InputOf, Normalize, input_json_schema, normalize_input};
pub use crate::action::queued::{RUN_TIMEOUT as QUEUED_RUN_TIMEOUT, finish_run, queued_actions, run_chunk};
pub use crate::action::run::RunInput;
pub use crate::action::undo::keep_version as keep_undo_version;
pub use crate::activity_log::links::{Links, tell_links};
pub use crate::activity_log::page::ActivityReach;
pub use crate::activity_log::runs::{REORDER, dispatch_as, dispatch_unlogged};
pub use crate::activity_log::store::key_text;
pub use crate::activity_log::timeline::opened_pages;
pub use crate::console::default_order::default_order;
pub use crate::console::doctor::{DatabaseColumn, DatabaseIndex, Inspection, relation_keys};
pub use crate::dashboard_layouts::store::placed_widgets;
#[cfg(feature = "dev-mcp")]
pub use crate::dev_mcp::{ModelUsers, OtherUsers, ResourceDeclaration, Users, policy_methods, resource_declaration};
pub use crate::discussions::context::{DiscussionKey, RecordDiscussion};
pub use crate::discussions::store::{lost_answers_until, stored_answer, ulid_after};
pub use crate::entries::infolist::InfolistSpec;
pub use crate::export::queued::{CHUNK_TIMEOUT, PLAN_TIMEOUT};
pub use crate::export::spec::{Export, ExportRequest, ExportSpec};
pub use crate::form::fields::relation::RelatedKeys;
pub use crate::form::input::{FormInput, to_wire};
pub use crate::form::json_schema::of as member_json_schema;
pub use crate::form::passwords::Passwords;
pub use crate::form::spec::FormSpec;
pub use crate::import::workflow::{ImportedRow, LIST_ATTRIBUTE};
pub use crate::model_column::{HasExistsRule, HasKey, HasQuery, HasUniqueInRule, HasUniqueRule, KeyOf, StoredRecords};
#[cfg(feature = "passkeys")]
pub use crate::model_database::holds_passkey;
pub use crate::model_database::{connection, is_null, lost_race, positions, tokens_table, transaction};
pub use crate::model_type::ModelType;
pub use crate::page::nested_problems;
pub use crate::panel::AbilityList;
pub use crate::records::search::FoundRecord;
pub use crate::records::shape::withheld_title;
#[cfg(feature = "dev-mcp")]
pub use crate::resource::ResourceDevelopment;
pub use crate::resource::attributes::{attribute_of, attributes_of};
pub use crate::resource::decisions::{Decisions, ReadRecord, decided, reading};
pub use crate::resource::engine::actions::{ActionRun, Selected, run_action, run_bulk, run_related_action};
pub use crate::resource::engine::aggregates::{Aggregated, Aggregation, Split};
pub use crate::resource::engine::boot::table_problems;
pub use crate::resource::engine::children::{ChildFact, tenant_create};
pub use crate::resource::engine::columns::{
    ColumnFact, ColumnKind, ColumnType, DateColumn, Decoded, DescribedColumn, GroupedColumn, Named, NullableColumn,
    NumberColumn, OtherColumn, RequiredColumn, TextColumnType, TypedColumn, UndescribedColumn, UnsearchedColumnType,
    UntypedColumn, ValueColumnType,
};
pub use crate::resource::engine::deletes::{
    DeleteWrite, Deleting, RecordDelete, Trash, delete, deleted_twice, force_delete, restorable, restore, restore_key,
};
pub use crate::resource::engine::export::{export, export_chunk, plan_export};
pub use crate::resource::engine::facts::{RecordFacts, facts_of};
pub use crate::resource::engine::finders::{
    find_key, first_record, key_value, no_record, record_json, required_columns, route_key, route_key_by_key,
    route_key_of,
};
pub use crate::resource::engine::global_search::{all_results, global_searched, order_found};
pub use crate::resource::engine::imports::{has_imported_rows_table, import_row, imported_lines, prune_imported_rows};
pub use crate::resource::engine::join_rows::{JOIN_ROW, JoinRowValue, LoadJoinRow, SaveJoinRow};
pub use crate::resource::engine::links::{JoinRowValues, LinkFact};
pub use crate::resource::engine::list::Listed;
pub use crate::resource::engine::list::{expansion, index, matching_keys, summaries, tab_counts};
pub use crate::resource::engine::managers::{
    BoundRelation, LINKED, ManagesRelation, RelatedResource, add_join_rows, join_row_problems, join_row_schema,
    link_actions, link_problems, needs_update, option_form_problems, page_keys, related_resource, validate_join_row,
};
pub use crate::resource::engine::model::ModelFacts;
pub use crate::resource::engine::options::{
    can_choose, link_options, linkable, offer_related, record_options, record_options_for, reported_titles,
};
pub use crate::resource::engine::records::Records;
pub use crate::resource::engine::related::related_problems;
pub use crate::resource::engine::relations::{
    ReadsRelatedTitle, ReadsTitleAlone, RelatedPeek, RelatedTitle, RelatesOne, RelatesSeveral, RelationColumn,
    RelationFact, related_links, related_peeks,
};
pub use crate::resource::engine::source::{ModelSource, RecordSource};
pub use crate::resource::engine::viewer::Viewer;
pub use crate::resource::engine::writer::{ChildAccess, Writer, Writing};
pub use crate::resource::engine::writes::{
    CreatedTranslations, EditForm, Mask, PlainColumn, RecordSave, RecordVersions, Saved, SavedPage, SecretColumn,
    WriteFacts, changes, store, update,
};
pub use crate::resource::engine::{ResourceEngine, RowAnswers, VersionedActions};
pub use crate::resource::writes::database_transactions;
pub use crate::resource::{
    Abilities, BoxFuture, Declared, DeclaredResource, Exposure, FormRecord, IndexRecords, Labels, LensSpec, Missing,
    Narrowing, NavigationFacts, OptionalMethod, OptionalMethods, PageHeader, PageHeaders, PageReader, PanelFilters,
    ParentRecord, Policy, Preview, ProgramReader, Reader, RecordLessPage, RecordMethod, RecordOptions, RecordPages,
    Related, Reordering, ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities,
    ResourceDiscussions, ResourceExports, ResourceFacts, ResourceGlobalSearch, ResourceImports, ResourceNavigation,
    ResourceParts, ResourcePolicy, ResourceReads, ResourceSchema, ResourceTenancy, ResourceWrites, Revisions,
    SavedRecord, SchemaAnswer, Seen, TableActions, TableActionsAccess, TableAnswer, TableQuery, TypedResource, Update,
    UserMethod, bound_slug, build_lenses, configured_labels, decode_key, edit_attributes, nested_parent, parse_key,
    registration_slug,
};
pub use crate::resource_url::current_url;
pub use crate::store::declaration::{
    StoreDeclaration, StorePages, StoreParts, StoreResource, StoreRules, delete_record as delete_store_record,
    page_url as store_page_url, row_labels, url as store_url, url_at,
};
pub use crate::store::hooks::{
    DataHook, NotificationHook, PageHeadingHook, RecordDataHook, RecordHeadingHook, RecordHook, RedirectHook,
    StoreAdditions, StoreRegistration, UserHook, WrittenHooks,
};
pub use crate::table::filters::select_filter::option_text;
pub use crate::table::spec::TableSpec;
pub use crate::tenancy::ownership::{ModelOwner, TenantType, owner_of, register_owner, tenant_owning, tenant_problems};
pub use crate::trace::Trace;

use std::pin::Pin;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::config::queue::ConnectionConfig;
use serde_json::{Map, Value};

use crate::events::{ActionRan, FieldChange, Origin, PANEL, RecordUpdated};
use crate::form::{Field, FieldAccess, FormData, FormValue, Operation, SelectModals};
use crate::http::memo;
use crate::model_column::ModelColumn;
use crate::resource::{Asker, ErasedRecord, UserTable};
use crate::schema;
use crate::tenancy::TenantOwnership;
use crate::{PanelUser, Resource};

/// A model, as `#[halogen::resource(model = ..)]` and a relation manager's owner name one, which says
/// so in the first error of a struct that isn't one.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a model",
    label = "not a `#[model]` struct",
    note = "write `#[model]` on `{Self}`, or name a model of the application"
)]
pub trait IsModel {}

impl<T: laravel::model::Model> IsModel for T {}

/// The future that `make` returns, built in a call of its own and kept on the heap, since an
/// unoptimized build keeps room in each poll for every future that it builds.
pub fn boxed<'a, T, F>(make: impl FnOnce() -> F) -> BoxFuture<'a, T>
where
    F: Future<Output = laravel::Result<T>> + Send + 'a,
{
    pinned(make)
}

/// Whether `field` keeps a plugin's related value in rows of its own, which no column of the model
/// holds.
pub fn keeps_related_value(field: &crate::form::Field) -> bool {
    field.related_value().is_some()
}

/// What the related value that `field` keeps can't work with.
pub fn related_value_problems(field: &crate::form::Field) -> Vec<String> {
    field.related_value().map(|value| value.problems()).unwrap_or_default()
}

/// The message that refuses a record that a link can't take, in the request's locale.
pub async fn invalid_record() -> String {
    crate::form::word("validation.record").await
}

/// Dispatches `event`, with the listeners' futures on the heap, as [`boxed`] keeps them.
pub fn dispatch<E: Send + Sync + 'static>(event: E) -> BoxFuture<'static, ()> {
    boxed(|| laravel::event::dispatch(event))
}

/// Dispatches `event`, one of a write's, as [`dispatch`] does. Outside a transaction the write is saved already, so a
/// listener's failure is reported, as [`transaction`] reports one that comes after its commit.
pub fn dispatch_write<E: Send + Sync + 'static>(event: E) -> BoxFuture<'static, ()> {
    boxed(async || match dispatch(event).await {
        Err(error) if laravel::db::observe_transaction().is_none() => {
            laravel::report(error);
            Ok(())
        }
        dispatched => dispatched,
    })
}

/// Awaits `dispatch`. The `sync` queue runs the job inside it, so there it takes a task of its own, whose
/// stack isn't the request's and which a client that leaves doesn't cancel halfway.
pub async fn enqueue<T, D>(dispatch: D) -> laravel::Result<T>
where
    T: Send + 'static,
    D: IntoFuture<Output = laravel::Result<T>, IntoFuture: Send + 'static>,
{
    if runs_jobs_inline() {
        return laravel::task::spawn(dispatch.into_future()).await?;
    }
    dispatch.await
}

fn runs_jobs_inline() -> bool {
    let config = laravel::config();
    matches!(
        config.queue.connections.get(&config.queue.default),
        Some(ConnectionConfig::Sync)
    )
}

// `boxed` for a future that can't be named as `Send`, such as an async closure's.
#[inline(never)]
pub(crate) fn pinned<F: Future>(make: impl FnOnce() -> F) -> Pin<Box<F>> {
    Box::pin(make())
}

/// The URL of `page` of the resource at `slug` in the request's panel, as
/// [`current_url`] gives it, with a record's page by the route key that `route_key` reads of it.
pub fn page_url<U: PanelUser, M: ?Sized>(
    page: crate::ResourcePage<'_, M>,
    slug: &str,
    simple: bool,
    route_key: impl FnOnce(&M) -> laravel::Result<String>,
) -> laravel::Result<String> {
    let mut key = String::new();
    current_url::<U, str>(page.by_route_key(&mut key, route_key)?, slug, simple)
}

/// `page` with its record's route key in place of the record, as `route_key` reads it, kept in
/// `key`.
pub fn by_route_key<'k, M: ?Sized>(
    page: crate::ResourcePage<'_, M>,
    key: &'k mut String,
    route_key: impl FnOnce(&M) -> laravel::Result<String>,
) -> laravel::Result<crate::ResourcePage<'k, str>> {
    page.by_route_key(key, route_key)
}

/// Whether one of `places`, a resource's rows and record pages' headers, shows
/// [`ImpersonateAction`](crate::action::ImpersonateAction).
pub fn offers_impersonation<U: Send + Sync + 'static>(places: &[&ActionsSpec<U>]) -> bool {
    places.iter().any(|actions| actions.offers_impersonation())
}

/// The panel, the actor and the origin of a write by `user`, which the write events that the
/// generated code dispatches carry.
pub fn written_by<U: Authenticatable>(user: &U) -> laravel::Result<(String, Value, Origin)> {
    let panel = laravel::context::get_hidden(PANEL).unwrap_or_default();
    Ok((panel, serde_json::to_value(user.auth_id())?, Origin::current()))
}

/// The event of an update that [`written_by`] tells of, on the record of `resource` whose key is `key`.
pub fn record_updated(
    (panel, actor, origin): (String, Value, Origin),
    resource: &str,
    key: Value,
    title: Option<String>,
    changes: Vec<FieldChange>,
) -> RecordUpdated {
    RecordUpdated {
        panel,
        resource: resource.to_owned(),
        key,
        title,
        actor,
        origin,
        changes,
    }
}

/// The event of a run of `action` that [`written_by`] tells of, on the record of `resource` whose key is `key`.
pub fn action_ran(
    (panel, actor, origin): (String, Value, Origin),
    resource: &str,
    key: Value,
    title: Option<String>,
    action: &str,
    changes: Vec<FieldChange>,
) -> ActionRan {
    ActionRan {
        panel,
        resource: resource.to_owned(),
        key,
        title,
        actor,
        origin,
        action: action.to_owned(),
        changes,
        action_changes: Vec::new(),
    }
}

/// What `user` may do of `ability`, a method that the panel names: what the request's panel's
/// [`authorize_with`](crate::Panel::authorize_with) hooks answer, or `check` when they all pass. A guest
/// and an ability without a name, a closure's, skip the hooks.
pub fn hooked<'a, U: Send + Sync + 'static>(
    ability: Option<crate::PolicyAbility>,
    user: Option<&'a U>,
    check: BoxFuture<'a, laravel::auth::Access>,
) -> BoxFuture<'a, laravel::auth::Access> {
    Box::pin(async move {
        if let (Some(ability), Some(user)) = (ability, user)
            && let Some(allowed) = crate::panel::before(user, ability).await?
        {
            return Ok(laravel::auth::Access::from(allowed));
        }
        check.await
    })
}

/// The condition that keeps the records of `model` out of the trash, when the panel's resource of
/// that model soft-deletes them, which a relationship's aggregates over its records filter by: the
/// panel that serves the request, or whose request dispatched the current job. None when the panel
/// has no resource of `model`, or its resource doesn't soft-delete its records.
pub(crate) fn untrashed_condition<U: PanelUser>(
    model: std::any::TypeId,
) -> BoxFuture<'static, Option<laravel::db::Condition>> {
    Box::pin(async move {
        let panel = crate::panel::current::<U>().await?;
        Ok(panel
            .resource_of(model)
            .and_then(|resource| resource.writes())
            .and_then(|writes| writes.untrashed()))
    })
}

/// The condition that a total over the records of `model` filters by, in a list of records that the tenants own as
/// `listed` tells: out of the trash, as [`untrashed_condition`] tells, and the current tenant's. A record that one tenant
/// alone reaches relates no other's.
pub(crate) fn counted_condition<U: PanelUser>(
    model: std::any::TypeId,
    listed: TenantOwnership,
) -> BoxFuture<'static, Option<laravel::db::Condition>> {
    Box::pin(async move {
        let untrashed = untrashed_condition::<U>(model).await?;
        let panel = crate::panel::current::<U>().await?;
        let tenant = panel
            .resource_of(model)
            .and_then(|resource| resource.tenancy())
            .and_then(|tenancy| tenancy.tenant_condition())
            .filter(|_| crate::tenancy::spans_tenants_in(&panel, listed));
        Ok(match (untrashed, tenant) {
            (Some(untrashed), Some(tenant)) => Some(untrashed & tenant),
            (untrashed, tenant) => untrashed.or(tenant),
        })
    })
}

/// The edit page's form as `user` may see it when the record's form is locked: by the resource's
/// `form_locked`, whose `reason` the page shows above the fields as a warning, or by the form's
/// [`disabled_when`](crate::form::Form::disabled_when) over `record`, the stored record. Every field is then
/// read-only. `None` when neither locks it.
pub async fn locked_form<U: Send + Sync + 'static>(
    form: &FormSpec,
    user: &U,
    record: &Map<String, Value>,
    reason: Option<String>,
) -> laravel::Result<Option<(schema::Form, FieldAccess)>> {
    if reason.is_none() && !form.is_disabled_for(record) {
        return Ok(None);
    }
    let access = form.field_access(user).await?;
    Ok(Some(locked_by(form, access, reason)))
}

fn locked_by(form: &FormSpec, mut access: FieldAccess, reason: Option<String>) -> (schema::Form, FieldAccess) {
    access.lock_others(form, &[]);
    let mut locked = schema::Form {
        locked: true,
        ..form.to_schema_for(&access)
    };
    if let Some(reason) = reason {
        let notice = schema::Callout {
            heading: reason,
            status: Some(schema::Status::Warning),
            ..schema::Callout::default()
        };
        locked.components.insert(0, notice.into());
    }
    (locked, access)
}

/// The form of `operation`'s page of `record`, where it isn't the one that the resource's other pages
/// show `user`: locked, as [`locked_form`] gives it for an edit, or with the layouts of related
/// records as the policies of their resources let the user see them.
pub async fn record_form<U: PanelUser>(
    resource: &dyn Resource<U>,
    edit: &EditForm<'_>,
    user: &U,
    operation: Operation,
    record: &ErasedRecord<'_>,
    attributes: &Map<String, Value>,
    reason: Option<String>,
) -> laravel::Result<Option<(schema::Form, FieldAccess)>> {
    let form = edit.form;
    let is_locked = operation == Operation::Edit && (reason.is_some() || form.is_disabled_for(attributes));
    let related = related_access(resource, edit, user, Some(record)).await?;
    if !is_locked && related == FieldAccess::default() {
        return Ok(None);
    }
    if is_locked {
        let mut access = form.field_access(user).await?;
        access.narrow(&related);
        return Ok(Some(locked_by(form, access, reason)));
    }
    let mut access = FieldAccess::clone(&*field_access(resource, form, user).await?);
    access.narrow(&related);
    Ok(Some((form.to_schema_for(&access), access)))
}

/// [`field_access`] on `record`, without the layouts of the related records that the policies of their
/// resources keep from `user` there.
pub(crate) async fn record_form_access<U: PanelUser>(
    resource: &dyn Resource<U>,
    edit: &EditForm<'_>,
    user: &U,
    record: &ErasedRecord<'_>,
) -> laravel::Result<FieldAccess> {
    let mut access = FieldAccess::clone(&*field_access(resource, edit.form, user).await?);
    access.narrow(&related_access(resource, edit, user, Some(record)).await?);
    Ok(access)
}

async fn related_access<U: PanelUser>(
    resource: &dyn Resource<U>,
    edit: &EditForm<'_>,
    user: &U,
    record: Option<&ErasedRecord<'_>>,
) -> laravel::Result<FieldAccess> {
    if !edit.form.fields().any(Field::edits_related_record) {
        return Ok(FieldAccess::default());
    }
    let panel = crate::panel::current::<U>().await?;
    let related = panel.related_resources(resource);
    edit.related_access(&Writing::new(user, &related), record).await
}

/// `access`, what `user` may do with the fields of a create by `resource`, without the layouts of the
/// related records that they may not create.
///
/// # Errors
///
/// A `403` when the record can't do without one of them.
pub async fn create_access<U: PanelUser>(
    resource: &dyn Resource<U>,
    edit: &EditForm<'_>,
    user: &U,
    mut access: FieldAccess,
) -> laravel::Result<FieldAccess> {
    access.narrow(&related_access(resource, edit, user, None).await?);
    Ok(access)
}

/// Gives `table` what it needs of `model`: the foreign keys of its relations, and what its indexes
/// hold of the columns that a user who sees every column searches, the text columns of its full-text
/// index, those of `model` that the search folds, and the fields of its search engine's.
pub fn read_model(table: &mut TableSpec, model: &ModelFacts) {
    table.foreign_keys = model.foreign_keys();
    table.index_full_text(|name| model.is_text_column(name));
}

/// The milliseconds of a resource's `autosave` delay, as its schema carries them.
pub fn milliseconds(delay: impl Into<laravel::time::ZonedDateTimeArithmetic>) -> u32 {
    u32::try_from(crate::time::exact(delay).as_millis()).unwrap_or(u32::MAX)
}

/// The schema of a resource's `table`, whose records' title is the column `title`, which heads each
/// record's card unless the table places its columns on the card itself.
pub fn resource_table(table: &TableSpec, title: Option<&str>) -> schema::Table {
    table.to_titled_schema(title)
}

/// The record that the edit or View page starts from, typed by its model `M`, for its resource's
/// `mutate_before_fill`.
pub fn form_data<M>(record: Map<String, Value>) -> FormData<M> {
    FormData::from_values(record)
}

/// The record that `mutate_before_fill` changed, as the page receives it.
pub fn form_values<M>(data: FormData<M>) -> Map<String, Value> {
    data.into_values()
}

/// Checks `values`, the whole input of a resource without pages, by each of `rules`, the input's own and the
/// resource's, as a request's input is checked before it decodes, and then decodes them as the input `I`. Every
/// failed rule is in the one `422`.
///
/// # Errors
///
/// The `422` of the failed rules or of a value that doesn't decode, a `400` for values that don't fit `I`, and the
/// error of a rule that can't run.
pub async fn check_input<I: crate::Input>(
    values: &Map<String, Value>,
    rules: [laravel::validation::Rules; 2],
) -> laravel::Result<()> {
    let mut errors = laravel::validation::InvalidInput::new();
    for rules in rules {
        match rules.validate(values).await {
            Ok(()) => {}
            Err(laravel::validation::ValidationError::Invalid(invalid)) => {
                for (field, messages) in invalid.errors() {
                    for message in messages {
                        errors.add(field, message);
                    }
                }
            }
            Err(laravel::validation::ValidationError::Failed(error)) => return Err(error),
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }
    I::decode(values.clone()).map(drop)
}

/// `record`, a record of a resource without pages over the model `M`, as its representation `T` reads it.
///
/// # Errors
///
/// When `record` isn't an `M`, or `T` doesn't serialize.
pub fn represent<M, T>(record: &ErasedRecord<'_>) -> laravel::Result<Value>
where
    M: Send + Sync + 'static,
    T: serde::Serialize + for<'a> From<&'a M>,
{
    Ok(serde_json::to_value(T::from(record.downcast_ref::<M>()?))?)
}

/// What the application's own code reaches of a resource: everything it has.
pub const fn program_exposure() -> Exposure {
    Exposure::whole()
}

/// `exposure`, which reads the records of a resource without pages as `T` unless it replaces it.
pub fn represented<M, T>(mut exposure: Exposure) -> Exposure
where
    M: Send + Sync + 'static,
    T: serde::Serialize + schemars::JsonSchema + for<'a> From<&'a M>,
{
    exposure
        .representation
        .get_or_insert_with(crate::resource::Representation::of::<M, T>);
    exposure
}

/// `exposure`, which writes a record of a resource without pages from the values of its input `I`.
pub fn taking<I: crate::Input>(mut exposure: Exposure) -> Exposure {
    exposure.input = Some(crate::resource::InputMapping::whole::<I>());
    exposure
}

/// What `ai` and `api` open that the resource without pages `resource` can't write: a create or an update without its
/// `input`, or through an input of the access, which fills a form.
pub fn pageless_write_problems(resource: &str, ai: &Exposure, api: &Exposure, has_input: bool) -> Vec<String> {
    let mut problems = Vec::new();
    for (hook, exposure) in [("ai", ai), ("api", api)] {
        if exposure.input.is_some() {
            problems.push(format!(
                "{resource}'s `{hook}` takes an input that fills a form, which a resource without pages has none of: its \
                 own `input = ..` takes the write"
            ));
        } else if !has_input && (exposure.creates || exposure.updates) {
            problems.push(format!(
                "{resource}'s `{hook}` opens creating or updating a record, which a resource without pages writes from \
                 its `input = ..` alone: name the input, or open neither"
            ));
        }
    }
    problems
}

/// The form of `resource` as `user` may see it, with the modals of its relationship selects that the
/// related models' resources let them open.
pub async fn form_for<U: PanelUser>(
    resource: &dyn Resource<U>,
    form: &FormSpec,
    user: &U,
) -> laravel::Result<(schema::Form, FieldAccess)> {
    let access = form_access(resource, form, user).await?;
    Ok((form.to_schema_for(&access), FieldAccess::clone(&access)))
}

/// What `user` may do with the fields of `form`, the form of `resource`, with the modals of its
/// relationship selects that the related models' resources let them open. The policies answer once
/// per request.
pub async fn form_access<U: PanelUser>(
    resource: &dyn Resource<U>,
    form: &FormSpec,
    user: &U,
) -> laravel::Result<Arc<FieldAccess>> {
    let access = async {
        let mut access = FieldAccess::clone(&*field_access(resource, form, user).await?);
        form.start_for(user, &mut access).await?;
        Ok::<_, laravel::Error>(Arc::new(access))
    };
    memo::once_borrowed((form.id, Asker::of(Some(user))?), access).await
}

/// [`form_access`] without the values that the create page starts with.
pub async fn field_access<U: PanelUser>(
    resource: &dyn Resource<U>,
    form: &FormSpec,
    user: &U,
) -> laravel::Result<Arc<FieldAccess>> {
    let access = async {
        let mut access = form.field_access(user).await?;
        grant_select_modals(resource, form, user, &mut access).await?;
        Ok::<_, laravel::Error>(Arc::new(access))
    };
    memo::once_borrowed(("fields", form.id, Asker::of(Some(user))?), access).await
}

/// `table` as `user`, or a guest when `user` is `None`, sees it. The policies answer once per request,
/// so the page's schema, its records, their counts, keys and files, and the actions on them all read
/// one table.
pub async fn table_for<U: PanelUser>(table: &TableSpec, user: Option<&U>) -> laravel::Result<Arc<UserTable>> {
    let seen = async { Ok::<_, laravel::Error>(Arc::new(UserTable::new(table, table.access(user).await?))) };
    memo::once_borrowed((table.id, Asker::of(user)?), seen).await
}

/// What `user` may do with the fields of `form` on the create page of `resource`, as [`form_access`]
/// gives it, starting with the values of `fill`, by field, which the page's URL's `fill[..]` sets:
/// each value that `decode` reads as its column's, for a field that a create writes and that the user
/// may see and change. Any other value is left out.
pub async fn fill_access<U: PanelUser>(
    resource: &dyn Resource<U>,
    form: &FormSpec,
    user: &U,
    fill: Map<String, Value>,
    decode: fn(&str, Value) -> Option<Value>,
) -> laravel::Result<FieldAccess> {
    let shown = form_access(resource, form, user).await?;
    let mut access = FieldAccess::clone(&shown);
    for (name, value) in fill {
        let mut fields = form.fields().filter(|field| field.name() == name).peekable();
        let Some(column) = fields.peek().map(|field| field.name()) else {
            continue;
        };
        let fillable = fields.all(|field| {
            field.is_writable_on(Operation::Create)
                && !field.is_extra_input()
                && !field.is_filled_on_create()
                && !access.is_locked(field.name())
        });
        if let Some(value) = decode(&name, value).filter(|_| fillable) {
            access.fill(column, value);
        }
    }
    Ok(access)
}

/// Grants `user` the modals of the relationship selects of `form` that they may change, as the panel's
/// resource of each related model allows: creating a record under its `create`, editing the chosen
/// one, which its `update` decides per record, and choosing from its table. A user whom the related
/// resource doesn't allow to `view_any` gets none, as the select offers them no record.
async fn grant_select_modals<U: PanelUser>(
    resource: &dyn Resource<U>,
    form: &FormSpec,
    user: &U,
    access: &mut FieldAccess,
) -> laravel::Result<()> {
    let fields: Vec<_> = form
        .fields()
        .filter(|field| !access.is_locked(field.name()))
        .filter_map(|field| Some((field.name(), field.relationship()?)))
        .filter(|(_, options)| options.opens_modals())
        .collect();
    let morphs: Vec<_> = form
        .fields()
        .filter(|field| !access.is_locked(field.name()))
        .filter_map(|field| Some((field.name(), field.morph()?)))
        .filter(|(_, morph)| morph.types.iter().any(|(_, options)| options.opens_modals()))
        .collect();
    if fields.is_empty() && morphs.is_empty() {
        return Ok(());
    }
    let panel = crate::panel::current::<U>().await?;
    // Each type's records are its own resource's, which decides its modals as a select's related resource does.
    for (field, morph) in morphs {
        for (kind, options) in morph.types.iter().filter(|(_, options)| options.opens_modals()) {
            let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
                continue;
            };
            if !related.authorization().can_view_any(Some(user)).await? {
                continue;
            }
            let modals = SelectModals {
                create_option_form: options.has_create_option_form()
                    && related.authorization().can_create(user).await?,
                edit_option_form: options.has_edit_option_form(),
                table_select: options.has_table_select(),
            };
            access.grant_type_modals(field, kind, modals);
        }
    }
    for (field, options) in fields {
        let Some(related) = panel.related(Some(user), resource, field).await? else {
            continue;
        };
        let modals = SelectModals {
            create_option_form: options.has_create_option_form() && related.authorization().can_create(user).await?,
            edit_option_form: options.has_edit_option_form(),
            table_select: options.has_table_select(),
        };
        access.grant_select_modals(field, modals);
    }
    Ok(())
}

/// `value`, as a query string sends it, as the JSON of a value of the column, when it is one.
pub fn query_value<M, C: ModelColumn<M>>(_: C, value: Value) -> Option<Value>
where
    C::Value: FormValue,
{
    let value = <C::Value as FormValue>::from_query(value);
    <C::Value as FormValue>::decode(value).map(<C::Value as FormValue>::encode)
}

/// `url` with the values of `data` as its `fill[..]`, which the create page starts its fields with:
/// a list as one `fill[name][]` for each item, and `null` as an empty value.
pub fn fill_url<M>(url: String, data: FormData<M>) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    for (name, value) in data.into_values() {
        match value {
            Value::Array(items) => {
                for item in items {
                    query.append_pair(&format!("fill[{name}][]"), &query_text(item));
                }
            }
            value => {
                query.append_pair(&format!("fill[{name}]"), &query_text(value));
            }
        }
    }
    let query = query.finish();
    if query.is_empty() {
        url
    } else {
        format!("{url}?{query}")
    }
}

/// `url` with the query that opens the modal of the action named `action` on the record whose route
/// key is `key`, as `?action=publish&record=12`.
pub fn action_url(url: String, action: &str, key: &(impl laravel::url::RouteParam + ?Sized)) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("action", action)
        .append_pair("record", &key.to_route_param())
        .finish();
    format!("{url}?{query}")
}

/// The URL of a record's relation page: `view`, the URL of its View page, then the slug of the relation
/// named `relationship`.
pub fn relation_url(view: &str, relationship: &str) -> String {
    format!("{view}/{}", crate::page::relation_slug(relationship))
}

/// A JSON value as a query string's text.
fn query_text(value: Value) -> String {
    match value {
        Value::String(text) => text,
        Value::Null => String::new(),
        value => value.to_string(),
    }
}

/// `query` with the custom filters' values that their forms' rules accept, which every read of the
/// list validates before it filters by them.
pub(crate) async fn validate_filters(
    table: &TableSpec,
    mut query: TableQuery,
    viewer: &dyn Viewer,
) -> laravel::Result<TableQuery> {
    query.filters = table.validate_filters(query.filters, viewer).await?;
    Ok(query)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use laravel::task;
    use laravel::testing::prelude::*;
    use tokio::sync::Notify;

    use super::*;

    fn on(connection: &str) -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("QUEUE_CONNECTION", connection)
            .create()
    }

    fn sync() -> Application {
        on("sync")
    }

    fn database() -> Application {
        on("database")
    }

    // Drops the dispatch once its work has started, as the server drops the request of a client that left, and
    // answers whether the work went on to its end.
    async fn ends_without_its_request() -> bool {
        let (started, resume) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
        let ended = Arc::new(AtomicBool::new(false));
        let work = {
            let (started, resume, ended) = (Arc::clone(&started), Arc::clone(&resume), Arc::clone(&ended));
            async move {
                started.notify_one();
                resume.notified().await;
                ended.store(true, Ordering::SeqCst);
                started.notify_one();
                Ok(())
            }
        };
        task::select! {
            _ = enqueue(work) => panic!("the dispatch waits for its work"),
            () = started.notified() => {}
        }
        resume.notify_one();
        let _ = task::timeout(1.seconds(), started.notified()).await;
        ended.load(Ordering::SeqCst)
    }

    #[laravel::test(app = sync)]
    async fn a_job_that_sync_runs_ends_after_its_client_left(_app: Application) {
        assert!(ends_without_its_request().await);
    }

    #[laravel::test(app = database)]
    async fn a_dispatch_to_a_worker_takes_no_task(_app: Application) {
        assert!(!ends_without_its_request().await);
    }

    #[laravel::test(app = sync)]
    async fn a_job_that_sync_runs_has_the_requests_context_and_answers_its_error(_app: Application) {
        laravel::context::add_hidden("halogen.test", "the request's");
        let read: Option<String> = enqueue(async { Ok(laravel::context::get_hidden("halogen.test")) })
            .await
            .expect("the work's answer");
        assert_eq!(read.as_deref(), Some("the request's"));

        let failed = enqueue(async { Err::<(), _>(laravel::abort_with(409, "The export failed.")) }).await;
        assert_eq!(failed.expect_err("the work's error").status(), 409);
    }
}
