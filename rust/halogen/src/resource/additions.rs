use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::db::Builder;
use schemars::Schema;
use serde::Serialize;
use serde_json::{Map, Value};

use super::capabilities::Sealed;
use super::engine::aggregates::{Aggregated, Aggregation};
use super::writes::database_transactions;
use super::{
    BoxFuture, ErasedRecord, Exposure, FormRecord, IndexRecords, Narrowing, PageHeader, PageHeaders, ParentRecord,
    RecordAbility, RecordLessPage, RecordOptions, Resource, ResourceActions, ResourceActivityLog,
    ResourceAuthorization, ResourceCapabilities, ResourceDiscussions, ResourceExports, ResourceGlobalSearch,
    ResourceIdentity, ResourceImports, ResourceNavigation, ResourceReads, ResourceSchema, ResourceTenancy,
    ResourceWrites, RunsOn, SchemaAnswer, TableActions, TableAnswer, TableQuery, ViewedRecords,
};
use crate::action::changes;
use crate::action::{
    ActionResult, AddedAction, BulkCheck, BulkOutcome, PanelBulkAction, PanelRecordAction, PanelResourceAction,
    Placement, PreparedBulk, QueuedRun, RecordOutcome, Skip,
};
use crate::broadcast::LiveEvent;
use crate::console::doctor::Inspection;
use crate::entries::infolist::InfolistSpec;
use crate::events::FieldChange;
use crate::form::{Field, FieldAccess, FormSpec};
use crate::i18n::Label;
use crate::macro_support::FormActionEntry;
use crate::panel::AbilityList;
use crate::records::ExposedSchema;
use crate::relation_manager::RelationManager;
use crate::schema::{self, props::ColumnSummaries};
use crate::table::callback::KeysClosure;
use crate::table::spec::{FilterSpec, TableSpec};
use crate::table::{ByQuery, SelectFilter, TableFilter};
use crate::widgets::WidgetConfiguration;
use crate::{NotificationAction, ResourcePage};

/// The values of a [`PanelColumn`] for the records of one page of a list: an `async fn` or an async
/// closure that takes the resource's slug, the route keys of the page's records and the user, or
/// none for a guest, and returns a value by route key. A record without one shows an empty cell.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't compute a column's values for a `{U}`",
    label = "expected an async closure or function that takes `&str`, `&[String]` and `Option<&{U}>`",
    note = "write it as `async fn pins(slug: &str, keys: &[String], user: Option<&{U}>) -> \
            laravel::Result<BTreeMap<String, Value>>`; its future must be `Send`"
)]
pub trait ColumnValues<'a, U: 'a>: Fn(&'a str, &'a [String], Option<&'a U>) -> Self::Future {
    /// The values' future.
    type Future: Future<Output = laravel::Result<BTreeMap<String, Value>>> + Send + 'a;
}

impl<'a, U: 'a, F, Fut> ColumnValues<'a, U> for F
where
    F: Fn(&'a str, &'a [String], Option<&'a U>) -> Fut,
    Fut: Future<Output = laravel::Result<BTreeMap<String, Value>>> + Send + 'a,
{
    type Future = Fut;
}

type ValuesFn<U> =
    dyn for<'a> Fn(&'a str, &'a [String], Option<&'a U>) -> BoxFuture<'a, BTreeMap<String, Value>> + Send + Sync;

/// A text column that [`Panel::resources_with`](crate::Panel::resources_with) adds to the lists of
/// the resources it is given, whose values a plugin computes for each page of records by their
/// route keys, such as a translation's status:
///
/// ```ignore
/// PanelColumn::new("translated", translated_locales).label("Translated")
/// ```
///
/// It shows after the resource's own columns, and sorts and searches nothing.
pub struct PanelColumn<U> {
    name: &'static str,
    label: Option<Label>,
    placeholder: Option<Label>,
    toggleable: bool,
    toggled_hidden_by_default: bool,
    values: Arc<ValuesFn<U>>,
}

impl<U> std::fmt::Debug for PanelColumn<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PanelColumn")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<U> Clone for PanelColumn<U> {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            label: self.label.clone(),
            placeholder: self.placeholder.clone(),
            toggleable: self.toggleable,
            toggled_hidden_by_default: self.toggled_hidden_by_default,
            values: Arc::clone(&self.values),
        }
    }
}

