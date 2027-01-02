use std::collections::BTreeMap;
use std::future::Future;
use std::marker::PhantomData;

use laravel::pagination::Paginator;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::columns::image_column::resolve_image_urls;
use super::filters::date_filter;
use super::{FilterValue, LazyStates, SortDirection, Table, TableSpec};
use crate::entries::PrivateFiles;
use crate::model_column::ModelColumn;
use crate::resource::attributes::attributes_of;
use crate::resource::{Abilities, ErasedRecord, TableQuery, UserTable, index_attributes};
use crate::schema;
use crate::schema::props::TableSummaries;

/// A row of a table that a [`TableSource`] fills, which `#[derive(halogen::Row)]` implements.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a row of a table",
    label = "derive `halogen::Row` for it",
    note = "add `#[derive(halogen::Row, serde::Serialize)]` to `{Self}` and `#[row(key)]` to the field that tells its \
            rows apart"
)]
pub trait Row: Serialize + Send + Sync + 'static {
    /// The row type's declared name, its identifier, from which a schema page's table derives its
    /// labels by the contract's naming rule: `CrawlError` rows are "crawl errors".
    const NAME: &'static str;

    /// The field that tells the rows apart, marked `#[row(key)]`, with which every sort ends.
    const KEY: &'static str;
}

/// The key of a row's field, which `#[derive(halogen::Row)]` gives each field as an associated
/// constant, and which the table's columns and filters take as their column.
pub struct RowField<R, T> {
    name: &'static str,
    row: PhantomData<fn() -> (R, T)>,
}

impl<R, T> std::fmt::Debug for RowField<R, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RowField")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<R, T> RowField<R, T> {
    /// The key of the row's field `name`.
    pub const fn new(name: &'static str) -> Self {
        Self { name, row: PhantomData }
    }
}

impl<R, T> Clone for RowField<R, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R, T> Copy for RowField<R, T> {}

impl<R, T: 'static> ModelColumn<R> for RowField<R, T> {
    type Value = T;

    fn name(&self) -> &'static str {
        self.name
    }
}

/// Where a table's rows come from when no model's query reads them, such as the crawl errors that a
/// search engine's API reports. It reads one page of rows for the user, as [`SourceQuery`] asks.
///
/// The constants say what the source can do, and the panel fails to boot when the table claims
/// more: a sortable column that [`SORTABLE`](Self::SORTABLE) doesn't name, a search without
/// [`SEARCHABLE`](Self::SEARCHABLE), or a filter that [`FILTERABLE`](Self::FILTERABLE) doesn't name.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a source of a table's rows for a `{U}`",
    label = "no `impl halogen::table::TableSource<{U}>` for this type",
    note = "implement `halogen::table::TableSource<{U}>` for `{Self}` with its `Row` and the page of rows that it reads"
)]
pub trait TableSource<U>: Send + Sync + 'static {
    /// The rows that the source reads.
    type Row: Row;

    /// The fields that the source sorts by. A source that sorts by any, or that fills a table over
    /// pages, also sorts by the row's key, with which every sort ends, so that no row repeats or goes
    /// missing from one page to the next.
    const SORTABLE: &'static [&'static str] = &[];

    /// Whether the source searches its rows for [`SourceQuery::search`].
    const SEARCHABLE: bool = false;

    /// The names of the table's filters that the source applies.
    const FILTERABLE: &'static [&'static str] = &[];

    /// The page of rows that `query` asks for, as `user` may see them.
    fn records(
        &self,
        query: &SourceQuery,
        user: &U,
    ) -> impl Future<Output = laravel::Result<SourcePage<Self::Row>>> + Send;
}

/// What a [`TableSource`] reads: the list's query, of which the table keeps only what it offers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceQuery {
    /// The search, trimmed, when the table searches.
    pub search: Option<String>,
    /// The fields to sort by in turn, which end with the row's key, so that rows whose sorted values
    /// tie keep one order from page to page. A table over pages with no sort sorts by the key alone,
    /// and a table on one page with no sort sends none.
    pub sort: Vec<(&'static str, SortDirection)>,
    /// The values of the table's filters, by filter name.
    pub filters: BTreeMap<String, FilterValue>,
    /// The page, from 1.
    pub page: u64,
    /// How many rows a page holds, one of those that the table offers.
    pub per_page: u64,
}

