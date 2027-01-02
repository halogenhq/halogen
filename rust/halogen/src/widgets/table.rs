use std::any::TypeId;
use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::db::Builder;
use laravel::model::Model;
use serde::Serialize;
use serde_json::Value;

use super::widget::{Data, DataKind, WidgetContent, sealed};
use crate::icon_nodes;
use crate::model_column::{IntoModelColumns, ModelColumn};
use crate::panel::AnyPanel;
use crate::resource::pages::{offer_related, summarizes};
use crate::resource::{Abilities, IndexRecords, ModelQuery, Narrow, Narrowing, TableQuery};
use crate::resource_url::current_url;
use crate::schema::props::{
    CalendarView, ColumnSummaries, ListLayout, PlannerRow, PlannerView, RecordAbility, SortLevel, TableSummaries,
};
use crate::schema::{self, ColumnSpan, Responsive};
use crate::table::pagination::join_size;
use crate::table::{FilterValue, SortDirection};
use crate::{ModelResource, PanelUser, Resource, ResourcePage};

/// A widget of the records of the resource `R`, in `R`'s own table: its columns, search, sort,
/// filters, pagination and summaries, and its records those of `R`'s query scope for the user, whom
/// `R`'s policy must let list them. The widget shows only to such a user. A column's summaries cover
/// every record that the widget keeps, those past its [`limit`](Self::limit) too, and the page's
/// when it has several.
///
/// The table's state lives in the page's query string under the widget's name, as
/// `latest-orders[page]=2`, so that it keeps apart from the page's own and other widgets' tables.
/// The widget's content sets what a query that sets nothing reads, and narrows the table:
///
/// ```ignore
/// #[derive(Widget)]
/// pub struct LatestOrders;
///
/// impl Widget for LatestOrders {
///     type User = User;
///     type Filters = DashboardFilters;
///     type Content = TableWidget<OrderResource>;
///
///     async fn content(context: &Context<'_, Self>) -> laravel::Result<TableWidget<OrderResource>> {
///         Ok(TableWidget::new()
///             .columns((Order::number, Order::total))
///             .scope(|query| query.filter(Order::status.eq(Status::Open)))
///             .default_sort(Order::created_at, SortDirection::Desc)
///             .limit(5)
///             .record_actions())
///     }
/// }
/// ```
pub struct TableWidget<R> {
    defaults: TableDefaults,
    resource: PhantomData<fn() -> R>,
}

impl<R> std::fmt::Debug for TableWidget<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("TableWidget").finish_non_exhaustive()
    }
}

pub(crate) struct TableDefaults {
    model: TypeId,
    sort: Option<(&'static str, SortDirection)>,
    per_page: Option<u64>,
    filters: BTreeMap<String, FilterValue>,
    tab: Option<String>,
    columns: Option<Vec<String>>,
    query: Option<Narrow>,
    limit: Option<u64>,
    paginated: bool,
    searchable: bool,
    with_actions: bool,
    layout: Option<WidgetLayout>,
}

// The table's layout in place of its rows, on this view unless the query string names one.
pub(super) enum WidgetLayout {
    Calendar(Option<CalendarView>),
    Planner(Option<PlannerView>),
}

impl TableDefaults {
    pub(crate) fn model(&self) -> TypeId {
        self.model
    }

    // Whether the widget keeps fewer records than the list's own query can.
    pub(super) fn narrows(&self) -> bool {
        self.query.is_some()
    }

    // A screen's table of the model's records: `columns` of them, paged, without actions.
    pub(crate) fn of_screen(model: TypeId, columns: Vec<String>) -> Self {
        Self {
            model,
            sort: None,
            per_page: None,
            filters: BTreeMap::new(),
            tab: None,
            columns: (!columns.is_empty()).then_some(columns),
            query: None,
            limit: None,
            paginated: true,
            searchable: true,
            with_actions: false,
            layout: None,
        }
    }