impl<U: Sync + 'static> PanelColumn<U> {
    /// The column `name`, a key of each record that the resource's own columns don't use, whose
    /// values `values` computes.
    pub fn new<F>(name: &'static str, values: F) -> Self
    where
        F: for<'a> ColumnValues<'a, U> + Send + Sync + 'static,
    {
        Self {
            name,
            label: None,
            placeholder: None,
            toggleable: false,
            toggled_hidden_by_default: false,
            values: Arc::new(move |slug, keys, user| Box::pin(values(slug, keys, user))),
        }
    }

    /// The header's text, the name in sentence case otherwise.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows `text` in the cell of a record without a value.
    pub fn placeholder(mut self, text: impl Into<Label>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Lets the user hide and show the column.
    pub fn toggleable(mut self) -> Self {
        self.toggleable = true;
        self
    }

    /// Lets the user show the column, which starts hidden.
    pub fn toggled_hidden_by_default(mut self) -> Self {
        self.toggleable = true;
        self.toggled_hidden_by_default = true;
        self
    }

    fn to_schema(&self) -> schema::Column {
        let label = self
            .label
            .as_ref()
            .map_or_else(|| Label::attribute(self.name).text(), Label::text);
        schema::BuiltinColumn::TextColumn(schema::TextColumn {
            column: schema::ColumnBase {
                name: self.name.to_owned(),
                label,
                toggleable: self.toggleable,
                toggled_hidden_by_default: self.toggled_hidden_by_default,
                ..schema::ColumnBase::default()
            },
            placeholder: self.placeholder.as_ref().map(Label::text),
            ..schema::TextColumn::default()
        })
        .into()
    }
}

/// A select filter that [`Panel::resources_with`](crate::Panel::resources_with) adds to the lists of the
/// resources it is given, which keeps the records whose primary key the plugin's `keys` query selects from its own
/// tables for the chosen values, such as the users of the chosen roles:
///
/// ```ignore
/// PanelFilter::new("roles", |_slug: &str, roles: &[String], _user: Option<&User>| {
///     db::table("model_has_roles").select(["model_id"]).filter(db::col("role_id").is_in(ids(roles)))
/// })
/// .label("Roles")
/// .multiple()
/// .search_results_with(roles_matching)
/// .option_labels_with(role_labels)
/// ```
///
/// `keys` takes the resource's slug, the chosen values and the user who lists the records, or none for a guest, and
/// returns a `db::table` query that selects one column. The panel keeps the records whose key is in it, so the plugin
/// writes its query over its own tables alone and never the resource's.
///
/// It shows after the resource's own filters and works as one of them: in the filters form, its chips, the URL's
/// `filter[name]`, the saved views, the HTTP API's and MCP's `filter`, and the exports of a filtered list. As
/// [`SelectFilter::query`] does, it offers fixed [`options`](Self::options), or finds them as the user types with
/// [`search_results_with`](Self::search_results_with), and a value reaches `keys` only once it is one of them.
pub struct PanelFilter<U> {
    select: SelectFilter<(), ByQuery>,
    user: PhantomData<fn(&U)>,
}

impl<U> std::fmt::Debug for PanelFilter<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PanelFilter").finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> PanelFilter<U> {
    /// The filter `name`, read from `filter[name]`, that keeps the records whose key `keys` selects.
    pub fn new<F>(name: &'static str, keys: F) -> Self
    where
        F: Fn(&str, &[String], Option<&U>) -> Builder + Send + Sync + 'static,
    {
        Self {
            select: SelectFilter::<()>::query(name).keys_query(KeysClosure::new(keys)),
            user: PhantomData,
        }
    }

    /// The label, words or a catalog's key, the name in sentence case otherwise.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.select = self.select.label(label);
        self
    }

    /// The label of the choice that doesn't filter. The renderer says "All" without one.
    pub fn placeholder(mut self, placeholder: impl Into<Label>) -> Self {
        self.select = self.select.placeholder(placeholder);
        self
    }

    /// Lets the user choose several values, sent as a repeated `filter[name][]`, all of which `keys` receives.
    pub fn multiple(mut self) -> Self {
        self.select = self.select.multiple();
        self
    }

    /// Shows the filter whatever the user chooses, as [`SelectFilter::always_visible`] does.
    pub fn always_visible(mut self) -> Self {
        self.select = self.select.always_visible();
        self
    }

    /// Sets the choices, as `(value, label)` pairs in the order they are shown, as
    /// [`SelectFilter::options`] does.
    ///
    /// # Panics
    ///
    /// When a value isn't text or a number, or when `search_results_with` finds the options.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        self.select = self.select.options(options);
        self
    }

    /// Finds the options on the server as the user types, as [`SelectFilter::search_results_with`] does, which
    /// takes [`option_labels_with`](Self::option_labels_with) beside it.
    ///
    /// # Panics
    ///
    /// When the options are already set.
    #[track_caller]
    pub fn search_results_with<F, Fut, I, O, L>(mut self, search: F) -> Self
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        self.select = self.select.search_results_with(search);
        self
    }

    /// Labels the chosen values of a filter that finds its options as the user types, as
    /// [`SelectFilter::option_labels_with`] does: a value that it doesn't label never reaches `keys`.
    pub fn option_labels_with<F, Fut, I, O, L>(mut self, labels: F) -> Self
    where
        F: Fn(Vec<String>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        self.select = self.select.option_labels_with(labels);
        self
    }

    fn into_spec(self) -> Arc<dyn FilterSpec> {
        Arc::from(TableFilter::into_spec(Box::new(self.select)))
    }
}

/// The filters that [`Panel::resources_with`](crate::Panel::resources_with) adds to one resource, as
/// [`ResourceCapabilities::add_filters`](crate::resource::ResourceCapabilities::add_filters) takes them.
#[derive(Clone)]
pub struct PanelFilters(pub(crate) Vec<Arc<dyn FilterSpec>>);

impl std::fmt::Debug for PanelFilters {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.names()).finish()
    }
}

impl PanelFilters {
    fn names(&self) -> impl Iterator<Item = &'static str> {
        self.0.iter().map(|filter| filter.filter().name())
    }
}

/// What [`Panel::resources_with`](crate::Panel::resources_with) adds to one resource, which its
/// closure builds for each resource of the panel, from the resource's [`ResourceIdentity`]:
///
/// ```ignore
/// panel.resources_with(|resource, additions| match resource.slug() {
///     "settings" => additions,
///     _ => additions
///         .add_record_action::<Pin>()
///         .add_column(PanelColumn::new("pinned", pinned))
///         .add_filter(PanelFilter::new("pinned_by", pinned_by)),
/// })
/// ```
///
/// The resource's policy decides each action, through the ability that the action names, and the
/// boot fails on a name that the resource's own actions, columns or filters already use.
pub struct ResourceAdditions<U> {
    actions: Vec<Arc<AddedAction<U>>>,
    columns: Vec<PanelColumn<U>>,
    filters: PanelFilters,
}

impl<U> std::fmt::Debug for ResourceAdditions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResourceAdditions")
            .field("actions", &self.actions)
            .field("columns", &self.columns)
            .field("filters", &self.filters)
            .finish()
    }
}

impl<U> Default for ResourceAdditions<U> {
    fn default() -> Self {
        Self {
            actions: Vec::new(),
            columns: Vec::new(),
            filters: PanelFilters(Vec::new()),
        }
    }
}

