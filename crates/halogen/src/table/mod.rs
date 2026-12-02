//! The list page of a resource, built from columns and filters bound to typed model columns.

mod column;
mod columns;
mod filter;
mod filters;
mod pagination;

pub use column::Column;
pub(crate) use column::column;
pub use columns::icon_column::IconColumn;
pub use columns::text_column::TextColumn;
pub(crate) use filter::filter;
pub use filter::{Constraint, Filter};
pub use filters::select_filter::{MAX_RELATIONSHIP_OPTIONS, SelectFilter, option_text};
pub use filters::ternary_filter::TernaryFilter;
pub use pagination::{MAX_PER_PAGE, PER_PAGE_OPTIONS, PaginationMode};

use serde_json::{Map, Value};

use crate::form::{list, tuples};
use crate::{ModelColumn, TableQuery, schema};

/// A column of a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of a `Table<{M}>`",
    label = "this column isn't bound to a column of `{M}`",
    note = "a table's columns take its own model's columns, as in `TextColumn::new(Post::title)` in a `Table<Post>`"
)]
pub trait TableColumn<M>: Send + Sync + 'static {
    fn to_schema(&self) -> schema::Column;

    fn column(&self) -> &Column;
}

/// A filter of a `Table<M>`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a filter of a `Table<{M}>`",
    label = "this filter isn't bound to a column of `{M}`",
    note = "a table's filters take its own model's columns, as in `TernaryFilter::new(Post::published)` in a `Table<Post>`"
)]
pub trait TableFilter<M>: Send + Sync + 'static {
    fn to_schema(&self) -> schema::Filter;

    fn filter(&self) -> &Filter;

    /// What the query-string value asks of the list query, or `None` to ignore a value the filter
    /// doesn't understand.
    fn constraint(&self, value: &str) -> Option<Constraint>;
}

impl<M: 'static> TableColumn<M> for Box<dyn TableColumn<M>> {
    fn to_schema(&self) -> schema::Column {
        (**self).to_schema()
    }

    fn column(&self) -> &Column {
        (**self).column()
    }
}

impl<M: 'static> TableFilter<M> for Box<dyn TableFilter<M>> {
    fn to_schema(&self) -> schema::Filter {
        (**self).to_schema()
    }

    fn filter(&self) -> &Filter {
        (**self).filter()
    }

    fn constraint(&self, value: &str) -> Option<Constraint> {
        (**self).constraint(value)
    }
}

/// The list page of the model `M`.
///
/// ```ignore
/// Table::new()
///     .columns((
///         TextColumn::new(User::name).sortable().searchable(),
///         TextColumn::new(User::created_at).date_time(),
///     ))
///     .filters([TernaryFilter::new(User::email_verified_at).name("verified")])
/// ```
pub struct Table<M> {
    columns: Vec<Box<dyn TableColumn<M>>>,
    filters: Vec<Box<dyn TableFilter<M>>>,
    pagination_mode: PaginationMode,
    default_sort: Option<(&'static str, SortDirection)>,
    record_url: RowLink<M>,
    create_another: bool,
}

/// The direction of a sort.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Where a row of the list leads, which [`Table::record_url_of`] tells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordUrl {
    /// The record's edit page, or its View page when the user may view but not update it.
    Page,
    /// The URL that [`Table::record_url`] gives the record.
    Url(String),
    /// Nowhere: the row isn't a link.
    Disabled,
}

type BoxRecordUrl<M> = Box<dyn Fn(&M) -> Option<String> + Send + Sync>;

enum RowLink<M> {
    Page,
    Custom(BoxRecordUrl<M>),
    Disabled,
}