    pub(super) fn laid_out(mut self, layout: WidgetLayout) -> Self {
        self.layout = Some(layout);
        self
    }
}

impl<R: ModelResource> TableWidget<R> {
    /// A table widget of the resource's records.
    pub fn new() -> Self {
        Self {
            defaults: TableDefaults {
                model: TypeId::of::<R::Model>(),
                sort: None,
                per_page: None,
                filters: BTreeMap::new(),
                tab: None,
                columns: None,
                query: None,
                limit: None,
                paginated: true,
                searchable: true,
                with_actions: false,
                layout: None,
            },
            resource: PhantomData,
        }
    }

    /// Shows only `columns` of the table, in this order, such as `(Comment::body, Comment::created_at)`.
    /// One that the list hides until the user shows it is shown, and one that the user may not see isn't.
    pub fn columns(mut self, columns: impl IntoModelColumns<R::Model>) -> Self {
        self.defaults.columns = Some(columns.into_names().into_iter().map(str::to_owned).collect());
        self
    }

    /// Narrows the records to those that `scope` keeps of the resource's query for the user,
    /// such as `|query| query.filter(Comment::status.eq(Status::Pending))`. The table's search,
    /// filters and sort apply within them. The closure captures what it reads of the widget's
    /// context.
    pub fn scope(mut self, scope: impl Fn(ModelQueryOf<R>) -> ModelQueryOf<R> + Send + Sync + 'static) -> Self
    where
        R::Model: Model,
    {
        self.defaults.query = Some(Box::new(move |model_query: ModelQuery| {
            ModelQuery::new(scope(model_query.downcast()))
        }));
        self
    }

    /// Sorts the records by `column`, a sortable column of the table, rather than by the table's
    /// default sort.
    pub fn default_sort<C: ModelColumn<R::Model>>(mut self, column: C, direction: SortDirection) -> Self {
        self.defaults.sort = Some((column.name(), direction));
        self
    }

    /// Shows `per_page` records a page rather than the table's default. The size joins those that the
    /// table offers.
    ///
    /// # Panics
    ///
    /// When the widget loads, if `per_page` is 0 or over the table's
    /// [`max_selectable_records`](crate::table::Table::max_selectable_records).
    pub fn per_page(mut self, per_page: u64) -> Self {
        self.defaults.per_page = Some(per_page);
        self
    }

    /// Shows the first page of the records alone, without a pager: as many as
    /// [`limit`](Self::limit) says, or else a page of the table's default size.
    pub fn without_pagination(mut self) -> Self {
        self.defaults.paginated = false;
        self
    }

    /// Shows at most `limit` records, the first of the sort, without a pager, such as the five
    /// latest orders.
    pub fn limit(mut self, limit: u64) -> Self {
        self.defaults.limit = Some(limit);
        self.defaults.paginated = false;
        self
    }

    /// Leaves out the table's search input and those of its columns, and ignores a search in the query
    /// string.
    pub fn without_search(mut self) -> Self {
        self.defaults.searchable = false;
        self
    }

    /// Offers the table's record actions on each row, which run and are authorized as they are on
    /// the resource's list.
    pub fn record_actions(mut self) -> Self {
        self.defaults.with_actions = true;
        self
    }

    /// Sets the table's filter named `name` to `value`, such as from the dashboard's filters, unless
    /// the query string sets the table's filters.
    pub fn filter(mut self, name: &str, value: impl Into<FilterValue>) -> Self {
        self.defaults.filters.insert(name.to_owned(), value.into());
        self
    }

    /// Opens the table's tab named `name`, unless the query string names one, as the user's click
    /// on a tab does. A name that isn't one of the table's tabs opens its default tab.
    pub fn tab(mut self, name: impl Into<String>) -> Self {
        self.defaults.tab = Some(name.into());
        self
    }
}

impl<R> TableWidget<R> {
    pub(crate) fn into_defaults(self) -> TableDefaults {
        self.defaults
    }
}

/// The query of the model of the resource `R`, `laravel::db::Builder<R::Model>`.
pub type ModelQueryOf<R> = Builder<<R as ModelResource>::Model>;

impl<R: ModelResource> Default for TableWidget<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R> sealed::Sealed for TableWidget<R> {}

impl<R: ModelResource> WidgetContent for TableWidget<R> {
    const COMPONENT: &'static str = "TableWidget";