impl<U: Send + Sync + 'static> ResourceAdditions<U> {
    /// Adds the action `A` to the list's header.
    pub fn add_header_action<A: PanelResourceAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::header::<A>()));
        self
    }

    /// Adds the action `A` to each row of the list.
    pub fn add_record_action<A: PanelRecordAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::record::<A>()));
        self
    }

    /// Adds the action `A` to the header of each record's edit and View pages, where the resource's
    /// policy decides it on the whole record, as it decides the resource's own header actions.
    pub fn add_record_header_action<A: PanelRecordAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::record_header::<A>()));
        self
    }

    /// Adds the bulk action `A` to the table's toolbar.
    pub fn add_bulk_action<A: PanelBulkAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::bulk::<A>()));
        self
    }

    /// Adds `column` after the table's own.
    pub fn add_column(mut self, column: PanelColumn<U>) -> Self {
        self.columns.push(column);
        self
    }

    /// Adds `filter` after the table's own, to the resource's list and its lenses'.
    pub fn add_filter(mut self, filter: PanelFilter<U>) -> Self {
        self.filters.0.push(filter.into_spec());
        self
    }

    fn is_empty(&self) -> bool {
        self.actions.is_empty() && self.columns.is_empty() && self.filters.0.is_empty()
    }
}

pub(crate) type BoxResourcesWith<U> =
    Arc<dyn Fn(&dyn ResourceIdentity<U>, ResourceAdditions<U>) -> ResourceAdditions<U> + Send + Sync>;

pub(crate) fn add<U: Send + Sync + 'static>(
    resources: &mut [Arc<dyn Resource<U>>],
    hooks: &[BoxResourcesWith<U>],
) -> Vec<String> {
    let mut problems = Vec::new();
    for resource in resources.iter_mut() {
        let additions = hooks.iter().fold(ResourceAdditions::default(), |additions, hook| {
            hook(resource.identity(), additions)
        });
        if additions.is_empty() {
            continue;
        }
        problems.extend(additions_problems(resource.as_ref(), &additions));
        let ResourceAdditions {
            actions,
            columns,
            filters,
        } = additions;
        let inner = if filters.0.is_empty() {
            Arc::clone(resource)
        } else if let Some(filtered) = resource.add_filters(filters.clone()) {
            filtered
        } else {
            let slug = resource.identity().slug();
            problems.extend(filters.names().map(|name| {
                format!(
                    "`Panel::resources_with` adds the filter `{name}` to the resource `{slug}`, whose store lists its \
                     records itself: a filter that the panel adds narrows a model's query"
                )
            }));
            Arc::clone(resource)
        };
        *resource = Arc::new(Added {
            route_key: resource.identity().record_route_key_name(),
            inner,
            actions,
            columns,
        });
    }
    problems
}

fn additions_problems<U: Send + Sync + 'static>(
    resource: &dyn Resource<U>,
    additions: &ResourceAdditions<U>,
) -> Vec<String> {
    let slug = resource.identity().slug();
    let declared = resource.schema().declared();
    let headers = resource.schema().page_headers();
    let mut actions: Vec<String> = Vec::new();
    for items in [
        &declared.table.record_actions,
        &declared.table.toolbar_actions,
        &declared.table.header_actions,
        &headers.index,
        &headers.create,
        &headers.edit,
        &headers.view,
    ] {
        collect_names(items, &mut actions);
    }
    let mut problems = Vec::new();
    for added in &additions.actions {
        let name = added.name();
        if actions.iter().any(|action| action == name) {
            problems.push(format!(
                "`Panel::resources_with` adds the action `{name}` to the resource `{slug}`, which has an action of that name"
            ));
        }
        actions.push(name.to_owned());
        if let Placement::Record(ability) | Placement::Bulk(ability) = added.placement
            && row_ability(ability).is_none()
        {
            problems.push(format!(
                "`Panel::resources_with` adds the action `{name}` to the resource `{slug}` under `{ability:?}`, which a \
                 list's rows don't tell: use `View`, `Update` or `Delete`"
            ));
        }
    }
    let mut columns: Vec<&str> = declared
        .table
        .columns
        .iter()
        .map(|column| column.name.as_str())
        .collect();
    for lens in resource.navigation().lenses() {
        for column in lens.table().iter_columns() {
            columns.push(column.name());
        }
    }
    for column in &additions.columns {
        if columns.contains(&column.name) {
            problems.push(format!(
                "`Panel::resources_with` adds the column `{}` to the resource `{slug}`, which has a column of that name",
                column.name
            ));
        }
        columns.push(column.name);
    }
    let mut filters: Vec<&str> = declared
        .table
        .filters
        .iter()
        .map(|filter| filter.name.as_str())
        .collect();
    for lens in resource.navigation().lenses() {
        for name in lens.table().filter_names() {
            filters.push(name);
        }
    }
    let owner = format!("`Panel::resources_with` on `{slug}`");
    for filter in &additions.filters.0 {
        let name = filter.filter().name();
        if filters.contains(&name) {
            problems.push(format!(
                "`Panel::resources_with` adds the filter `{name}` to the resource `{slug}`, which has a filter of that name"
            ));
        }
        filters.push(name);
        problems.extend(filter.problems(&owner));
    }
    problems
}

fn collect_names(items: &[schema::ActionItem], names: &mut Vec<String>) {
    for item in items {
        match item {
            schema::ActionItem::Action(action) => names.push(action.name.clone()),
            schema::ActionItem::Group(group) => collect_names(&group.group, names),
        }
    }
}

fn row_ability(ability: RecordAbility) -> Option<schema::props::RecordAbility> {
    match ability {
        RecordAbility::View => Some(schema::props::RecordAbility::View),
        RecordAbility::Update => Some(schema::props::RecordAbility::Update),
        RecordAbility::Delete => Some(schema::props::RecordAbility::Delete),
        RecordAbility::Restore | RecordAbility::ForceDelete => None,
    }
}

pub(crate) struct Added<U> {
    inner: Arc<dyn Resource<U>>,
    route_key: &'static str,
    actions: Vec<Arc<AddedAction<U>>>,
    columns: Vec<PanelColumn<U>>,
}