impl<M: 'static> Table<M> {
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            filters: Vec::new(),
            pagination_mode: PaginationMode::Default,
            default_sort: None,
            record_url: RowLink::Page,
            create_another: true,
        }
    }

    /// Adds columns after the ones the table already has. Pass a tuple to mix column types, or an
    /// array or `Vec` of one type.
    pub fn columns<K>(mut self, columns: impl IntoColumns<M, K>) -> Self {
        self.columns.extend(columns.into_columns());
        self
    }

    /// Adds filters after the ones the table already has.
    pub fn filters<K>(mut self, filters: impl IntoFilters<M, K>) -> Self {
        self.filters.extend(filters.into_filters());
        self
    }

    /// Sorts the list by `column` while its query asks for no sort, and shows the sort in the header.
    /// The table may then be sorted by `column`, whether or not one of its columns is `sortable()`.
    pub fn default_sort<C: ModelColumn<M>>(mut self, column: C, direction: SortDirection) -> Self {
        self.default_sort = Some((column.name(), direction));
        self
    }

    /// Links each row to the URL that `url` gives its record, rather than to the record's edit or
    /// View page. A row whose URL is `None`, or neither relative nor `http(s)`, isn't a link.
    ///
    /// ```ignore
    /// table.record_url(|post: &Post| post.published.then(|| format!("/blog/{}", post.slug)))
    /// ```
    pub fn record_url<R: Into<Option<String>>>(mut self, url: impl Fn(&M) -> R + Send + Sync + 'static) -> Self {
        self.record_url = RowLink::Custom(Box::new(move |record| url(record).into()));
        self
    }

    /// Leaves the rows unlinked. Their actions still lead to the record's pages.
    pub fn without_record_url(mut self) -> Self {
        self.record_url = RowLink::Disabled;
        self
    }

    /// Where the row of `record` leads.
    pub fn record_url_of(&self, record: &M) -> RecordUrl {
        match &self.record_url {
            RowLink::Page => RecordUrl::Page,
            RowLink::Custom(url) => match url(record) {
                Some(url) if is_link(&url) => RecordUrl::Url(url),
                _ => RecordUrl::Disabled,
            },
            RowLink::Disabled => RecordUrl::Disabled,
        }
    }

    /// Leaves "Create & create another" off the create page.
    pub fn without_create_another(mut self) -> Self {
        self.create_another = false;
        self
    }

    fn iter_columns(&self) -> impl Iterator<Item = &Column> {
        self.columns.iter().map(|column| column.column())
    }

    /// The filter that reads `filter[name]`.
    fn filter_named(&self, name: &str) -> Option<&dyn TableFilter<M>> {
        self.filters
            .iter()
            .find(|filter| filter.filter().name() == name)
            .map(|filter| &**filter)
    }

    /// The columns a search looks in.
    pub fn searchable_columns(&self) -> Vec<&'static str> {
        self.iter_columns()
            .filter(|column| column.is_searchable())
            .map(Column::name)
            .collect()
    }

    /// The columns the table may be sorted by: its sortable columns and its default sort's.
    pub fn sortable_columns(&self) -> Vec<&'static str> {
        let mut columns: Vec<_> = self
            .iter_columns()
            .filter(|column| column.is_sortable())
            .map(Column::name)
            .collect();
        if let Some((column, _)) = self.default_sort
            && !columns.contains(&column)
        {
            columns.push(column);
        }
        columns
    }

    /// The constraints that the `filter[..]` values of a query string ask for. Unknown filters and
    /// values are ignored.
    pub fn constraints<K: AsRef<str>, V: AsRef<str>>(
        &self,
        values: impl IntoIterator<Item = (K, V)>,
    ) -> Vec<Constraint> {
        values
            .into_iter()
            .filter_map(|(name, value)| self.filter_named(name.as_ref())?.constraint(value.as_ref()))
            .collect()
    }

    /// Gives each relationship filter on `column` in `schema`, this table's schema, the related
    /// records as its `options`, labels keyed by value. `#[halogen::resource]` loads them, because
    /// `halogen` builds without a database driver.
    pub fn fill_relationship_options(&self, schema: &mut schema::Table, column: &str, options: Map<String, Value>) {
        for (filter, filter_schema) in self.filters.iter().zip(&mut schema.filters) {
            let props = &mut filter_schema.props;
            if filter.filter().column() == column
                && props.contains_key("relationship")
                && !props.contains_key("options")
            {
                props.insert("options".into(), Value::Object(options.clone()));
            }
        }
    }

    pub fn to_schema(&self) -> schema::Table {
        schema::Table {
            columns: self.columns.iter().map(|column| column.to_schema()).collect(),
            filters: self.filters.iter().map(|filter| filter.to_schema()).collect(),
            default_sort: self.default_sort.map(|(column, direction)| schema::DefaultSort {
                column: column.into(),
                descending: direction == SortDirection::Desc,
            }),
            create_another: self.create_another,
            ..schema::Table::default()
        }
    }
}

/// Whether a record URL is safe to link: relative, or `http(s)`. A URL with any other scheme, such
/// as `javascript:`, could run script in the panel.
fn is_link(url: &str) -> bool {
    match url.find([':', '/', '?', '#']) {
        Some(end) if url[end..].starts_with(':') => {
            let scheme = &url[..end];
            scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
        }
        _ => true,
    }
}