    fn model() -> Option<TypeId> {
        Some(TypeId::of::<R::Model>())
    }

    /// Every column, as a table needs the width.
    fn column_span() -> Responsive<ColumnSpan> {
        Responsive::all(ColumnSpan::Full)
    }

    fn into_data(self) -> laravel::Result<Data> {
        Ok(Data(DataKind::Table(self.defaults)))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TablePage {
    resource: schema::Resource,
    pub(crate) records: Value,
    can: BTreeMap<String, Abilities>,
    record_actions: BTreeMap<String, BTreeMap<String, schema::RecordActionState>>,
    #[serde(skip_serializing_if = "schema::IconNodes::is_empty")]
    record_icon_nodes: schema::IconNodes,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    record_urls: BTreeMap<String, Option<String>>,
    query: TableQuery,
    #[serde(skip_serializing_if = "Option::is_none")]
    planner_rows: Option<Vec<PlannerRow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) list_url: Option<String>,
    paginated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    summaries: Option<TableSummaries>,
}

pub(crate) async fn can_list<U: PanelUser>(panel: &AnyPanel<U>, user: &U, model: TypeId) -> laravel::Result<bool> {
    match panel.resource_of(model) {
        Some(resource) => resource.authorization().can_view_any(Some(user)).await,
        None => Ok(false),
    }
}

// Whether `user` may open the list at `url`, which a resource of `panel` may not have.
pub(super) async fn can_open_list<U: PanelUser>(panel: &AnyPanel<U>, user: &U, url: &str) -> laravel::Result<bool> {
    for resource in &panel.resources {
        if list_url(&**resource)?.is_some_and(|list| list == url) {
            return resource.authorization().can_view_any(Some(user)).await;
        }
    }
    Ok(false)
}

// The list of `resource`, none for one without pages or for a nested one, whose lists are its parents'.
pub(super) fn list_url<U: PanelUser>(resource: &dyn Resource<U>) -> laravel::Result<Option<String>> {
    let identity = resource.identity();
    if identity.parent_model().is_some() || !identity.has_pages() {
        return Ok(None);
    }
    current_url::<U, str>(ResourcePage::Index, identity.slug(), identity.is_simple()).map(Some)
}

pub(crate) async fn page<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    defaults: TableDefaults,
    query_string: &str,
) -> laravel::Result<TablePage> {
    if !resource.authorization().can_view_any(Some(user)).await? {
        return Err(laravel::abort(403));
    }
    let answer = resource.schema().schema_answer(Some(user)).await?;
    let access = resource.schema().form_access(user).await?;
    let mut schema = schema::Resource {
        form: resource.schema().form_schema_for(&access),
        ..resource.schema().schema_for(&answer)
    };
    offer_related(panel, user, resource, &mut schema.table).await?;
    if !defaults.with_actions {
        schema.table.record_actions.clear();
    }
    schema.table.toolbar_actions.clear();
    schema.table.header_actions.clear();
    if let Some(names) = &defaults.columns {
        schema.table.columns = named_columns(std::mem::take(&mut schema.table.columns), names);
    }
    let mut asked = TableQuery::parse(query_string);
    asked.layout = None;
    if !defaults.searchable {
        leave_out_search(&mut schema.table, &mut asked);
    }
    if let Some(layout) = defaults.layout {
        let (widget, offer, is_offered) = match layout {
            WidgetLayout::Calendar(_) => ("CalendarWidget", "calendar", schema.table.calendar.is_some()),
            WidgetLayout::Planner(_) => ("PlannerWidget", "planner", schema.table.planner.is_some()),
        };
        if !is_offered {
            return Err(laravel::Error::msg(format!(
                "a `{widget}` shows the {offer} of the `{}` table, which has none, or none that the user sees: give it \
                 one with `Table::{offer}`",
                resource.identity().slug(),
            )));
        }
        match layout {
            WidgetLayout::Calendar(view) => {
                asked.layout = Some(ListLayout::Calendar);
                asked.calendar = asked.calendar.or(view);
            }
            WidgetLayout::Planner(view) => {
                asked.layout = Some(ListLayout::Planner);
                asked.planner = asked.planner.or(view);
            }
        }
    }
    if asked.tab.is_none() {
        asked.tab = defaults.tab;
    }
    if let Some(per_page) = defaults.per_page {
        check_per_page(
            per_page,
            schema.table.max_selectable_records,
            resource.identity().slug(),
        );
        join_size(&mut schema.table.pagination_page_options, per_page);
    }
    let (asks_sort, asks_per_page) = (!asked.sort.is_empty(), asked.per_page.is_some());
    let mut query = asked.apply_defaults(&schema.table, query_string);
    if let (false, Some((column, direction))) = (asks_sort, defaults.sort) {
        query.sort = vec![SortLevel {
            name: column.to_owned(),
            descending: direction.is_descending(),
        }];
    }
    if let Some(per_page) = defaults.per_page.filter(|_| !asks_per_page) {
        query.per_page = Some(per_page);
    }
    query.filters.extend(unasked_filters(defaults.filters, query_string));
    let limit = (!defaults.paginated).then(|| {
        defaults
            .limit
            .unwrap_or_else(|| query.per_page.unwrap_or(schema.table.default_pagination_page_option))
    });
    let narrowing = Narrowing::new(defaults.query, limit).with_page_size(defaults.per_page);
    let IndexRecords {
        records,
        can,
        record_actions,
        record_icon_nodes,
        record_urls,
        planner_rows,
        page_summaries,
        all_summaries,
        ..
    } = resource.reads().index(Some(user), query.clone(), narrowing).await?;
    schema.icon_nodes = icon_nodes::of(&schema);
    let summaries = summaries_of(page_summaries, all_summaries).filter(|_| summarizes(&schema.table));
    Ok(TablePage {
        resource: schema,
        records,
        record_urls: urls_outside_the_list(resource, &can, record_urls)?,
        can,
        record_actions: if defaults.with_actions {
            record_actions
        } else {
            BTreeMap::new()
        },
        record_icon_nodes,
        query,
        planner_rows,
        list_url: None,
        paginated: defaults.paginated,
        summaries,
    })
}

// Those of `columns` that `names` asks for, in its order. One that the list hides until its user shows it is shown, as
// it is asked for by name.
pub(crate) fn named_columns(mut columns: Vec<schema::Column>, names: &[String]) -> Vec<schema::Column> {
    names
        .iter()
        .filter_map(|name| {
            let index = columns.iter().position(|column| column.name == *name)?;
            Some(schema::Column {
                toggled_hidden_by_default: false,
                ..columns.remove(index)
            })
        })
        .collect()
}

// A store that pages its records sums up the page alone.
fn summaries_of(page: Option<ColumnSummaries>, all: Option<ColumnSummaries>) -> Option<TableSummaries> {
    (page.is_some() || all.is_some()).then_some(TableSummaries { page, all })
}

// On a page that isn't the resource's, a row leads to the list that opens a simple resource's modal, and nowhere under a
// parent that the row doesn't name.
pub(crate) fn urls_outside_the_list<U: PanelUser>(
    resource: &dyn Resource<U>,
    can: &BTreeMap<String, Abilities>,
    mut urls: BTreeMap<String, Option<String>>,
) -> laravel::Result<BTreeMap<String, Option<String>>> {
    let identity = resource.identity();
    for (key, abilities) in can
        .iter()
        .filter(|_| identity.parent_model().is_some() || identity.is_simple())
    {
        if urls.contains_key(key) {
            continue;
        }
        if identity.parent_model().is_some() {
            urls.insert(key.clone(), None);
        } else if abilities.contains(&RecordAbility::Update) {
            let url = current_url::<U, str>(ResourcePage::Edit(key), identity.slug(), true)?;
            urls.insert(key.clone(), Some(url));
        }
    }
    Ok(urls)
}

fn leave_out_search(table: &mut schema::Table, asked: &mut TableQuery) {
    table.searchable = false;
    table.search_labels = None;
    for column in &mut table.columns {
        column.searchable = false;
        column.searchable_individually = false;
    }
    asked.search = None;
    asked.search_columns.clear();
}

fn unasked_filters(filters: BTreeMap<String, FilterValue>, query_string: &str) -> BTreeMap<String, FilterValue> {
    if form_urlencoded::parse(query_string.as_bytes()).any(|(key, _)| key.starts_with("filter[")) {
        BTreeMap::new()
    } else {
        filters
    }
}

fn check_per_page(per_page: u64, most: u64, slug: &str) {
    assert!(
        (1..=most).contains(&per_page),
        "`TableWidget::per_page({per_page})` can't page the `{slug}` table, whose pages hold from 1 to {most} records, \
         its `max_selectable_records`",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::{Table, TableSpec, TextColumn};

    #[test]
    fn the_widgets_filters_hold_until_the_query_string_sets_one() {
        let filters = BTreeMap::from([("status".to_owned(), FilterValue::from("pending"))]);
        assert_eq!(unasked_filters(filters.clone(), "tab=spam&page=2"), filters);
        assert!(unasked_filters(filters, "filter[featured]=1").is_empty());
    }

    #[test]
    fn a_page_of_a_store_keeps_its_summaries_without_those_of_every_record() {
        let page = ColumnSummaries::from([("fee".to_owned(), BTreeMap::new())]);
        let shown = summaries_of(Some(page.clone()), None).unwrap();
        assert_eq!((shown.page, shown.all), (Some(page), None));
        assert_eq!(summaries_of(None, None), None);
    }

    #[test]
    fn a_column_that_a_widget_names_is_shown_though_the_list_hides_it() {
        let table = Table::<Post>::new()
            .columns((
                TextColumn::new(Post::TITLE),
                TextColumn::new(Post::BODY).toggleable_hidden_by_default(),
                TextColumn::new(Post::VIEWS),
            ))
            .to_schema();
        let named = named_columns(
            table.columns,
            &["body".to_owned(), "title".to_owned(), "missing".to_owned()],
        );
        let shown: Vec<_> = named
            .iter()
            .map(|column| {
                (
                    column.name.as_str(),
                    column.toggleable,
                    column.toggled_hidden_by_default,
                )
            })
            .collect();
        assert_eq!(shown, [("body", true, false), ("title", false, false)]);
    }

    #[test]
    fn a_widget_without_search_offers_none_and_ignores_the_query_strings() {
        let mut table = Table::<Post>::new()
            .columns((
                TextColumn::new(Post::TITLE).searchable(),
                TextColumn::new(Post::BODY).searchable_individually(),
            ))
            .to_schema();
        let mut asked = TableQuery::parse("search=rust&search_columns[body]=go&page=2");
        assert!(table.searchable && !asked.search_columns.is_empty());

        leave_out_search(&mut table, &mut asked);

        assert!(!table.searchable && table.search_labels.is_none());
        assert!(
            table
                .columns
                .iter()
                .all(|column| !column.searchable && !column.searchable_individually)
        );
        assert_eq!(asked, TableQuery::parse("page=2"));
    }

    #[test]
    fn a_widget_reads_pages_of_its_own_size_beside_those_of_its_table() {
        let table = TableSpec::from(Table::<Post>::new().paginated([10, 25]));
        let narrowing = Narrowing::new(None, None).with_page_size(Some(5));
        let sizes = [5, 25, 7].map(|asked| narrowing.per_page(&table, Some(asked)));
        assert_eq!(sizes, [5, 25, 10]);
    }

    #[test]
    #[should_panic(expected = "`TableWidget::per_page(2000)` can't page the `comments` table")]
    fn a_page_size_past_a_selection_fails_loudly() {
        check_per_page(2000, 1000, "comments");
    }
}