impl<U: Send + Sync + 'static> Added<U> {
    fn placed(&self, kind: fn(Placement) -> bool) -> impl Iterator<Item = &AddedAction<U>> {
        self.actions
            .iter()
            .map(AsRef::as_ref)
            .filter(move |action| kind(action.placement))
    }

    // The additions on `inner`, the resource under a parent record or with a lens.
    fn around(&self, inner: Arc<dyn Resource<U>>) -> Arc<dyn Resource<U>> {
        Arc::new(Self {
            inner,
            route_key: self.route_key,
            actions: self.actions.clone(),
            columns: self.columns.clone(),
        })
    }

    fn find(&self, name: &str, kind: fn(Placement) -> bool) -> Option<&AddedAction<U>> {
        self.placed(kind).find(|action| action.name() == name)
    }

    async fn schemas(&self, user: &U, kind: fn(Placement) -> bool) -> laravel::Result<Vec<schema::ActionItem>> {
        let mut schemas = Vec::new();
        for action in self.placed(kind) {
            schemas.push(action.schema_for(user).await?.into());
        }
        Ok(schemas)
    }

    async fn actions_for(&self, user: &U) -> laravel::Result<TableActions> {
        Ok(TableActions {
            record_actions: self.schemas(user, is_row).await?,
            toolbar_actions: self.schemas(user, is_bulk).await?,
        })
    }

    async fn header_access(&self, user: &U, action: &AddedAction<U>) -> laravel::Result<Access> {
        let Placement::Header(ability) = action.placement else {
            return Ok(Access::from(false));
        };
        if !self.inner.authorization().can(user, ability).await? {
            return Ok(Access::from(false));
        }
        action.allows(user, self.inner.identity()).await
    }

    async fn record_access(
        &self,
        user: &U,
        key: &str,
        ability: RecordAbility,
        locked: bool,
    ) -> laravel::Result<(ErasedRecord<'static>, Access)> {
        let authorization = self.inner.authorization();
        let record = if locked {
            authorization.locked_record(user, key).await?
        } else {
            authorization.record(user, key).await?
        };
        let access = authorization.access(user, &record, ability).await?;
        Ok((record, access))
    }

    // Runs `run` on the record whose route key is `key`, which dispatches the run's event when it answers that it ran.
    async fn on_record<T, F, Fut>(
        &self,
        user: &U,
        (key, action, is_bulk): (&str, &str, bool),
        ability: RecordAbility,
        transactions: bool,
        run: F,
    ) -> laravel::Result<Option<T>>
    where
        T: Send,
        F: FnOnce(laravel::Result<Access>) -> Fut + Send,
        Fut: Future<Output = laravel::Result<Option<(T, bool)>>> + Send,
    {
        let ran = async |locked| {
            let (record, access) = match self.record_access(user, key, ability, locked).await {
                Ok((record, access)) => (Some(record), Ok(access)),
                Err(error) => (None, Err(error)),
            };
            let Some((result, ran)) = run(access).await? else {
                return Ok(None);
            };
            if let (Some(record), true) = (&record, ran) {
                self.inner
                    .actions()
                    .ran_without_changes(user, action, Some(record), is_bulk)
                    .await?;
            }
            Ok(Some(result))
        };
        if !transactions {
            return changes::collecting(ran(false)).await;
        }
        let mut result = None;
        self.inner
            .actions()
            .transaction(Box::pin(async {
                result = changes::collecting(ran(true)).await?;
                Ok(())
            }))
            .await?;
        Ok(result)
    }

    async fn run_bulk_on(
        &self,
        user: &U,
        (key, action): (&str, &str),
        ability: RecordAbility,
        transactions: bool,
        prepared: &dyn PreparedBulk<U>,
    ) -> laravel::Result<Option<bool>> {
        let identity = self.inner.identity();
        self.on_record(
            user,
            (key, action, true),
            ability,
            transactions,
            move |access| async move {
                if !access.is_ok_and(|access| access.allowed()) {
                    return Ok(None);
                }
                let ran = prepared.handle(user, identity, key).await?;
                Ok(Some((ran, ran)))
            },
        )
        .await
    }

    async fn with_record_header(&self, user: &U, mut record: FormRecord) -> laravel::Result<FormRecord> {
        let read = record.model.clone();
        for action in self.placed(is_record_header) {
            let Placement::RecordHeader(ability) = action.placement else {
                continue;
            };
            let access = self.inner.authorization().access(user, read.record(), ability);
            let access = read.reading(Some(user), access).await?;
            if let Some(state) = action.page_state(access) {
                record.header_actions.push(action.schema_for(user).await?.into());
                record.action_states.insert(action.name().to_owned(), state);
            }
        }
        Ok(record)
    }
}

fn is_header(placement: Placement) -> bool {
    matches!(placement, Placement::Header(_))
}

fn is_row(placement: Placement) -> bool {
    matches!(placement, Placement::Record(_))
}

fn is_record(placement: Placement) -> bool {
    matches!(placement, Placement::Record(_) | Placement::RecordHeader(_))
}

fn is_record_header(placement: Placement) -> bool {
    matches!(placement, Placement::RecordHeader(_))
}

fn is_bulk(placement: Placement) -> bool {
    matches!(placement, Placement::Bulk(_))
}

impl<U> Sealed for Added<U> {}

// A default answers for a resource without the feature, so each method asks the inner resource.
#[warn(clippy::missing_trait_methods)]
impl<U: Send + Sync + 'static> Resource<U> for Added<U> {
    fn identity(&self) -> &dyn ResourceIdentity<U> {
        self.inner.identity()
    }
}

