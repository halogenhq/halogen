use std::collections::BTreeMap;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::db::Builder;
use serde::Serialize;
use serde_json::Value;

use super::{BoxFuture, RecordAbility, Resource, ResourceIdentity};
use crate::action::{AddedAction, PanelBulkAction, PanelRecordAction, PanelResourceAction, Placement};
use crate::i18n::Label;
use crate::schema;
use crate::table::callback::KeysClosure;
use crate::table::spec::FilterSpec;
use crate::table::{ByQuery, SelectFilter, TableFilter};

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
    pub(crate) name: &'static str,
    label: Option<Label>,
    placeholder: Option<Label>,
    toggleable: bool,
    toggled_hidden_by_default: bool,
    pub(crate) values: Arc<ValuesFn<U>>,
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
    pub fn toggleable_hidden_by_default(mut self) -> Self {
        self.toggleable = true;
        self.toggled_hidden_by_default = true;
        self
    }

    pub(crate) fn to_schema(&self) -> schema::Column {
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

    /// The label, the name in sentence case otherwise.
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

    /// Shows the filter as a button of its own beside the list's search, as
    /// [`SelectFilter::promoted`] does.
    pub fn promoted(mut self) -> Self {
        self.select = self.select.promoted();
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
/// [`ResourceCapabilities::add`](crate::resource::ResourceCapabilities::add) takes them.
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
    pub(crate) actions: Vec<Arc<AddedAction<U>>>,
    pub(crate) columns: Vec<PanelColumn<U>>,
    pub(crate) filters: PanelFilters,
    pub(crate) ai: AiOpening,
}

/// What the panel decides of a resource's AI access.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum AiOpening {
    /// The resource's own `fn ai` alone.
    #[default]
    Declared,
    /// What its `fn ai` declares, or its reads.
    Opened,
    /// Nothing: a plugin's resource waits for the host.
    Closed,
}

impl<U> std::fmt::Debug for ResourceAdditions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResourceAdditions")
            .field("actions", &self.actions)
            .field("columns", &self.columns)
            .field("filters", &self.filters)
            .field("ai", &self.ai)
            .finish()
    }
}

impl<U> Default for ResourceAdditions<U> {
    fn default() -> Self {
        Self {
            actions: Vec::new(),
            columns: Vec::new(),
            filters: PanelFilters(Vec::new()),
            ai: AiOpening::default(),
        }
    }
}

impl<U: Send + Sync + 'static> ResourceAdditions<U> {
    /// Adds the action `A` to the list's header.
    #[track_caller]
    pub fn add_header_action<A: PanelResourceAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::header::<A>()));
        self
    }

    /// Adds the action `A` to each row of the list.
    #[track_caller]
    pub fn add_record_action<A: PanelRecordAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::record::<A>()));
        self
    }

    /// Adds the action `A` to the header of each record's edit and View pages, where the resource's
    /// policy decides it on the whole record, as it decides the resource's own header actions.
    #[track_caller]
    pub fn add_record_header_action<A: PanelRecordAction<U>>(mut self) -> Self {
        self.actions.push(Arc::new(AddedAction::record_header::<A>()));
        self
    }

    /// Adds the bulk action `A` to the table's toolbar.
    #[track_caller]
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

    /// Opens the resource to the assistant and to the clients of the panel's MCP server: what its
    /// `fn ai` declares, or its reads when it declares none, under the policies. `AiAccess::none()`
    /// keeps it closed. This opens every resource of the panel, those of its plugins among them:
    ///
    /// ```ignore
    /// panel.resources_with(|_, additions| additions.open_to_ai())
    /// ```
    ///
    /// Only the host may call it: a plugin that does fails the panel's boot.
    pub fn open_to_ai(mut self) -> Self {
        self.ai = AiOpening::Opened;
        self
    }

    fn is_empty(&self) -> bool {
        self.actions.is_empty()
            && self.columns.is_empty()
            && self.filters.0.is_empty()
            && self.ai == AiOpening::Declared
    }
}

type BoxAdd<U> = Arc<dyn Fn(&dyn ResourceIdentity<U>, ResourceAdditions<U>) -> ResourceAdditions<U> + Send + Sync>;

/// A closure of [`Panel::resources_with`](crate::Panel::resources_with), with the ID of the plugin that gave it.
pub(crate) struct ResourcesWith<U> {
    pub(crate) plugin: Option<&'static str>,
    pub(crate) add: BoxAdd<U>,
}

impl<U> Clone for ResourcesWith<U> {
    fn clone(&self) -> Self {
        Self {
            plugin: self.plugin,
            add: Arc::clone(&self.add),
        }
    }
}

/// Adds to each of `resources` what `hooks` build for it. Those of `offered`, the slugs of the plugins' resources, open
/// to AI only by the host's hooks.
pub(crate) fn add<U: Send + Sync + 'static>(
    resources: &mut [Arc<dyn Resource<U>>],
    hooks: &[ResourcesWith<U>],
    offered: &[String],
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut refused = Vec::new();
    for resource in resources.iter_mut() {
        let is_offered = offered.iter().any(|slug| slug == resource.identity().slug());
        let mut additions = ResourceAdditions::default();
        for hook in hooks {
            let ai = additions.ai;
            additions = (hook.add)(resource.identity(), additions);
            if let Some(plugin) = hook.plugin
                && additions.ai != ai
            {
                additions.ai = ai;
                if !refused.contains(&plugin) {
                    refused.push(plugin);
                }
            }
        }
        if is_offered && additions.ai == AiOpening::Declared {
            additions.ai = AiOpening::Closed;
        }
        if additions.is_empty() {
            continue;
        }
        problems.extend(additions_problems(resource.as_ref(), &additions));
        let filters: Vec<&'static str> = additions.filters.names().collect();
        match resource.add(additions) {
            Some(added) => *resource = added,
            None => {
                let slug = resource.identity().slug();
                problems.extend(filters.into_iter().map(|name| {
                    format!(
                        "`Panel::resources_with` adds the filter `{name}` to the resource `{slug}`, whose store lists \
                         its records itself: a filter that the panel adds narrows a model's query"
                    )
                }));
            }
        }
    }
    problems.extend(refused.into_iter().map(|plugin| {
        format!(
            "the `{plugin}` plugin: its `resources_with` calls `open_to_ai`, which only the host may, since it lets a \
             model read the records: drop it from the plugin, and let its docs ask the host to call it"
        )
    }));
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
    ]
    .into_iter()
    .chain(headers.others.iter().map(|(_, actions)| actions))
    {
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

pub(crate) fn row_ability(ability: RecordAbility) -> Option<schema::props::RecordAbility> {
    match ability {
        RecordAbility::View => Some(schema::props::RecordAbility::View),
        RecordAbility::Update => Some(schema::props::RecordAbility::Update),
        RecordAbility::Delete => Some(schema::props::RecordAbility::Delete),
        RecordAbility::Restore | RecordAbility::ForceDelete => None,
    }
}
