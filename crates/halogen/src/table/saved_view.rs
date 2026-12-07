//! What a saved view keeps of a list, and how the list takes it back: the query string that its URL
//! holds and the layout of its columns, each through the table's whitelist as the table stands, so
//! that a view naming a column, a filter, a sort, a group or a tab that the table no longer has
//! applies without it.

use std::collections::BTreeSet;

use super::{FilterValue, TAB, Table, sort_param};
use crate::resource::TableQuery;
use crate::schema::{self, props::TableLayout};

/// The narrowest and widest that a view may make a column, in pixels, as the column manager allows.
const MIN_COLUMN_WIDTH: u32 = 48;
const MAX_COLUMN_WIDTH: u32 = 960;

impl<M> Table<M> {
    /// Offers no Views menu on the list, though the panel keeps saved views
    /// ([`Panel::saved_views`](crate::Panel::saved_views)): a list whose state nobody returns to, or
    /// whose searches name people, such as the readers' emails.
    pub fn without_saved_views(mut self) -> Self {
        self.without_saved_views = true;
        self
    }
}

/// The query string of `query`, a query that went through `table`'s whitelist, as a saved view
/// keeps it and the list's URL takes it, without the page. `raw` is the query string it was read
/// from, which tells what the view chose and the whitelist can't: an empty `group=` turns the
/// table's default group off, and a view that sets its filters keeps the table's defaults off
/// with an empty `filter[]`, even when none of its filters is left.
pub(crate) fn view_query(raw: &str, query: &TableQuery, table: &schema::Table) -> String {
    let mut pairs = form_urlencoded::Serializer::new(String::new());
    if let Some(search) = &query.search {
        pairs.append_pair("search", search);
    }
    for (column, search) in &query.search_columns {
        pairs.append_pair(&format!("search_columns[{column}]"), search);
    }
    if !query.sort.is_empty() {
        pairs.append_pair("sort", &sort_param(&query.sort));
    }
    let raw_keys: Vec<(String, String)> = form_urlencoded::parse(raw.as_bytes()).into_owned().collect();
    match &query.group {
        Some(group) => {
            pairs.append_pair("group", &sort_param(std::slice::from_ref(group)));
        }
        None if raw_keys
            .iter()
            .any(|(key, value)| key == "group" && value.trim().is_empty()) =>
        {
            pairs.append_pair("group", "");
        }
        None => {}
    }
    if let Some(per_page) = query.per_page {
        pairs.append_pair("per_page", &per_page.to_string());
    }
    let tab = query.filters.get(TAB).and_then(FilterValue::as_str);
    if let Some(tab) = tab.filter(|name| table.tabs.iter().any(|tab| tab.name == *name)) {
        pairs.append_pair(TAB, tab);
    }
    let filters: Vec<(String, String)> = query
        .filters
        .iter()
        .filter(|(name, _)| *name != TAB)
        .flat_map(|(name, value)| value.query_pairs(&format!("filter[{name}]")))
        .collect();
    let sets_filters = raw_keys
        .iter()
        .any(|(key, _)| key.starts_with("filter[") && key != "filter[tab]");
    if filters.is_empty() && sets_filters {
        pairs.append_pair("filter[]", "");
    }
    for (key, value) in &filters {
        pairs.append_pair(key, value);
    }
    pairs.finish()
}

/// `layout` with only what `table` lets a viewer lay out: the visibility of its toggleable columns,
/// the order, the pins and the widths of its columns, each named once, at widths the column
/// manager allows.
pub(crate) fn view_layout(layout: TableLayout, table: &schema::Table) -> TableLayout {
    let column = |name: &str| table.columns.iter().find(|column| column.name == name);
    let known = |names: Vec<String>| {
        let mut seen = BTreeSet::new();
        names
            .into_iter()
            .filter(|name| column(name).is_some() && seen.insert(name.clone()))
            .collect()
    };
    TableLayout {
        column_visibility: layout
            .column_visibility
            .into_iter()
            .filter(|(name, _)| column(name).is_some_and(|column| column.toggleable))
            .collect(),
        column_order: known(layout.column_order),
        pinned: known(layout.pinned),
        column_sizing: layout
            .column_sizing
            .into_iter()
            .filter(|(name, _)| column(name).is_some())
            .map(|(name, width)| (name, width.clamp(MIN_COLUMN_WIDTH, MAX_COLUMN_WIDTH)))
            .collect(),
        density: layout.density,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::schema::TableDensity;

    fn table() -> schema::Table {
        let column = |name: &str, toggleable: bool| schema::Column {
            name: name.into(),
            toggleable,
            ..schema::Column::default()
        };
        let tab = |name: &str| schema::TableTab {
            name: name.into(),
            ..schema::TableTab::default()
        };
        schema::Table {
            columns: vec![column("title", false), column("slug", true)],
            tabs: vec![tab("all"), tab("spam")],
            ..schema::Table::default()
        }
    }

    fn query(raw: &str) -> TableQuery {
        TableQuery::parse(raw)
    }

    #[test]
    fn a_query_writes_back_as_the_list_reads_it_without_its_page() {
        let raw =
            "search=rust&sort=-title&group=stage&per_page=50&tab=spam&filter[status][]=draft&filter[mine]=1&page=3";
        let written = view_query(raw, &query(raw), &table());
        assert_eq!(
            written,
            "search=rust&sort=-title&group=stage&per_page=50&tab=spam&filter%5Bmine%5D=1&filter%5Bstatus%5D%5B%5D=draft"
        );
        assert_eq!(
            TableQuery::parse(&written),
            TableQuery {
                page: None,
                ..query(raw)
            }
        );
    }

    #[test]
    fn what_the_whitelist_dropped_stays_dropped_and_what_the_view_chose_stays_chosen() {
        let raw = "tab=gone&group=&filter[gone]=1";
        let mut whitelisted = query(raw);
        whitelisted.filters.remove("gone");
        assert_eq!(view_query(raw, &whitelisted, &table()), "group=&filter%5B%5D=");
        assert_eq!(view_query("", &query(""), &table()), "");
    }

    #[test]
    fn a_layout_keeps_only_the_tables_columns() {
        let layout = TableLayout {
            column_visibility: BTreeMap::from([("title".into(), false), ("slug".into(), false), ("gone".into(), true)]),
            column_order: vec!["slug".into(), "gone".into(), "slug".into(), "title".into()],
            pinned: vec!["gone".into(), "title".into()],
            column_sizing: BTreeMap::from([("title".into(), 4000), ("slug".into(), 10), ("gone".into(), 100)]),
            density: TableDensity::Comfortable,
        };
        assert_eq!(
            view_layout(layout, &table()),
            TableLayout {
                column_visibility: BTreeMap::from([("slug".into(), false)]),
                column_order: vec!["slug".into(), "title".into()],
                pinned: vec!["title".into()],
                column_sizing: BTreeMap::from([("title".into(), MAX_COLUMN_WIDTH), ("slug".into(), MIN_COLUMN_WIDTH)]),
                density: TableDensity::Comfortable,
            }
        );
    }
}