impl Default for SourceQuery {
    /// The first page of the table as it opens, of ten rows.
    fn default() -> Self {
        Self {
            search: None,
            sort: Vec::new(),
            filters: BTreeMap::new(),
            page: 1,
            per_page: 10,
        }
    }
}

impl SourceQuery {
    /// The first and the last moment that the [`DateFilter`](super::DateFilter) named `filter` asks for, for a source
    /// of rows with a timestamp: `let (from, until) = query.period("taken_at");`. The days are those of the panel's
    /// [time zone](crate::Panel::timezone), a range such as the last seven days is counted from today, and an open end
    /// is `None`, as both are while the filter asks for nothing.
    pub fn period(&self, filter: &str) -> (Option<Timestamp>, Option<Timestamp>) {
        self.filters
            .get(filter)
            .and_then(FilterValue::as_str)
            .map_or((None, None), date_filter::period)
    }

    /// The query that `table`, whose rows `key` tells apart, reads from the list's `query`: the levels
    /// of its sort by the columns that the table sorts by, else the table's default sort, followed by
    /// the key, which a table over pages sorts by even with neither; its search when it searches; the
    /// filters it declares; and a page size it offers.
    pub(crate) fn new(table: &TableSpec, key: &'static str, query: &TableQuery) -> Self {
        let direction = |descending| {
            if descending {
                SortDirection::Desc
            } else {
                SortDirection::Asc
            }
        };
        let sortable = table.sortable_columns();
        let mut sort: Vec<(&'static str, SortDirection)> = Vec::new();
        for level in query.sort.iter().take(super::MAX_SORT_LEVELS) {
            if let Some(&column) = sortable.iter().find(|column| **column == level.name)
                && !sort.iter().any(|(sorted, _)| *sorted == column)
            {
                sort.push((column, direction(level.descending)));
            }
        }
        if sort.is_empty() {
            sort = table
                .shown_default_sort()
                .filter(|level| !level.named)
                .map(|level| (level.name, level.direction))
                .collect();
        }
        if (!sort.is_empty() || table.is_paginated()) && !sort.iter().any(|(column, _)| *column == key) {
            sort.push((key, SortDirection::Asc));
        }
        let searches = !table.searchable_columns().is_empty();
        let filters = query
            .filters
            .iter()
            .filter(|(name, _)| {
                table
                    .shown_filters()
                    .any(|filter| filter.filter().name() == name.as_str())
            })
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        Self {
            search: query
                .search
                .as_deref()
                .map(str::trim)
                .filter(|search| searches && !search.is_empty())
                .map(|search| search.chars().take(super::MAX_SEARCH_LENGTH).collect()),
            sort,
            filters,
            page: query.page.unwrap_or(1).max(1),
            per_page: table.per_page(query.per_page),
        }
    }

    /// How many rows the pages before this one hold.
    pub fn offset(&self) -> u64 {
        (self.page - 1).saturating_mul(self.per_page)
    }
}

/// A page of a [`TableSource`]'s rows, with the number of rows of every page when the source knows
/// it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SourcePage<R> {
    /// The page's rows, in the query's order.
    pub rows: Vec<R>,
    /// The number of rows on every page, which the pagination counts its pages from. Without it, the
    /// pagination offers the next page while this one is full.
    pub total: Option<u64>,
}

impl<R> SourcePage<R> {
    /// The page of `rows`, of a source that doesn't count its rows.
    pub const fn new(rows: Vec<R>) -> Self {
        Self { rows, total: None }
    }

    /// Sets the [`total`](Self::total).
    pub fn total(mut self, total: impl Into<Option<u64>>) -> Self {
        self.total = total.into();
        self
    }
}

impl<R: Row> SourcePage<R> {
    // Whether the page, which `asked` read, holds every row of its query: the first page of a table without pages, or
    // of one whose count or short page tells that no other follows.
    pub(crate) fn holds_every(&self, table: &TableSpec, asked: &SourceQuery) -> bool {
        asked.page == 1
            && (!table.is_paginated()
                || self.total.map_or((self.rows.len() as u64) < asked.per_page, |total| {
                    total <= asked.per_page
                }))
    }

    // The summaries of the page's rows, as `table` shows them: of every row of the query when the page holds them
    // all, or else of the page's alone. The source computes no aggregate of its own.
    pub(crate) fn summaries(&self, table: &TableSpec, asked: &SourceQuery) -> laravel::Result<TableSummaries> {
        let rows = self
            .rows
            .iter()
            .map(serde_json::to_value)
            .collect::<Result<Vec<_>, _>>()?;
        let summed = table.summarize_rows(&rows)?;
        Ok(if self.holds_every(table, asked) {
            TableSummaries {
                page: None,
                all: Some(summed),
            }
        } else {
            TableSummaries {
                page: Some(summed),
                all: None,
            }
        })
    }
}