impl TableQuery {
    /// The query, sorted as `table`, a table's schema, sorts by default when it asks for no sort,
    /// so that the list is sorted and its header shows the sort.
    pub fn with_default_sort(mut self, table: &schema::Table) -> Self {
        if let (None, Some(sort)) = (&self.sort, &table.default_sort) {
            self.sort = Some(sort.column.clone());
            self.descending = sort.descending;
        }
        self
    }
}

impl<M: 'static> Default for Table<M> {
    fn default() -> Self {
        Self::new()
    }
}

/// Columns that [`Table::columns`] accepts: a tuple of columns, or an array, `Vec` or iterator of
/// one column type. `K` tells the two apart; Rust infers it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of table columns for this model",
    label = "expected a tuple, array or `Vec` of columns bound to this table's model",
    note = "write the columns as a tuple to mix types: `(TextColumn::new(Post::title), IconColumn::new(Post::published).boolean())`"
)]
pub trait IntoColumns<M, K> {
    fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>>;
}

/// Filters that [`Table::filters`] accepts: a tuple of filters, or an array, `Vec` or iterator of
/// one filter type. `K` tells the two apart; Rust infers it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of table filters for this model",
    label = "expected a tuple, array or `Vec` of filters bound to this table's model",
    note = "write the filters as a tuple to mix types: `(TernaryFilter::new(Post::published), SelectFilter::new(Post::status))`"
)]
pub trait IntoFilters<M, K> {
    fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>>;
}

impl<M: 'static, I: IntoIterator<Item = C>, C: TableColumn<M>> IntoColumns<M, (list::Iter, C)> for I {
    fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>> {
        self.into_iter()
            .map(|column| Box::new(column) as Box<dyn TableColumn<M>>)
            .collect()
    }
}

impl<M: 'static, I: IntoIterator<Item = F>, F: TableFilter<M>> IntoFilters<M, (list::Iter, F)> for I {
    fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>> {
        self.into_iter()
            .map(|filter| Box::new(filter) as Box<dyn TableFilter<M>>)
            .collect()
    }
}

macro_rules! tuple_lists {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: TableColumn<M>),+> IntoColumns<M, (list::Tuple, $($c),+)> for ($($c,)+) {
            fn into_columns(self) -> Vec<Box<dyn TableColumn<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }

        impl<M: 'static, $($c: TableFilter<M>),+> IntoFilters<M, (list::Tuple, $($c),+)> for ($($c,)+) {
            fn into_filters(self) -> Vec<Box<dyn TableFilter<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }
    };
}

