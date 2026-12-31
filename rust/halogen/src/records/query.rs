use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::{ExposedSchema, MAX_PER_PAGE};
use crate::offered;
use crate::resource::{TableQuery, asked_text};
use crate::schema::TableTab;
use crate::table::FilterValue;

/// What [`UserRecords::list`](super::UserRecords::list) reads: what the list of the resource offers, as
/// its [`schema`](super::UserRecords::schema) describes it. Anything else is an
/// [`Invalid`](super::ResourceError::Invalid) query.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct ListQuery {
    /// A tab of the list, by name.
    pub tab: Option<String>,
    /// A lens of the resource, by name, whose list takes the place of the resource's, so that it goes without a tab.
    pub lens: Option<String>,
    /// Words that each record matches.
    pub search: Option<String>,
    /// The filters' values, by name. A blank one filters nothing.
    pub filters: Map<String, Value>,
    /// The columns to sort by, with a comma between two and a `-` before one in descending order.
    pub sort: Option<String>,
    /// The group to list the records in, with a `-` before it in descending order.
    pub group: Option<String>,
    /// Whether to read the columns' summaries too.
    pub summaries: bool,
    /// The size of the page, up to [`MAX_PER_PAGE`], or the list's own.
    pub per_page: Option<u64>,
    /// The [`next`](super::RecordList::next) of the page before this one, which every field but
    /// `summaries` leaves alone.
    pub cursor: Option<String>,
}

impl ListQuery {
    /// The first page of the list as it opens.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the [`tab`](Self::tab).
    pub fn tab(mut self, tab: impl Into<String>) -> Self {
        self.tab = Some(tab.into());
        self
    }

    /// Sets the [`lens`](Self::lens).
    pub fn lens(mut self, lens: impl Into<String>) -> Self {
        self.lens = Some(lens.into());
        self
    }

    /// Sets the [`search`](Self::search).
    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    /// Adds the value of the filter `name` to the [`filters`](Self::filters).
    pub fn filter(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.filters.insert(name.into(), value.into());
        self
    }

    /// Sets the [`sort`](Self::sort).
    pub fn sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    /// Sets the [`group`](Self::group).
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Reads the columns' [`summaries`](Self::summaries) too.
    pub fn summaries(mut self) -> Self {
        self.summaries = true;
        self
    }

    /// Sets the size of the page, [`per_page`](Self::per_page).
    pub fn per_page(mut self, records: u64) -> Self {
        self.per_page = Some(records);
        self
    }

    /// Sets the [`cursor`](Self::cursor), the [`next`](super::RecordList::next) of the page before.
    pub fn cursor(mut self, cursor: impl Into<Option<String>>) -> Self {
        self.cursor = cursor.into();
        self
    }
}

// Unlike the panel's list, which drops what it doesn't offer, a client hears what it asked for wrong, and what the list
// offers instead.
pub(super) fn table_query(
    schema: &ExposedSchema,
    tabs: &[TableTab],
    lenses: &[&str],
    request: ListQuery,
) -> (TableQuery, InvalidInput) {
    let mut invalid = InvalidInput::new();
    let mut query = TableQuery::default();
    match (request.tab, request.lens) {
        (Some(_), Some(_)) => {
            invalid.add("lens", "A list takes a `tab` or a `lens`, not both.");
        }
        (None, Some(lens)) => {
            let lenses = offered::names("lenses", lenses);
            invalid.add("lens", format!("These records have no lens `{lens}`.{lenses}"));
        }
        (Some(tab), None) if tabs.iter().any(|offered| offered.name == tab) => query.tab = Some(tab),
        (Some(tab), None) => {
            let tabs = offered::names("tabs", tabs.iter().map(|tab| &tab.name));
            invalid.add("tab", format!("These records' list has no tab `{tab}`.{tabs}"));
        }
        (None, None) => {}
    }
    if let Some(group) = request.group {
        let level = crate::table::sort::parse_levels(&group).into_iter().next();
        match level.filter(|level| schema.groups.iter().any(|offered| offered.name == level.name)) {
            Some(level) => query.group = Some(level),
            None => {
                let groups = offered::names("groups", schema.groups.iter().map(|group| &group.name));
                invalid.add("group", format!("These records can't be grouped by `{group}`.{groups}"));
            }
        }
    }
    if let Some(search) = request
        .search
        .map(|search| asked_text(&search))
        .filter(|search| !search.is_empty())
    {
        if schema.is_searchable {
            query.search = Some(search);
        } else {
            invalid.add("search", "These records can't be searched.");
        }
    }
    let empty = Map::new();
    let filters = schema
        .filters
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    for (name, value) in request.filters {
        if !filters.contains_key(&name) {
            let filters = offered::names("filters", filters.keys());
            invalid.add(
                format!("filters.{name}"),
                format!("`{name}` isn't a filter of these records.{filters}"),
            );
            continue;
        }
        if is_blank(&value) {
            continue;
        }
        match FilterValue::from_json(&value).filter(|_| FilterValue::holds_json(&value)) {
            Some(value) => {
                query.filters.insert(name, value);
            }
            None => refuse_value(&mut invalid, schema, &name),
        }
    }
    if let Some(sort) = request.sort {
        let levels = crate::table::sort::parse_levels(&sort);
        for level in &levels {
            if !schema.sorts.contains(&level.name.as_str()) {
                let sorts = offered::names("sorts", &schema.sorts);
                invalid.add(
                    "sort",
                    format!("These records can't be sorted by `{}`.{sorts}", level.name),
                );
            }
        }
        query.sort = levels;
    }
    query.per_page = request
        .per_page
        .filter(|&size| size > 0)
        .map(|size| size.min(MAX_PER_PAGE));
    (query, invalid)
}