/// The page of `page`'s rows that `asked` read, as `table`, the one that the user sees of the table
/// `resource`, draws it: each row holds its key and what the table's columns show of it, their
/// computed values and cells among them, with HTML sanitized and each image's URL in place of its
/// path. `page_name` is the query string's name of the page, `can` what the user may do to each row,
/// by key, and `title` the row's own title, which a store's resource may give it.
pub(crate) async fn records_of<R: Row>(
    table: &UserTable,
    resource: &schema::Resource,
    page: &SourcePage<R>,
    asked: &SourceQuery,
    page_name: &str,
    can: &BTreeMap<String, Abilities>,
    title: Option<fn(&R) -> String>,
) -> laravel::Result<Value> {
    let shown = index_attributes(resource);
    let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
    let found: Vec<_> = page
        .rows
        .iter()
        .map(|row| ErasedRecord::new(&resource.slug, row))
        .collect();
    let mut rows = Vec::with_capacity(page.rows.len());
    for (row, record) in page.rows.iter().zip(&found) {
        let mut values = attributes_of(row, &shown, Map::new())?;
        values.extend(table.computed_states(record, LazyStates::Inline));
        if let Some(title) = title {
            values.insert(schema::RECORD_TITLE.to_owned(), Value::String(title(row)));
        }
        rows.push(values);
    }
    let mut records = source_page(rows, page.total, asked.page, asked.per_page, page_name)?;
    resolve_image_urls(table, &mut records, R::KEY, can, PrivateFiles::Links).await?;
    table.render_values(&mut records);
    table.fill_loaded_columns(&mut records, &found).await?;
    Ok(records)
}

/// The paginated JSON of `rows`, the page `page` of `per_page` rows that a source read, with the number of rows of every
/// page when the source knows it, under the query parameter `page_name`.
pub(crate) fn source_page<T: Serialize>(
    rows: Vec<T>,
    total: Option<u64>,
    page: u64,
    per_page: u64,
    page_name: &str,
) -> laravel::Result<Value> {
    Ok(match total {
        Some(total) => serde_json::to_value(Paginator::new(rows, total, per_page, page))?,
        // laravel-rust's `SimplePaginator` has no public constructor, so its JSON is written here.
        None => {
            let full = rows.len() as u64 >= per_page;
            let offset = (page - 1).saturating_mul(per_page);
            let from = (!rows.is_empty()).then(|| offset + 1);
            let to = from.map(|from| from + rows.len() as u64 - 1);
            json!({
                "current_page": page,
                "data": rows,
                "from": from,
                "to": to,
                "per_page": per_page,
                "next_page_url": full.then(|| format!("?{page_name}={}", page + 1)),
                "prev_page_url": (page > 1).then(|| format!("?{page_name}={}", page - 1)),
            })
        }
    })
}

/// What `table`, a table of `owner` filled by the source `S`, claims that `S` can't do, each as a
/// sentence that names the column or the filter. The panel refuses to boot with any.
pub fn source_problems<U, S: TableSource<U>>(owner: &str, table: &Table<S::Row>) -> Vec<String> {
    SourceOffer::of::<U, S>().source_table_problems(owner, &table.spec)
}

impl TableSpec {
    /// What this table of `owner` has that only a model's query can list, where its `lister`, a store or a source,
    /// lists the records itself.
    pub(crate) fn model_only_problems(&self, owner: &str, lister: &str) -> Vec<String> {
        let model_only = [
            (!self.to_schema().tabs.is_empty(), "tabs, which narrow a model's query"),
            (self.has_groups(), "groups, which order a model's query"),
            (self.board.is_some(), "a board, which groups a model's query"),
            (self.calendar.is_some(), "a calendar, which narrows a model's query"),
            (
                self.is_reorderable(),
                "`reorderable(..)`, which writes the positions through a model's query",
            ),
            (self.tree.is_some(), "a tree, which reads the key of a model's record"),
            (
                self.pagination_mode().is_cursor(),
                "cursor pagination, which reads a model's query after a cursor",
            ),
            (
                !self.query_filters().is_empty() || self.has_query_callbacks(),
                "a filter whose `scope` or `query_with` narrows a model's query",
            ),
            (
                self.has_search_callback(),
                "a `search_with` that narrows a model's query",
            ),
            (
                !self.named_sorts().is_empty(),
                "a named sort, whose `order_with` orders a model's query",
            ),
        ];
        model_only
            .into_iter()
            .filter(|(has, _)| *has)
            .map(|(_, what)| {
                format!(
                    "{owner}'s table has {what}: its {lister} lists the records itself, from the list's query, so \
                     remove it"
                )
            })
            .collect()
    }
}

