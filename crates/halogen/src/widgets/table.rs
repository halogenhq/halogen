use std::any::TypeId;
use std::collections::BTreeMap;
use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::widget::{Data, DataKind, WidgetContent, sealed};
use crate::http::PanelUser;
use crate::model_column::ModelColumn;
use crate::resource::{IndexRecords, TableQuery};
use crate::schema::{self, Breakpoints, ColumnSpan};
use crate::table::{FilterValue, SortDirection};
use crate::{ModelResource, Panel};

/// A widget of the records of the resource `R`, in `R`'s own table: its columns, search, sort,
/// filters and pagination, read-only, and its records those of `R`'s query scope for the user, whom
/// `R`'s policy must let list them. The widget shows only to such a user.
///
/// The table's state lives in the page's query string under the widget's name, as
/// `latest-orders[page]=2`, so that it keeps apart from the page's own and other widgets' tables.
/// The widget's content sets what a query that sets nothing reads:
///
/// ```ignore
/// impl Widget for LatestOrders {
///     type User = User;
///     type Filters = DashboardFilters;
///     type Content = TableWidget<OrderResource>;
///
///     async fn content(context: &Context<'_, Self>) -> laravel::Result<TableWidget<OrderResource>> {
///         Ok(TableWidget::new().default_sort(Order::created_at, SortDirection::Desc).per_page(25))
///     }
/// }
/// ```
pub struct TableWidget<R> {
    defaults: TableDefaults,
    resource: PhantomData<fn() -> R>,
}

/// What a table widget's query reads when the page's query string sets nothing of it, and the model
/// of its resource.
pub(crate) struct TableDefaults {
    model: TypeId,
    sort: Option<(&'static str, SortDirection)>,
    per_page: Option<u64>,
    filters: BTreeMap<String, FilterValue>,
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
            },
            resource: PhantomData,
        }
    }

    /// Sorts the records by `column`, a sortable column of the table, rather than by the table's
    /// default sort.
    pub fn default_sort<C: ModelColumn<R::Model>>(mut self, column: C, direction: SortDirection) -> Self {
        self.defaults.sort = Some((column.name(), direction));
        self
    }

    /// Shows `per_page` records a page rather than the table's default. It must be one of the page
    /// sizes that the resource's table offers, which [`Table::paginated`](crate::table::Table::paginated)
    /// sets.
    ///
    /// # Panics
    ///
    /// When the widget loads, if the table doesn't offer `per_page`.
    pub fn per_page(mut self, per_page: u64) -> Self {
        self.defaults.per_page = Some(per_page);
        self
    }

    /// Sets the table's filter named `name` to `value`, such as from the dashboard's filters, unless
    /// the query string sets the table's filters.
    pub fn filter(mut self, name: &str, value: impl Into<FilterValue>) -> Self {
        self.defaults.filters.insert(name.to_owned(), value.into());
        self
    }
}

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
    fn column_span() -> Breakpoints<ColumnSpan> {
        Breakpoints::all(ColumnSpan::Full)
    }

    fn into_data(self) -> laravel::Result<Data> {
        Ok(Data(DataKind::Table(self.defaults)))
    }
}

/// A table widget's data: its resource's schema and a page of its records, as a relation manager's
/// tab receives them, without actions.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TablePage {
    resource: schema::Resource,
    records: Value,
    can: BTreeMap<String, crate::resource::Abilities>,
    record_actions: BTreeMap<String, ()>,
    query: TableQuery,
}

/// The page of the table widget's records for `user` that `query_string`, its own query string, asks
/// for, from `defaults` where it sets nothing. A resource that doesn't let `user` list its records
/// is a `403`.
pub(crate) async fn page<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    defaults: TableDefaults,
    query_string: &str,
) -> laravel::Result<TablePage> {
    let resource = panel.resource_of(defaults.model).ok_or_else(|| laravel::abort(404))?;
    if !resource.can_view_any(user).await? {
        return Err(laravel::abort(403));
    }
    let mut related = Vec::new();
    for (column, _) in resource.relationships() {
        if let Some(related_resource) = panel.related(user, &**resource, column).await? {
            related.push((column, related_resource));
        }
    }
    let mut schema = resource.index_schema(user, &related).await?;
    schema.table.record_actions.clear();
    schema.table.toolbar_actions.clear();
    schema.table.header_actions.clear();
    let asked = TableQuery::parse(query_string);
    let (asks_sort, asks_per_page) = (asked.sort.is_some(), asked.per_page.is_some());
    let mut query = asked.with_defaults(&schema.table, query_string);
    if let (false, Some((column, direction))) = (asks_sort, defaults.sort) {
        query.sort = Some(column.to_owned());
        query.descending = direction == SortDirection::Desc;
    }
    if let Some(per_page) = defaults.per_page {
        check_per_page(per_page, &schema.table.pagination_page_options, resource.slug());
        if !asks_per_page {
            query.per_page = Some(per_page);
        }
    }
    if !form_urlencoded::parse(query_string.as_bytes()).any(|(key, _)| key.starts_with("filter[")) {
        query.filters.extend(defaults.filters);
    }
    let IndexRecords { records, can, .. } = resource.index(user, query.clone()).await?;
    Ok(TablePage {
        resource: schema,
        records,
        can,
        record_actions: BTreeMap::new(),
        query,
    })
}

/// Panics unless `options`, the page sizes of the table of the resource `slug`, offer `per_page`, a
/// widget's own: the table would otherwise show its default size instead, unnoticed.
fn check_per_page(per_page: u64, options: &[u64], slug: &str) {
    assert!(
        options.contains(&per_page),
        "`TableWidget::per_page({per_page})` isn't a page size of the `{slug}` table, which offers {options:?}: \
         offer it with `Table::paginated`, or choose one of those",
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_widgets_page_size_is_one_its_table_offers() {
        check_per_page(25, &[10, 25, 50], "comments");
    }

    #[test]
    #[should_panic(
        expected = "`TableWidget::per_page(5)` isn't a page size of the `comments` table, which offers [10, 25, 50]"
    )]
    fn a_page_size_the_table_doesnt_offer_fails_loudly() {
        check_per_page(5, &[10, 25, 50], "comments");
    }
}
