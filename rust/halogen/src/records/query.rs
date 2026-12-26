use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::{ExposedSchema, MAX_PER_PAGE};
use crate::resource::TableQuery;
use crate::table::FilterValue;

/// What [`UserRecords::list`](super::UserRecords::list) reads: what the list of the resource offers, as
/// its [`schema`](super::UserRecords::schema) describes it. Anything else is an
/// [`Invalid`](super::ResourceError::Invalid) query.
#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    /// A tab of the list, by name.
    pub tab: Option<String>,
    /// A lens of the resource, by name, whose list takes the place of the resource's, so that it goes without a tab.
    pub lens: Option<String>,
    /// Words that each record matches.
    pub search: Option<String>,
    /// The filters' values, by name.
    pub filters: Map<String, Value>,
    /// The columns to sort by, with a comma between two and a `-` before one in descending order.
    pub sort: Option<String>,
    /// The group to list the records in, with a `-` before it in descending order.
    pub group: Option<String>,
    /// Whether to read the columns' summaries too.
    pub summaries: bool,
    /// The size of the page, of those that the list offers, up to [`MAX_PER_PAGE`].
    pub per_page: Option<u64>,
    /// The [`next`](super::RecordList::next) of the page before this one, which every field but
    /// `summaries` leaves alone.
    pub cursor: Option<String>,
}

// Unlike the panel's list, which drops what it doesn't offer, a client hears what it asked for wrong.
pub(super) fn table_query(
    schema: &ExposedSchema,
    table: &crate::schema::Table,
    request: ListQuery,
) -> laravel::Result<TableQuery> {
    let mut invalid = InvalidInput::new();
    let mut query = TableQuery::default();
    match (request.tab, request.lens) {
        (Some(_), Some(_)) => {
            invalid.add("lens", "A list takes a `tab` or a `lens`, not both.");
        }
        (None, Some(lens)) => {
            invalid.add("lens", format!("These records have no lens `{lens}`."));
        }
        (Some(tab), None) if table.tabs.iter().any(|offered| offered.name == tab) => query.tab = Some(tab),
        (Some(tab), None) => {
            invalid.add("tab", format!("These records' list has no tab `{tab}`."));
        }
        (None, None) => {}
    }
    if let Some(group) = request.group {
        let level = crate::table::sort::parse_levels(&group).into_iter().next();
        match level.filter(|level| schema.groups.iter().any(|offered| offered.name == level.name)) {
            Some(level) => query.group = Some(level),
            None => {
                invalid.add("group", format!("These records can't be grouped by `{group}`."));
            }
        }
    }
    if let Some(search) = request.search.filter(|search| !search.trim().is_empty()) {
        if schema.is_searchable {
            query.search = Some(search);
        } else {
            invalid.add("search", "These records can't be searched.");
        }
    }
    let offered = schema.filters.get("properties").and_then(Value::as_object);
    for (name, value) in request.filters {
        if !offered.is_some_and(|offered| offered.contains_key(&name)) {
            invalid.add(
                format!("filters.{name}"),
                format!("`{name}` isn't a filter of these records."),
            );
            continue;
        }
        if let Some(value) = FilterValue::from_json(&value) {
            query.filters.insert(name, value);
        }
    }
    if let Some(sort) = request.sort {
        let levels = crate::table::sort::parse_levels(&sort);
        for level in &levels {
            if !schema.sorts.contains(&level.name.as_str()) {
                invalid.add("sort", format!("These records can't be sorted by `{}`.", level.name));
            }
        }
        query.sort = levels;
    }
    query.per_page = Some(page_size(schema, request.per_page));
    if invalid.is_empty() {
        Ok(query)
    } else {
        Err(invalid.into())
    }
}

/// The page size that a list offers for `requested`: the largest of its sizes up to it, or else its smallest.
pub(crate) fn page_size(schema: &ExposedSchema, requested: Option<u64>) -> u64 {
    let wanted = requested.unwrap_or(schema.default_page_size).clamp(1, MAX_PER_PAGE);
    schema
        .page_sizes
        .iter()
        .copied()
        .filter(|&size| size <= wanted)
        .max()
        .or_else(|| schema.page_sizes.iter().copied().min())
        .unwrap_or(wanted)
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
            filters: json!({ "type": "object", "properties": { "stage": { "type": "string" } } }),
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
            filters: Map::from_iter([("stage".to_owned(), json!("draft"))]),
            sort: Some("-published_at,title".into()),
            per_page: Some(25),
            ..ListQuery::default()
        };
        let query = table_query(&schema(), &crate::schema::Table::default(), request).unwrap();
        assert_eq!(query.search.as_deref(), Some("rust"));
        assert_eq!(query.filters["stage"], FilterValue::One("draft".into()));
        assert_eq!(query.sort.len(), 2);
        assert_eq!(query.per_page, Some(25));

        let request = ListQuery {
            filters: Map::from_iter([("fee".to_owned(), json!(100))]),
            sort: Some("fee".into()),
            ..ListQuery::default()
        };
        let error = table_query(&schema(), &crate::schema::Table::default(), request).unwrap_err();
        let invalid = error.downcast_ref::<InvalidInput>().unwrap();
        assert_eq!(
            invalid.errors()["filters.fee"],
            ["`fee` isn't a filter of these records."]
        );
        assert_eq!(invalid.errors()["sort"], ["These records can't be sorted by `fee`."]);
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
            let error = table_query(&schema(), &crate::schema::Table::default(), request).unwrap_err();
            let invalid = error.downcast_ref::<InvalidInput>().unwrap();
            assert_eq!(invalid.errors().keys().collect::<Vec<_>>(), [refused]);
        }
    }

    #[test]
    fn a_page_holds_fifty_records_at_most_in_a_size_that_the_list_offers() {
        assert_eq!(page_size(&schema(), None), 10);
        assert_eq!(page_size(&schema(), Some(30)), 25);
        assert_eq!(page_size(&schema(), Some(100)), 50);
        assert_eq!(page_size(&schema(), Some(1)), 10);
    }
}