#[warn(clippy::missing_trait_methods)]
impl<U: Send + Sync + 'static> ResourceCapabilities<U> for Added<U> {
    fn navigation(&self) -> &dyn ResourceNavigation<U> {
        self.inner.navigation()
    }

    fn schema(&self) -> &dyn ResourceSchema<U> {
        self
    }

    fn reads(&self) -> &dyn ResourceReads<U> {
        self
    }

    fn authorization(&self) -> &dyn ResourceAuthorization<U> {
        self.inner.authorization()
    }

    fn actions(&self) -> &dyn ResourceActions<U> {
        self
    }

    fn writes(&self) -> Option<&dyn ResourceWrites<U>> {
        self.inner.writes()
    }

    fn exports(&self) -> Option<&dyn ResourceExports<U>> {
        self.inner.exports()
    }

    fn imports(&self) -> Option<&dyn ResourceImports<U>> {
        self.inner.imports()
    }

    fn global_search(&self) -> Option<&dyn ResourceGlobalSearch<U>> {
        self.inner.global_search()
    }

    fn tenancy(&self) -> Option<&dyn ResourceTenancy> {
        self.inner.tenancy()
    }

    fn activity_log(&self) -> Option<&dyn ResourceActivityLog<U>> {
        self.inner.activity_log()
    }

    fn discussions(&self) -> Option<&dyn ResourceDiscussions<U>> {
        self.inner.discussions()
    }

    #[cfg(feature = "dev-mcp")]
    fn development(&self) -> Option<&dyn crate::resource::ResourceDevelopment<U>> {
        self.inner.development()
    }

    fn lens(&self, name: &str) -> Option<Arc<dyn Resource<U>>> {
        Some(self.around(self.inner.lens(name)?))
    }

    fn nest(self: Arc<Self>, parent: ParentRecord) -> laravel::Result<Arc<dyn Resource<U>>> {
        Ok(self.around(Arc::clone(&self.inner).nest(parent)?))
    }

    fn add_filters(&self, filters: PanelFilters) -> Option<Arc<dyn Resource<U>>> {
        Some(self.around(self.inner.add_filters(filters)?))
    }
}

#[warn(clippy::missing_trait_methods)]
impl<U: Send + Sync + 'static> ResourceSchema<U> for Added<U> {
    fn problems(&self) -> &[String] {
        self.inner.schema().problems()
    }

    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        self.inner.schema().list_abilities(list);
        for action in &self.actions {
            action.list_abilities(self.inner.identity(), list);
        }
    }

    fn doctor<'a>(&'a self) -> Option<BoxFuture<'a, Inspection>> {
        self.inner.schema().doctor()
    }

    fn relationships(&self) -> Vec<(&'static str, TypeId)> {
        self.inner.schema().relationships()
    }

    fn entry_relations(&self) -> Vec<(&'static str, TypeId)> {
        self.inner.schema().entry_relations()
    }

    fn foreign_keys(&self) -> Vec<(&'static str, &'static str)> {
        self.inner.schema().foreign_keys()
    }

    fn related_links(&self) -> Vec<(&'static str, TypeId)> {
        self.inner.schema().related_links()
    }

    fn attribute_schema(&self, name: &str) -> Option<Schema> {
        self.inner.schema().attribute_schema(name)
    }

    fn formats_state(&self, name: &str) -> bool {
        self.inner.schema().formats_state(name)
    }

    fn computed_entries(&self) -> Vec<Vec<&'static str>> {
        self.inner.schema().computed_entries()
    }

    fn infolist(&self) -> Option<&InfolistSpec> {
        self.inner.schema().infolist()
    }

    fn expansion(&self) -> Option<&InfolistSpec> {
        self.inner.schema().expansion()
    }

    fn other_tables(&self) -> Vec<&TableSpec> {
        self.inner.schema().other_tables()
    }

    fn declared(&self) -> schema::Resource {
        let mut declared = self.inner.schema().declared();
        declared
            .table
            .columns
            .extend(self.columns.iter().map(PanelColumn::to_schema));
        for action in &self.actions {
            let schema = action.localized_schema().into();
            match action.placement {
                Placement::Record(_) => declared.table.record_actions.push(schema),
                Placement::Bulk(_) => declared.table.toolbar_actions.push(schema),
                Placement::Header(_) | Placement::RecordHeader(_) => {}
            }
        }
        declared
    }

    // What the panel adds is in each answer as the request shows it, so the revision holds none of it.
    fn revision(&self) -> laravel::Result<Arc<str>> {
        self.inner.schema().revision()
    }

    fn table_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, TableAnswer> {
        Box::pin(async move {
            let mut answer = self.inner.schema().table_answer(user).await?;
            answer
                .added_columns
                .extend(self.columns.iter().map(PanelColumn::to_schema));
            Ok(answer)
        })
    }

    fn schema_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, SchemaAnswer> {
        Box::pin(async move {
            let mut answer = self.inner.schema().schema_answer(user).await?;
            answer
                .table
                .added_columns
                .extend(self.columns.iter().map(PanelColumn::to_schema));
            if let Some(user) = user {
                answer.added_actions = self.actions_for(user).await?;
            }
            Ok(answer)
        })
    }

    fn table_schema_for(&self, answer: &TableAnswer) -> schema::Table {
        let mut table = self.inner.schema().table_schema_for(answer);
        table.columns.extend(answer.added_columns.iter().cloned());
        table
    }

    fn schema_for(&self, answer: &SchemaAnswer) -> schema::Resource {
        let mut schema = self.inner.schema().schema_for(answer);
        let table = &mut schema.table;
        table.columns.extend(answer.table.added_columns.iter().cloned());
        table
            .record_actions
            .extend(answer.added_actions.record_actions.iter().cloned());
        table
            .toolbar_actions
            .extend(answer.added_actions.toolbar_actions.iter().cloned());
        schema
    }

    fn loads_filter_options(&self) -> bool {
        self.inner.schema().loads_filter_options()
    }

    fn offer_related<'a>(
        &'a self,
        user: Option<&'a U>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        table: &'a mut schema::Table,
    ) -> BoxFuture<'a, ()> {
        self.inner.schema().offer_related(user, related, table)
    }

    fn form_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Arc<FieldAccess>> {
        self.inner.schema().form_access(user)
    }

    fn record_form_access<'a>(
        &'a self,
        user: &'a U,
        record: &'a crate::ErasedRecord<'a>,
    ) -> BoxFuture<'a, FieldAccess> {
        self.inner.schema().record_form_access(user, record)
    }

    fn guest_form_access(&self) -> BoxFuture<'_, FieldAccess> {
        self.inner.schema().guest_form_access()
    }

    fn create_form_access<'a>(&'a self, user: &'a U, fill: Map<String, Value>) -> BoxFuture<'a, FieldAccess> {
        self.inner.schema().create_form_access(user, fill)
    }

    fn form_schema_for(&self, access: &FieldAccess) -> schema::Form {
        self.inner.schema().form_schema_for(access)
    }

    fn create_option_form_for<'a>(
        &'a self,
        user: &'a U,
        form: &'a FormSpec,
    ) -> BoxFuture<'a, (schema::Form, FieldAccess)> {
        self.inner.schema().create_option_form_for(user, form)
    }

    fn create_option_form_problems(&self, form: &FormSpec) -> Vec<String> {
        self.inner.schema().create_option_form_problems(form)
    }

    fn form_fields(&self) -> Vec<&Field> {
        self.inner.schema().form_fields()
    }

    fn translatable_names(&self) -> Vec<&'static str> {
        self.inner.schema().translatable_names()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.inner.schema().form_actions()
    }

    fn table_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, TableActions> {
        Box::pin(async move {
            let mut actions = self.inner.schema().table_actions_for(user).await?;
            let added = self.actions_for(user).await?;
            actions.record_actions.extend(added.record_actions);
            actions.toolbar_actions.extend(added.toolbar_actions);
            Ok(actions)
        })
    }

    fn is_table_read_only<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        self.inner.schema().is_table_read_only(user)
    }

    fn page_header_for<'a>(&'a self, user: &'a U, page: RecordLessPage) -> BoxFuture<'a, PageHeader> {
        Box::pin(async move {
            let mut header = self.inner.schema().page_header_for(user, page).await?;
            if page == RecordLessPage::Index {
                for action in self.placed(is_header) {
                    let access = self.header_access(user, action).await?;
                    if let Some(state) = action.page_state(access) {
                        header.actions.push(action.schema_for(user).await?.into());
                        header.states.insert(action.name().to_owned(), state);
                    }
                }
            }
            Ok(header)
        })
    }

    // An added action reads no badge.
    fn has_count_badges(&self, page: RecordLessPage) -> bool {
        self.inner.schema().has_count_badges(page)
    }

    fn page_headers(&self) -> PageHeaders {
        let mut headers = self.inner.schema().page_headers();
        headers
            .index
            .extend(self.placed(is_header).map(|action| action.localized_schema().into()));
        for page in [&mut headers.edit, &mut headers.view] {
            page.extend(
                self.placed(is_record_header)
                    .map(|action| action.localized_schema().into()),
            );
        }
        headers
    }

    fn offers_impersonation(&self) -> bool {
        self.inner.schema().offers_impersonation()
    }

    fn relation_managers(&self) -> &[RelationManager<U>] {
        self.inner.schema().relation_managers()
    }

    fn header_widgets(&self) -> &[WidgetConfiguration<U>] {
        self.inner.schema().header_widgets()
    }

    fn footer_widgets(&self) -> &[WidgetConfiguration<U>] {
        self.inner.schema().footer_widgets()
    }

    fn live_events(&self) -> &[LiveEvent] {
        self.inner.schema().live_events()
    }

    fn ai_access(&self) -> &Exposure {
        self.inner.schema().ai_access()
    }

    fn api_access(&self) -> &Exposure {
        self.inner.schema().api_access()
    }

    fn exposed_schema<'a>(&'a self, user: &'a U, exposure: &'a Exposure) -> BoxFuture<'a, ExposedSchema> {
        self.inner.schema().exposed_schema(user, exposure)
    }
}