tuples!(tuple_lists);

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    fn table() -> Table<Post> {
        Table::new()
            .columns((
                TextColumn::new(Post::ID).label("ID").sortable(),
                TextColumn::new(Post::TITLE).sortable().searchable(),
                TextColumn::new(Post::BODY).badge().searchable().toggleable(),
                IconColumn::new(Post::PUBLISHED).boolean(),
                TextColumn::new(Post::CREATED_AT).date_time().sortable().toggleable(),
            ))
            .filters((
                TernaryFilter::new(Post::PUBLISHED_AT).name("scheduled"),
                TernaryFilter::new(Post::PUBLISHED),
                SelectFilter::new(Post::TITLE).label("Exact title"),
            ))
    }

    #[test]
    fn columns_and_filters_serialize() {
        let schema = serde_json::to_value(table().to_schema()).unwrap();
        assert_eq!(
            schema["columns"][0],
            json!({
                "component": "TextColumn",
                "name": "id",
                "label": "ID",
                "sortable": true,
                "searchable": false,
                "toggleable": false,
            })
        );
        assert_eq!(schema["columns"][2]["component"], json!("TextColumn"));
        assert_eq!(schema["columns"][2]["badge"], json!(true));
        assert_eq!(schema["columns"][3]["component"], json!("IconColumn"));
        assert_eq!(schema["columns"][4]["format"], json!("dateTime"));
        assert_eq!(schema["columns"][4]["label"], json!("Created at"));
        assert_eq!(
            schema["filters"][0],
            json!({ "component": "TernaryFilter", "name": "scheduled", "label": "Scheduled" })
        );
        assert_eq!(schema["filters"][2]["label"], json!("Exact title"));
        assert_eq!(schema["recordActions"], json!([]));
    }

    #[test]
    fn sorting_and_searching_are_whitelisted() {
        let table = table();
        assert_eq!(table.sortable_columns(), ["id", "title", "created_at"]);
        assert_eq!(table.searchable_columns(), ["title", "body"]);
        assert_eq!(
            table
                .filters
                .iter()
                .map(|filter| filter.filter().column())
                .collect::<Vec<_>>(),
            ["published_at", "published", "title"]
        );
    }

    #[test]
    fn filter_values_become_constraints() {
        let values = BTreeMap::from([
            ("scheduled", "0"),
            ("published", "true"),
            ("title", "Hello"),
            ("unknown", "1"),
        ]);
        assert_eq!(
            table().constraints(values),
            [
                Constraint::Equals("published", json!(true)),
                Constraint::IsNull("published_at"),
                Constraint::Equals("title", json!("Hello")),
            ]
        );
        assert_eq!(
            table().constraints([("scheduled", "1")]),
            [Constraint::IsNotNull("published_at")]
        );
        assert!(table().constraints([("scheduled", "maybe")]).is_empty());
    }

    #[test]
    fn relationship_filters_get_their_options() {
        let table = Table::<Post>::new().filters((
            SelectFilter::relationship(Post::ID, Post::TITLE).name("author"),
            SelectFilter::new(Post::ID).options([(1, "One")]),
            TernaryFilter::new(Post::PUBLISHED),
        ));
        let mut schema = table.to_schema();
        let options = Map::from_iter([("7".to_owned(), json!("Ann"))]);
        table.fill_relationship_options(&mut schema, "id", options);
        let schema = serde_json::to_value(schema).unwrap();
        assert_eq!(schema["filters"][0]["options"], json!({ "7": "Ann" }));
        assert_eq!(schema["filters"][1]["options"], json!({ "1": "One" }));
        assert!(schema["filters"][2].get("options").is_none());
    }

    #[test]
    fn a_default_sort_sorts_a_query_that_asks_for_none() {
        let scheduled = table().default_sort(Post::PUBLISHED_AT, SortDirection::Desc);
        assert_eq!(
            scheduled.sortable_columns(),
            ["id", "title", "created_at", "published_at"]
        );
        let schema = scheduled.to_schema();
        assert_eq!(
            serde_json::to_value(&schema).unwrap()["defaultSort"],
            json!({ "column": "published_at", "descending": true })
        );

        let query = TableQuery::parse("search=x").with_default_sort(&schema);
        assert_eq!((query.sort.as_deref(), query.descending), (Some("published_at"), true));
        let query = TableQuery::parse("sort=title").with_default_sort(&schema);
        assert_eq!((query.sort.as_deref(), query.descending), (Some("title"), false));

        let sorted = table().default_sort(Post::TITLE, SortDirection::Asc);
        assert_eq!(sorted.sortable_columns(), ["id", "title", "created_at"]);
        let query = TableQuery::parse("").with_default_sort(&sorted.to_schema());
        assert_eq!((query.sort.as_deref(), query.descending), (Some("title"), false));
        assert_eq!(TableQuery::parse("").with_default_sort(&table().to_schema()).sort, None);
    }

    #[test]
    fn rows_link_to_their_page_unless_the_table_says_otherwise() {
        assert_eq!(table().record_url_of(&Post), RecordUrl::Page);
        assert_eq!(table().without_record_url().record_url_of(&Post), RecordUrl::Disabled);
        assert_eq!(
            table().record_url(|_| "/blog/hello".to_owned()).record_url_of(&Post),
            RecordUrl::Url("/blog/hello".into())
        );
        assert_eq!(table().record_url(|_| None).record_url_of(&Post), RecordUrl::Disabled);
    }

    #[test]
    fn record_urls_are_relative_or_http() {
        for url in [
            "/blog/1",
            "blog/1",
            "?page=2",
            "#top",
            "https://example.com",
            "HTTP://example.com/a:b",
            "/a:b",
        ] {
            assert!(is_link(url), "{url}");
        }
        for url in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            " javascript:x",
            "java\tscript:x",
            "data:text/html,x",
            "mailto:a@b.c",
        ] {
            assert!(!is_link(url), "{url}");
            let table = table().record_url(move |_| url.to_owned());
            assert_eq!(table.record_url_of(&Post), RecordUrl::Disabled, "{url}");
        }
    }

    #[test]
    fn create_another_is_on_unless_turned_off() {
        assert!(table().to_schema().create_another);
        assert!(!table().without_create_another().to_schema().create_another);
    }

    #[test]
    fn a_nullable_bool_is_filtered_on_its_value() {
        let table = Table::<Post>::new().filters([TernaryFilter::new(Post::FEATURED)]);
        assert_eq!(
            table.constraints([("featured", "1")]),
            [Constraint::Equals("featured", json!(true))]
        );
        assert_eq!(
            table.constraints([("featured", "0")]),
            [Constraint::Equals("featured", json!(false))]
        );
    }
}