/// What a [`TableSource`] can do, which its table may claim no more than.
pub(crate) struct SourceOffer {
    source: &'static str,
    key: &'static str,
    sortable: &'static [&'static str],
    searchable: bool,
    filterable: &'static [&'static str],
}

impl SourceOffer {
    pub(crate) fn of<U, S: TableSource<U>>() -> Self {
        Self {
            source: std::any::type_name::<S>(),
            key: <S::Row as Row>::KEY,
            sortable: S::SORTABLE,
            searchable: S::SEARCHABLE,
            filterable: S::FILTERABLE,
        }
    }

    pub(crate) fn source_table_problems(&self, owner: &str, table: &TableSpec) -> Vec<String> {
        let mut problems = self.problems(owner, table);
        problems.extend(table.model_only_problems(owner, "source"));
        problems
    }

    pub(crate) fn problems(&self, owner: &str, table: &TableSpec) -> Vec<String> {
        let Self { source, key, .. } = self;
        let mut problems: Vec<String> = table
            .sortable_columns()
            .into_iter()
            .filter(|column| !self.sortable.contains(column))
            .map(|column| {
                format!(
                    "{owner} sorts by `{column}`, which its source `{source}` doesn't sort by: sort by it there and \
                     name it in `SORTABLE`, or drop `sortable()`"
                )
            })
            .collect();
        if !self.sortable.contains(key) {
            if table.is_paginated() {
                problems.push(format!(
                    "{owner} pages its rows, but its source `{source}` doesn't sort by the row's key `{key}`, \
                     which keeps each row on one page: sort by it there and name it in `SORTABLE`"
                ));
            } else if !self.sortable.is_empty() {
                problems.push(format!(
                    "{owner}'s source `{source}` sorts, but not by the row's key `{key}`, with which every sort ends: \
                     sort by it last and name it in `SORTABLE`"
                ));
            }
        }
        if !self.searchable && !table.searchable_columns().is_empty() {
            problems.push(format!(
                "{owner} searches, which its source `{source}` doesn't: search there and set `SEARCHABLE`, \
                 or drop `searchable()`"
            ));
        }
        problems.extend(
            table
                .shown_filters()
                .map(|filter| filter.filter().name())
                .filter(|name| !self.filterable.contains(name))
                .map(|name| {
                    format!(
                        "{owner} has the filter `{name}`, which its source `{source}` doesn't apply: apply it \
                         there and name it in `FILTERABLE`, or remove it"
                    )
                }),
        );
        problems.extend(table.custom_summaries().map(|name| {
            format!(
                "{owner} has the custom summary `{name}`, whose aggregate its source `{source}` has no query for: \
                 remove it"
            )
        }));
        problems
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::schema::props::SortLevel;
    use crate::table::{Group, SelectFilter, Tab, TextColumn};

    #[derive(Debug, Clone, PartialEq, Serialize)]
    struct CrawlError {
        url: String,
        clicks: i64,
    }

    impl CrawlError {
        #[allow(non_upper_case_globals)]
        const url: RowField<Self, String> = RowField::new("url");
        #[allow(non_upper_case_globals)]
        const clicks: RowField<Self, i64> = RowField::new("clicks");
    }

    impl Row for CrawlError {
        const NAME: &'static str = "CrawlError";
        const KEY: &'static str = "url";
    }

    // Tied rows come in whatever order, as an API or a database returns them without a sort that tells them apart.
    struct Report {
        rows: Mutex<Vec<CrawlError>>,
    }

    impl TableSource<()> for Report {
        type Row = CrawlError;

        const SORTABLE: &'static [&'static str] = &["clicks", "url"];

        async fn records(&self, query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<CrawlError>> {
            let mut held = self.rows.lock().unwrap();
            held.rotate_left(1);
            let mut rows = held.clone();
            rows.sort_by(|a, b| {
                query
                    .sort
                    .iter()
                    .fold(std::cmp::Ordering::Equal, |order, (column, direction)| {
                        let by = match *column {
                            "clicks" => a.clicks.cmp(&b.clicks),
                            _ => a.url.cmp(&b.url),
                        };
                        order.then(if *direction == SortDirection::Desc {
                            by.reverse()
                        } else {
                            by
                        })
                    })
            });
            let start = usize::try_from(query.offset()).unwrap();
            let rows = rows
                .into_iter()
                .skip(start)
                .take(usize::try_from(query.per_page).unwrap())
                .collect();
            Ok(SourcePage {
                rows,
                total: Some(u64::try_from(held.len()).unwrap()),
            })
        }
    }

    fn table() -> Table<CrawlError> {
        Table::new()
            .columns((
                TextColumn::new(CrawlError::url),
                TextColumn::new(CrawlError::clicks).sortable(),
            ))
            .paginated([2])
    }

    #[test]
    fn a_source_s_page_sums_up_every_row_when_it_holds_them_all_and_else_its_own() {
        use crate::table::{Average, CustomSummary, Range, Sum};

        let table = Table::new()
            .columns((
                TextColumn::new(CrawlError::url).summarize(Range::new()),
                TextColumn::new(CrawlError::clicks).summarize((Sum::new(), Average::new())),
            ))
            .paginated([2]);
        assert!(source_problems::<(), Report>("The crawl errors table", &table).is_empty());
        let custom = Table::new().columns(
            (TextColumn::new(CrawlError::clicks).summarize(CustomSummary::<i64>::new(
                "pages",
                laravel::db::col("url").count_distinct(),
            )),),
        );
        let problems = source_problems::<(), Report>("The crawl errors table", &custom);
        assert!(
            problems.iter().any(|problem| problem
                .starts_with("The crawl errors table has the custom summary `pages`, whose aggregate its source `")),
            "{problems:?}"
        );
        let rows = vec![
            CrawlError {
                url: "/b".into(),
                clicks: 3,
            },
            CrawlError {
                url: "/a".into(),
                clicks: 4,
            },
        ];
        let asked = |page| SourceQuery {
            search: None,
            sort: Vec::new(),
            filters: BTreeMap::new(),
            page,
            per_page: 2,
        };
        let whole = SourcePage {
            rows: rows.clone(),
            total: Some(2),
        };
        let summaries = whole.summaries(&table.spec, &asked(1)).unwrap();
        assert_eq!(summaries.page, None);
        assert_eq!(
            serde_json::to_value(summaries.all).unwrap(),
            json!({
                "url": { "range": { "min": "/a", "max": "/b" } },
                "clicks": { "sum": 7, "average": 3.5 },
            })
        );
        let first = SourcePage { rows, total: Some(5) };
        let summaries = first.summaries(&table.spec, &asked(1)).unwrap();
        assert_eq!(summaries.all, None);
        assert_eq!(serde_json::to_value(summaries.page).unwrap()["clicks"]["sum"], 7);
    }

    #[laravel::test]
    async fn rows_whose_sorted_values_tie_keep_one_order_across_pages() {
        let rows = ["/d", "/a", "/c", "/b", "/e"].map(|url| CrawlError {
            url: url.into(),
            clicks: if url == "/e" { 9 } else { 3 },
        });
        let report = Report {
            rows: Mutex::new(rows.to_vec()),
        };
        let table = table();
        let mut listed = Vec::new();
        for page in 1..=3 {
            let query = SourceQuery::new(
                &table.spec,
                CrawlError::KEY,
                &TableQuery {
                    sort: vec![SortLevel {
                        name: "clicks".into(),
                        descending: true,
                    }],
                    page: Some(page),
                    ..TableQuery::default()
                },
            );
            assert_eq!(
                query.sort,
                [("clicks", SortDirection::Desc), ("url", SortDirection::Asc)]
            );
            let page = report.records(&query, &()).await.unwrap();
            listed.extend(page.rows.into_iter().map(|row| row.url));
        }
        assert_eq!(listed, ["/e", "/a", "/b", "/c", "/d"]);
    }

    #[laravel::test]
    async fn rows_keep_one_order_across_pages_without_a_sort() {
        let rows = ["/d", "/a", "/c", "/b", "/e"].map(|url| CrawlError {
            url: url.into(),
            clicks: 3,
        });
        let report = Report {
            rows: Mutex::new(rows.to_vec()),
        };
        let table = table();
        let mut listed = Vec::new();
        for page in 1..=3 {
            let query = SourceQuery::new(
                &table.spec,
                CrawlError::KEY,
                &TableQuery {
                    page: Some(page),
                    ..TableQuery::default()
                },
            );
            assert_eq!(query.sort, [("url", SortDirection::Asc)]);
            let page = report.records(&query, &()).await.unwrap();
            listed.extend(page.rows.into_iter().map(|row| row.url));
        }
        assert_eq!(listed, ["/a", "/b", "/c", "/d", "/e"]);

        let one_page = SourceQuery::new(
            &table.without_pagination().spec,
            CrawlError::KEY,
            &TableQuery::default(),
        );
        assert!(one_page.sort.is_empty(), "{one_page:?}");
    }

    #[test]
    fn the_query_keeps_what_the_table_offers() {
        let query = SourceQuery::new(
            &table().spec,
            CrawlError::KEY,
            &TableQuery {
                search: Some("  404 ".into()),
                sort: vec![SortLevel {
                    name: "url".into(),
                    descending: false,
                }],
                per_page: Some(100),
                filters: BTreeMap::from([("status".into(), FilterValue::from("gone"))]),
                ..TableQuery::default()
            },
        );
        assert_eq!(
            query,
            SourceQuery {
                search: None,
                sort: vec![("url", SortDirection::Asc)],
                filters: BTreeMap::new(),
                page: 1,
                per_page: 2
            }
        );
    }

    #[test]
    fn a_source_that_cant_do_what_its_table_claims_fails_the_boot() {
        struct Unsorted;

        impl TableSource<()> for Unsorted {
            type Row = CrawlError;

            async fn records(&self, _query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<CrawlError>> {
                Ok(SourcePage {
                    rows: Vec::new(),
                    total: None,
                })
            }
        }

        struct WithoutKey;

        impl TableSource<()> for WithoutKey {
            type Row = CrawlError;

            const SORTABLE: &'static [&'static str] = &["clicks"];
            const SEARCHABLE: bool = true;

            async fn records(&self, _query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<CrawlError>> {
                Ok(SourcePage {
                    rows: Vec::new(),
                    total: None,
                })
            }
        }

        let claims = Table::new()
            .columns((
                TextColumn::new(CrawlError::url).searchable(),
                TextColumn::new(CrawlError::clicks).sortable(),
            ))
            .filters((SelectFilter::new(CrawlError::url).options([("/a", "A")]),));
        let problems = source_problems::<(), Unsorted>("The Search Console page", &claims);
        assert_eq!(problems.len(), 4, "{problems:?}");
        assert!(problems[0].starts_with("The Search Console page sorts by `clicks`, which its source"));
        assert!(problems[1].starts_with("The Search Console page pages its rows, but its source"));
        assert!(problems[2].starts_with("The Search Console page searches"));
        assert!(problems[3].starts_with("The Search Console page has the filter `url`"));
        let one_page = Table::new()
            .columns((TextColumn::new(CrawlError::url),))
            .without_pagination();
        assert!(source_problems::<(), Unsorted>("The Search Console page", &one_page).is_empty());

        let model_only = table()
            .tabs([Tab::new("clicked")])
            .default_group(Group::new(CrawlError::url))
            .reorderable(CrawlError::clicks)
            .cursor_paginate();
        let problems = source_problems::<(), Report>("The Search Console page", &model_only);
        assert_eq!(
            problems,
            [
                "tabs, which narrow a model's query",
                "groups, which order a model's query",
                "`reorderable(..)`, which writes the positions through a model's query",
                "cursor pagination, which reads a model's query after a cursor",
            ]
            .map(|what| format!(
                "The Search Console page's table has {what}: its source lists the records itself, from the list's query, so \
                 remove it"
            ))
        );

        let problems = source_problems::<(), WithoutKey>("The Search Console page", &table());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].ends_with(
            "doesn't sort by the row's key `url`, which keeps each row on one page: \
             sort by it there and name it in `SORTABLE`"
        ));
        let problems = source_problems::<(), WithoutKey>("The Search Console page", &table().without_pagination());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].ends_with(
            "sorts, but not by the row's key `url`, with which every sort ends: \
             sort by it last and name it in `SORTABLE`"
        ));
        assert!(source_problems::<(), Report>("The Search Console page", &table()).is_empty());
    }
}