#[warn(clippy::missing_trait_methods)]
impl<U: Send + Sync + 'static> ResourceReads<U> for Added<U> {
    fn route_key_of<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>> {
        self.inner.reads().route_key_of(user, key)
    }

    fn index<'a>(
        &'a self,
        user: Option<&'a U>,
        query: TableQuery,
        narrowing: Narrowing,
    ) -> BoxFuture<'a, IndexRecords> {
        Box::pin(async move {
            let mut index = self.inner.reads().index(user, query, narrowing).await?;
            if user.is_some() {
                for (key, abilities) in &index.can {
                    for action in &self.actions {
                        let (Placement::Record(ability) | Placement::Bulk(ability)) = action.placement else {
                            continue;
                        };
                        let allowed = row_ability(ability).is_some_and(|ability| abilities.contains(&ability));
                        if matches!(action.placement, Placement::Bulk(_)) {
                            if allowed && action.page_state(Access::allow()).is_some() {
                                index
                                    .bulk_actions
                                    .entry(key.clone())
                                    .or_default()
                                    .push(action.name().to_owned());
                            }
                        } else if let Some(state) = action.page_state(Access::from(allowed)) {
                            index
                                .record_actions
                                .entry(key.clone())
                                .or_default()
                                .insert(action.name().to_owned(), state);
                        }
                    }
                }
            }
            if self.columns.is_empty() {
                return Ok(index);
            }
            let Some(rows) = index.records.get_mut("data").and_then(Value::as_array_mut) else {
                return Ok(index);
            };
            let keys: Vec<Option<String>> = rows
                .iter()
                .map(|row| match row.get(self.route_key)? {
                    Value::String(key) => Some(key.clone()),
                    key => Some(key.to_string()),
                })
                .collect();
            let listed: Vec<String> = keys.iter().flatten().cloned().collect();
            let slug = self.inner.identity().slug();
            for column in &self.columns {
                let values = (column.values)(slug, &listed, user).await?;
                for (row, key) in rows.iter_mut().zip(&keys) {
                    if let (Some(row), Some(key)) = (row.as_object_mut(), key) {
                        row.insert(column.name.to_owned(), values.get(key).cloned().unwrap_or(Value::Null));
                    }
                }
            }
            Ok(index)
        })
    }

    fn tab_counts<'a>(&'a self, user: Option<&'a U>, tabs: Vec<String>) -> BoxFuture<'a, BTreeMap<String, u64>> {
        self.inner.reads().tab_counts(user, tabs)
    }

    fn summaries<'a>(
        &'a self,
        user: Option<&'a U>,
        query: TableQuery,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Option<ColumnSummaries>> {
        self.inner.reads().summaries(user, query, withheld)
    }

    fn aggregate<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        aggregation: Aggregation,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Aggregated> {
        self.inner.reads().aggregate(user, query, aggregation, withheld)
    }

    fn matching_keys<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        except: Vec<String>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>> {
        self.inner.reads().matching_keys(user, query, except, limit)
    }

    fn viewed_records<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [String],
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Option<ViewedRecords>> {
        self.inner.reads().viewed_records(user, keys, related)
    }

    fn view_record<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, FormRecord> {
        Box::pin(async move {
            let record = self.inner.reads().view_record(user, key, related).await?;
            match user {
                Some(user) => self.with_record_header(user, record).await,
                None => Ok(record),
            }
        })
    }

    fn edit_record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, FormRecord> {
        Box::pin(async move {
            let record = self.inner.reads().edit_record(user, key).await?;
            self.with_record_header(user, record).await
        })
    }

    fn lazy_entries<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        section: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, schema::EntryStates> {
        self.inner.reads().lazy_entries(user, key, section, related)
    }

    fn expansion<'a>(&'a self, user: Option<&'a U>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>> {
        self.inner.reads().expansion(user, key)
    }

    fn record_version<'a>(&'a self, record: &'a crate::ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        self.inner.reads().record_version(record)
    }

    fn page_version<'a>(&'a self, record: &'a crate::ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        self.inner.reads().page_version(record)
    }

    fn record_attributes(
        &self,
        record: &crate::ErasedRecord<'_>,
        names: &[&str],
    ) -> laravel::Result<Map<String, Value>> {
        self.inner.reads().record_attributes(record, names)
    }

    fn find_key<'a>(&'a self, user: &'a U, column: &'a str, value: Value) -> BoxFuture<'a, Option<Value>> {
        self.inner.reads().find_key(user, column, value)
    }

    fn existing_keys<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        self.inner.reads().existing_keys(keys)
    }

    fn relationship_options<'a>(
        &'a self,
        user: &'a U,
        field: &'a str,
        related: &'a dyn Resource<U>,
        search: Option<&'a str>,
        record: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<schema::SelectOption>> {
        self.inner
            .reads()
            .relationship_options(user, field, related, search, record)
    }

    fn relationship_options_for<'a>(
        &'a self,
        user: Option<&'a U>,
        field: &'a str,
        related: &'a dyn Resource<U>,
        values: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>> {
        self.inner
            .reads()
            .relationship_options_for(user, field, related, values)
    }

    fn relationship_filter_options(&self, relation: &str) -> Option<RecordOptions> {
        self.inner.reads().relationship_filter_options(relation)
    }

    fn filter_search_results<'a>(
        &'a self,
        filter: &'a str,
        search: &'a str,
        values: Vec<String>,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>> {
        self.inner.reads().filter_search_results(filter, search, values)
    }

    fn relationship_column_options(&self, column: &str) -> Option<RecordOptions> {
        self.inner.reads().relationship_column_options(column)
    }

    fn related_options<'a>(
        &'a self,
        user: &'a U,
        field: &'a str,
        record: Option<&'a str>,
    ) -> BoxFuture<'a, Option<schema::CheckboxListOptions>> {
        self.inner.reads().related_options(user, field, record)
    }

    fn dependent_options<'a>(
        &'a self,
        field: &'a str,
        parent: Value,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>> {
        self.inner.reads().dependent_options(field, parent)
    }

    fn record_options<'a>(
        &'a self,
        user: &'a U,
        options: &'a RecordOptions,
    ) -> BoxFuture<'a, laravel::pagination::Paginator<schema::SelectOption>> {
        self.inner.reads().record_options(user, options)
    }

    fn record_options_for<'a>(
        &'a self,
        user: Option<&'a U>,
        options: &'a RecordOptions,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>> {
        self.inner.reads().record_options_for(user, options, keys)
    }

    fn can_choose<'a>(&'a self, user: &'a U, options: &'a RecordOptions, keys: &'a [String]) -> BoxFuture<'a, bool> {
        self.inner.reads().can_choose(user, options, keys)
    }

    fn record_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>> {
        self.inner.reads().record_links(user, keys)
    }

    fn viewable_records<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<ErasedRecord<'static>>>> {
        self.inner.reads().viewable_records(user, keys)
    }

    fn tree_node<'a>(&'a self, parent: &'a str, key: &'a Value) -> BoxFuture<'a, Option<(String, Value)>> {
        self.inner.reads().tree_node(parent, key)
    }
}

