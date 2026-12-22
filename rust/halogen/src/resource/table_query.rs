use std::collections::BTreeMap;

use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::relation_manager::scoped_query;
use crate::schema::props::{CalendarView, ListLayout, SortLevel};
use crate::table::{FilterValue, MAX_FILTER_VALUES, read_filter_key};

/// A table's search, sort, group, filters, tab and page, read from a query string such as
/// `?search=ann&sort=-name,email&group=role&filter[verified]=1&filter[status][]=draft&tab=mine&page=2`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableQuery {
    /// The search, `?search=..`.
    pub search: Option<String>,
    /// The searches of the columns searched on their own, by column name,
    /// `?search_columns[email]=..`.
    pub search_columns: BTreeMap<String, String>,
    /// The levels of the sort, in turn, `?sort=-published_at,title`: at most
    /// [`MAX_SORT_LEVELS`](crate::table::MAX_SORT_LEVELS), each a column, or `-column` from the
    /// highest value down.
    pub sort: Vec<SortLevel>,
    /// The group that keeps the records together before the sort, `?group=stage`, or
    /// `?group=-stage` for the groups from the highest value down.
    pub group: Option<SortLevel>,
    /// The page that the query string asks for, `?page=..`.
    pub page: Option<u64>,
    /// The page of a cursor-paginated table, `?cursor=..`, which the table reads from here rather
    /// than from the request, so that a relation manager's `posts[cursor]` pages its own table.
    pub cursor: Option<String>,
    /// The page size that the query string asks for, `?per_page=..`.
    pub per_page: Option<u64>,
    /// The total of records that the list counted before, `?total=..`, which a visit to another of
    /// its pages carries so that the list doesn't count them again. Only the pager shows it.
    #[serde(skip)]
    pub total: Option<u64>,
    /// The filters' values, by filter name: one for `filter[name]`, and a list for a repeated
    /// `filter[name][]`, or fields for `filter[name][key]`, of at most
    /// [`MAX_FILTER_VALUES`](crate::table::MAX_FILTER_VALUES) values.
    pub filters: BTreeMap<String, FilterValue>,
    /// The open [`Tab`](crate::table::Tab), `?tab=..`.
    pub tab: Option<String>,
    /// The content locale that the table's translatable columns show: the page's `?locale=..`, which
    /// every table and infolist of the page shares, as [`apply_defaults`](Self::apply_defaults) reads
    /// it for a table with translatable columns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The layout in place of the rows, `?layout=board` or `?layout=calendar`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ListLayout>,
    /// How many records each column of a board shows, by its value, `?limits[draft]=50`, with the
    /// empty key for the records without a value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub limits: BTreeMap<String, u64>,
    /// What a calendar shows, `?calendar=week`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<CalendarView>,
    /// The date that a calendar shows, `?date=2026-12-24`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