/// Whether a filter's value filters by nothing, which a page reads as no filter.
pub(super) fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(values) => values.is_empty(),
        _ => false,
    }
}

pub(super) fn refuse_value(invalid: &mut InvalidInput, schema: &ExposedSchema, name: &str) {
    let values = offered::values(&schema.filters["properties"][name]);
    invalid.add(
        format!("filters.{name}"),
        format!("The filter `{name}` doesn't take this value.{values}"),
    );
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::table::PaginationMode;

    fn schema() -> ExposedSchema {
        ExposedSchema {
            fields: Vec::new(),
            columns: vec!["title"],
            filters: json!({
                "type": "object",
                "properties": { "stage": { "oneOf": [{ "const": "draft" }] }, "author": { "type": "integer" } },
            }),
            sorts: vec!["title", "published_at"],
            groups: Vec::new(),
            is_searchable: true,
            search_columns: vec!["title"],
            create: json!({}),
            create_requires: Vec::new(),
            update: json!({}),
            actions: Vec::new(),
            page_sizes: vec![10, 25, 50, 100],
            default_page_size: 10,
            pagination: PaginationMode::Default,
            count_limit: None,
        }
    }

    #[test]
    fn a_client_s_query_names_what_the_list_offers_or_hears_what_it_doesn_t() {
        let request = ListQuery {
            search: Some("rust".into()),
            filters: Map::from_iter([("stage".to_owned(), json!("draft")), ("author".to_owned(), json!(" "))]),
            sort: Some("-published_at,title".into()),
            per_page: Some(7),
            ..ListQuery::default()
        };
        let (query, invalid) = table_query(&schema(), &[], &[], request);
        assert!(invalid.is_empty());
        assert_eq!(query.search.as_deref(), Some("rust"));
        assert_eq!(query.filters["stage"], FilterValue::One("draft".into()));
        assert_eq!(query.filters.len(), 1);
        assert_eq!(query.sort.len(), 2);
        assert_eq!(query.per_page, Some(7));

        let request = ListQuery {
            filters: Map::from_iter([("fee".to_owned(), json!(100)), ("stage".to_owned(), json!([[1]]))]),
            sort: Some("fee".into()),
            ..ListQuery::default()
        };
        let (_, invalid) = table_query(&schema(), &[], &[], request);
        assert_eq!(
            invalid.errors()["filters.fee"],
            ["`fee` isn't a filter of these records. The filters are `stage`, `author`."]
        );
        assert_eq!(
            invalid.errors()["filters.stage"],
            ["The filter `stage` doesn't take this value. The values are `draft`."]
        );
        assert_eq!(
            invalid.errors()["sort"],
            ["These records can't be sorted by `fee`. The sorts are `title`, `published_at`."]
        );
    }

    #[test]
    fn a_list_takes_a_tab_or_a_lens() {
        for (tab, lens, refused) in [
            (Some("archive"), None, "tab"),
            (None, Some("archive"), "lens"),
            (Some("archive"), Some("archive"), "lens"),
        ] {
            let request = ListQuery {
                tab: tab.map(str::to_owned),
                lens: lens.map(str::to_owned),
                ..ListQuery::default()
            };
            let (_, invalid) = table_query(&schema(), &[], &["trending"], request);
            assert_eq!(invalid.errors().keys().collect::<Vec<_>>(), [refused]);
        }
    }
}
