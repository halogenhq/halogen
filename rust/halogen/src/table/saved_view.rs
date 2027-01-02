// Each part goes through the table's whitelist as it stands, so that a view naming a column that the table no longer
// has applies without it.

use std::collections::BTreeSet;

use super::{Table, planner, sort_param};
use crate::resource::TableQuery;
use crate::schema;
use crate::schema::props::{CalendarView, ListLayout, PlannerView, TableLayout};

const MIN_COLUMN_WIDTH: u32 = 48;
const MAX_COLUMN_WIDTH: u32 = 960;

impl<M> Table<M> {
    /// Offers no Views menu on the list, though the panel keeps saved views
    /// ([`Panel::saved_views`](crate::Panel::saved_views)): a list whose state nobody returns to, or
    /// whose searches name people, such as the readers' emails.
    pub fn without_saved_views(mut self) -> Self {
        self.spec.without_saved_views = true;
        self
    }
}

// The raw query string tells what the whitelist can't: an empty `group=` turns the default group off, and an empty
// `filter[]` the default filters.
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
    match query.layout {
        Some(ListLayout::Board) => {
            pairs.append_pair("layout", "board");
        }
        Some(ListLayout::Calendar) => {
            pairs.append_pair("layout", "calendar");
            let default = table.calendar.as_ref().and_then(|calendar| calendar.default_view);
            if let Some(view) = query.calendar.filter(|view| *view != default.unwrap_or_default()) {
                pairs.append_pair("calendar", view_name(view));
            }
        }
        Some(ListLayout::Planner) => {
            pairs.append_pair("layout", "planner");
            let default = table.planner.as_ref().map(planner::default_view);
            if let Some(view) = query.planner.filter(|view| Some(*view) != default) {
                pairs.append_pair("planner", planner_view_name(view));
            }
        }
        None => {}
    }
    if let Some(per_page) = query.per_page {
        pairs.append_pair("per_page", &per_page.to_string());
    }
    if let Some(tab) = query
        .tab
        .as_deref()
        .filter(|name| table.tabs.iter().any(|tab| tab.name == *name))
    {
        pairs.append_pair("tab", tab);
    }
    let asked = raw_keys
        .iter()
        .find(|(key, _)| key == "locale")
        .map(|(_, value)| value.trim());
    let offered = table.locales.iter().flat_map(|locales| &locales.available);
    if let Some(locale) = asked.and_then(|asked| {
        offered
            .into_iter()
            .find(|locale| locale.code.eq_ignore_ascii_case(asked))
    }) {
        pairs.append_pair("locale", &locale.code);
    }
    let filters: Vec<(String, String)> = query
        .filters
        .iter()
        .flat_map(|(name, value)| value.query_pairs(&format!("filter[{name}]")))
        .collect();
    let sets_filters = raw_keys.iter().any(|(key, _)| key.starts_with("filter["));
    if filters.is_empty() && sets_filters {
        pairs.append_pair("filter[]", "");
    }
    for (key, value) in &filters {
        pairs.append_pair(key, value);
    }
    pairs.finish()
}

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

fn view_name(view: CalendarView) -> &'static str {
    match view {
        CalendarView::Month => "month",
        CalendarView::Week => "week",
        CalendarView::Day => "day",
        CalendarView::Agenda => "agenda",
    }
}

fn planner_view_name(view: PlannerView) -> &'static str {
    match view {
        PlannerView::Day => "day",
        PlannerView::Week => "week",
        PlannerView::Month => "month",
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
    fn a_planner_writes_the_view_that_isnt_its_default() {
        let planned = schema::Table {
            planner: Some(schema::Planner::default()),
            ..table()
        };
        for (raw, kept) in [
            ("layout=planner&planner=day&date=2027-01-04", "layout=planner"),
            ("layout=planner&planner=week", "layout=planner&planner=week"),
        ] {
            assert_eq!(view_query(raw, &query(raw), &planned), kept, "{raw}");
        }
    }

    #[test]
    fn a_view_keeps_the_content_locale_that_the_list_was_asked_for() {
        let translated = schema::Table {
            locales: Some(schema::FormLocales {
                available: ["en", "vi"]
                    .map(|code| schema::ContentLocale {
                        code: code.into(),
                        label: code.into(),
                    })
                    .to_vec(),
                active: "en".into(),
            }),
            ..table()
        };
        for (raw, kept) in [("locale=VI", "locale=vi"), ("locale=fr", ""), ("", "")] {
            assert_eq!(view_query(raw, &query(raw), &translated), kept, "{raw}");
        }
        assert_eq!(view_query("locale=vi", &query("locale=vi"), &table()), "");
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