impl TableQuery {
    /// Reads a table's query from a query string without its `?`, ignoring empty values and unknown keys.
    pub fn parse(query: &str) -> Self {
        let mut table = Self::default();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match &*key {
                "search" => table.search = Some(value.to_owned()),
                "sort" => table.sort = crate::table::sort::parse_levels(value),
                "group" => table.group = Some(crate::table::sort::parse_level(value)),
                "page" => table.page = value.parse().ok(),
                "cursor" => table.cursor = Some(value.to_owned()),
                "per_page" => table.per_page = value.parse().ok(),
                "total" => table.total = value.parse().ok(),
                "tab" => table.tab = Some(value.to_owned()),
                "layout" => {
                    table.layout = match value {
                        "board" => Some(ListLayout::Board),
                        "calendar" => Some(ListLayout::Calendar),
                        _ => None,
                    }
                }
                "calendar" => {
                    table.calendar = match value {
                        "month" => Some(CalendarView::Month),
                        "week" => Some(CalendarView::Week),
                        "day" => Some(CalendarView::Day),
                        "agenda" => Some(CalendarView::Agenda),
                        _ => None,
                    }
                }
                "date" => table.date = value.parse::<Date>().ok().map(|date| date.to_string()),
                key => {
                    if let Some(name) = key.strip_prefix("limits[").and_then(|name| name.strip_suffix(']')) {
                        if let Ok(limit) = value.parse()
                            && limit > 0
                            && table.limits.len() < MAX_FILTER_VALUES
                        {
                            table.limits.insert(name.to_owned(), limit);
                        }
                        continue;
                    }
                    if let Some(name) = key
                        .strip_prefix("search_columns[")
                        .and_then(|name| name.strip_suffix(']'))
                    {
                        if table.search_columns.len() < MAX_FILTER_VALUES || table.search_columns.contains_key(name) {
                            table.search_columns.insert(name.to_owned(), value.to_owned());
                        }
                        continue;
                    }
                    if let Some(brackets) = key.strip_prefix("filter") {
                        read_filter_key(&mut table.filters, brackets, value);
                    }
                }
            }
        }
        table
    }

    /// The query of the table under `namespace` in `query`, such as a relation manager's
    /// `?posts[search]=ann&posts[page]=2&posts[filter][status][]=draft` under `posts`, which keeps
    /// the state of several tables on one page apart.
    pub fn parse_in(query: &str, namespace: &str) -> Self {
        Self::parse(&scoped_query(query, namespace))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_table_query_string() {
        let query = TableQuery::parse(
            "search=ann&sort=-name,email&group=-role&search_columns%5Bemail%5D=ann%40&page=2&per_page=&filter%5Bverified%5D=1&x=y",
        );
        assert_eq!(query.search.as_deref(), Some("ann"));
        assert_eq!(crate::table::sort_param(&query.sort), "-name,email");
        assert_eq!(
            query.group.as_ref().map(crate::table::level_param).as_deref(),
            Some("-role")
        );
        assert_eq!(query.search_columns["email"], "ann@");
        assert_eq!(query.page, Some(2));
        assert_eq!(query.per_page, None);
        assert_eq!(query.filters.get("verified"), Some(&"1".into()));
        assert_eq!(query.tab, None);
    }

    #[test]
    fn the_tab_is_its_own_key_and_filter_tab_a_filter() {
        let query = TableQuery::parse("tab=pending&filter%5Btab%5D=1");
        assert_eq!(query.tab.as_deref(), Some("pending"));
        assert_eq!(query.filters["tab"], "1".into());
        assert_eq!(
            serde_json::to_value(&query).unwrap()["tab"],
            serde_json::json!("pending")
        );
        assert_eq!(
            serde_json::to_value(TableQuery::default()).unwrap()["tab"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn a_board_reads_how_many_records_each_column_shows() {
        let query = TableQuery::parse("layout=board&limits%5Bdraft%5D=50&limits%5B%5D=30&limits[ready]=x");
        assert_eq!(query.layout, Some(ListLayout::Board));
        assert_eq!(
            query.limits,
            BTreeMap::from([("draft".into(), 50), (String::new(), 30)])
        );
        assert_eq!(TableQuery::parse("layout=wall").layout, None);
    }

    #[test]
    fn a_calendar_reads_its_view_and_its_date() {
        let query = TableQuery::parse("layout=calendar&calendar=week&date=2026-12-24");
        assert_eq!(query.layout, Some(ListLayout::Calendar));
        assert_eq!(query.calendar, Some(CalendarView::Week));
        assert_eq!(query.date.as_deref(), Some("2026-12-24"));
        let unknown = TableQuery::parse("calendar=year&date=someday");
        assert_eq!((unknown.calendar, unknown.date), (None, None));
    }

    #[test]
    fn a_repeated_filter_key_holds_a_list() {
        let query = TableQuery::parse(
            "filter%5Bstatus%5D%5B%5D=draft&filter[status][]=&filter[status][]=published&filter[mine]=1&filter[x]=1&filter[x][]=2",
        );
        assert_eq!(query.filters["status"], ["draft", "published"].into());
        assert_eq!(query.filters["mine"], "1".into());
        assert_eq!(query.filters["x"], ["2"].into());

        let many = "filter[id][]=1&".repeat(crate::table::MAX_FILTER_VALUES + 5);
        assert_eq!(
            TableQuery::parse(&many).filters["id"].values().len(),
            crate::table::MAX_FILTER_VALUES
        );
    }
}