#[warn(clippy::missing_trait_methods)]
impl<U: Send + Sync + 'static> ResourceActions<U> for Added<U> {
    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()> {
        self.inner.actions().transaction(write)
    }

    fn has_transactions(&self) -> bool {
        self.inner.actions().has_transactions()
    }

    fn run_action<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Map<String, Value>,
        version: Option<&'a str>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, ActionResult> {
        let Some(added) = self.find(action, is_record) else {
            return self
                .inner
                .actions()
                .run_action(user, key, action, input, version, related);
        };
        Box::pin(async move {
            let (Placement::Record(ability) | Placement::RecordHeader(ability)) = added.placement else {
                return Err(laravel::abort(404));
            };
            let transactions = !added.action.leaves_transactions() && database_transactions::<U>(None).await;
            let identity = self.inner.identity();
            let ran = self
                .on_record(
                    user,
                    (key, added.name(), false),
                    ability,
                    transactions,
                    move |access| async move {
                        added.authorize(access?)?;
                        added.require_confirmation(Some((identity.slug(), key))).await?;
                        Ok(Some((added.run(user, identity, Some(key), input).await?, true)))
                    },
                )
                .await?;
            ran.ok_or_else(|| laravel::abort(403))
        })
    }

    fn ran_without_changes<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        record: Option<&'a ErasedRecord<'a>>,
        is_bulk: bool,
    ) -> BoxFuture<'a, ()> {
        self.inner.actions().ran_without_changes(user, action, record, is_bulk)
    }

    fn record_page_saved<'a>(
        &'a self,
        user: &'a U,
        before: &'a ErasedRecord<'a>,
        after: &'a ErasedRecord<'a>,
        page: Vec<FieldChange>,
    ) -> BoxFuture<'a, ()> {
        self.inner.actions().record_page_saved(user, before, after, page)
    }

    fn run_record_less_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, ActionResult> {
        let Some(added) = self.find(action, is_header) else {
            return self.inner.actions().run_record_less_action(user, action, input);
        };
        Box::pin(async move {
            added.authorize(self.header_access(user, added).await?)?;
            added.require_confirmation(None).await?;
            let result = added.run(user, self.inner.identity(), None, input).await?;
            self.inner
                .actions()
                .ran_without_changes(user, added.name(), None, false)
                .await?;
            Ok(result)
        })
    }

    fn action_modal<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
    ) -> BoxFuture<'a, schema::ActionModal> {
        self.inner.actions().action_modal(user, key, action, input)
    }

    fn action_page<'a>(&self, on: RunsOn<'a>, action: &str) -> Option<ResourcePage<'a, str>> {
        self.inner.actions().action_page(on, action)
    }

    fn action_form<'a>(&'a self, user: &'a U, on: RunsOn<'a>, action: &'a str) -> BoxFuture<'a, &'a FormSpec> {
        let kind: fn(Placement) -> bool = match on {
            RunsOn::Record(_) => is_record,
            RunsOn::NoRecord => is_header,
            RunsOn::Selection => is_bulk,
        };
        let Some(added) = self.find(action, kind) else {
            return self.inner.actions().action_form(user, on, action);
        };
        Box::pin(async move {
            let access = match (on, added.placement) {
                (RunsOn::Record(key), Placement::Record(ability) | Placement::RecordHeader(ability)) => {
                    self.record_access(user, key, ability, false).await?.1
                }
                (RunsOn::NoRecord, _) => self.header_access(user, added).await?,
                _ => Access::from(self.inner.authorization().can_view_any(Some(user)).await?),
            };
            added.authorize(access)?;
            added.form()
        })
    }

    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        let added = self.actions.iter().filter_map(|action| action.modal_form());
        self.inner.actions().modal_forms().into_iter().chain(added).collect()
    }

    fn run_bulk_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, String>,
        input: Map<String, Value>,
    ) -> BoxFuture<'a, BulkOutcome> {
        let Some(added) = self.find(action, is_bulk) else {
            return self
                .inner
                .actions()
                .run_bulk_action(user, action, keys, versions, input);
        };
        Box::pin(async move {
            let Placement::Bulk(ability) = added.placement else {
                return Err(laravel::abort(404));
            };
            added.authorize(Access::allow())?;
            added.require_confirmation(None).await?;
            let prepared = added.prepare_bulk(user, input).await?;
            let prepared = &*prepared;
            let mut outcome = added.outcome(keys);
            if !added.is_atomic() {
                let transactions = !added.action.leaves_transactions() && database_transactions::<U>(None).await;
                for key in keys {
                    let ran = self
                        .run_bulk_on(user, (key, added.name()), ability, transactions, prepared)
                        .await;
                    counts(&mut outcome, key, ran);
                }
                return Ok(outcome);
            }
            let actions = self.inner.actions();
            if !actions.has_transactions() {
                return Err(laravel::Error::msg(format!(
                    "the resource `{}` can't run the atomic bulk action `{}`: a store has no transaction to write \
                     every record or none in",
                    self.inner.identity().slug(),
                    added.name(),
                )));
            }
            if keys.is_empty() {
                return Ok(outcome);
            }
            for key in keys {
                outcome.set(key, None, RecordOutcome::NotAttempted(None));
            }
            // Each record of an atomic run writes in a savepoint of the run's transaction, so that a
            // `Skip` rolls back its record alone, and any other error the whole run. The run promises
            // that, so it takes its transaction even where the panel's writes run without one.
            let mut failed = None;
            let ran = actions
                .transaction(Box::pin(async {
                    for key in keys {
                        match self
                            .run_bulk_on(user, (key, added.name()), ability, true, prepared)
                            .await
                        {
                            Err(error) if !error.is::<Skip>() => {
                                failed = Some(key.as_str());
                                return Err(error);
                            }
                            Ok(None) => outcome.set(key, None, RecordOutcome::Rejected(None)),
                            ran => counts(&mut outcome, key, ran),
                        }
                    }
                    Ok(())
                }))
                .await;
            if let Err(error) = ran {
                outcome.roll_back(keys, failed, &error);
            }
            Ok(outcome)
        })
    }

    fn check_bulk_action<'a>(&'a self, user: &'a U, action: &'a str, keys: &'a [String]) -> BoxFuture<'a, BulkCheck> {
        let Some(added) = self.find(action, is_bulk) else {
            return self.inner.actions().check_bulk_action(user, action, keys);
        };
        Box::pin(async move {
            let Placement::Bulk(ability) = added.placement else {
                return Err(laravel::abort(404));
            };
            let mut accesses = HashMap::new();
            for key in keys {
                match self.record_access(user, key, ability, false).await {
                    Ok((_, access)) => {
                        accesses.insert(key.clone(), Some(access));
                    }
                    // A record outside the user's reach is left out, as the run leaves it.
                    Err(error) if error.status().as_u16() == 404 => {}
                    Err(error) => return Err(error),
                }
            }
            Ok(BulkCheck::new(keys, accesses))
        })
    }

    fn undo_offer<'a>(&'a self, user: &'a U, key: &'a str, undo: &'a str) -> BoxFuture<'a, Option<NotificationAction>> {
        self.inner.actions().undo_offer(user, key, undo)
    }

    fn queue_run<'a>(&'a self, user: &'a U, run: QueuedRun) -> BoxFuture<'a, laravel::queue::BatchId> {
        self.inner.actions().queue_run(user, run)
    }
}

fn counts(outcome: &mut BulkOutcome, key: &str, ran: laravel::Result<Option<bool>>) {
    match ran {
        Ok(None) => {}
        Ok(Some(ran)) => outcome.record(key, None, Ok(ran)),
        Err(error) => outcome.record(key, None, Err(error)),
    }
}

impl<U> std::fmt::Debug for Added<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Added").finish_non_exhaustive()
    }
}
