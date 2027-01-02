use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::props::OptionLabels;
use crate::{
    ActionItem, Alignment, CardRole, Color, ColumnGroup, ColumnLayout, Component, ContainerSize, EmptyStateComponent,
    Filter, FiltersFormComponent, FiltersLayout, FormLocales, Icon, Infolist, RecordClick, Responsive,
    VerticalAlignment, Width, components,
};

/// The list page of a resource.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Table {
    /// The columns, in order.
    pub columns: Vec<Column>,
    /// The filters, read from `filter[name]=value`.
    pub filters: Vec<Filter>,
    /// The actions on each row.
    pub record_actions: Vec<ActionItem>,
    /// The actions on the selected rows, above the table.
    pub toolbar_actions: Vec<ActionItem>,
    /// The actions in the table's header, such as create.
    pub header_actions: Vec<ActionItem>,
    /// Refreshes the records as they change.
    pub live: Option<Live>,
    /// The content locales of a table with translatable columns, which a switcher above it offers.
    /// The query's `locale` names the one that the columns show.
    pub locales: Option<FormLocales>,
    /// The sort of a list whose query asks for none.
    pub default_sort: Option<DefaultSort>,
    /// The levels of the default sort after `defaultSort`, which order the records that it orders
    /// alike, in turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_sort_then: Vec<DefaultSort>,
    /// Whether the create page offers "Create and add another".
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub create_another: bool,
    /// Whether the table can be searched: it has a column to search in. Otherwise the page shows no
    /// search input.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub searchable: bool,
    /// The labels that the search input's default placeholder names, in order, when they aren't
    /// those of the columns marked `searchable`: the table also searches model columns that no
    /// column shows, or, empty, it searches through a method of the resource's.
    pub search_labels: Option<Vec<String>>,
    /// The search input's placeholder, in the place of the default that names the searched columns.
    pub search_placeholder: Option<String>,
    /// How long the search input waits after the last keystroke before it searches, in
    /// milliseconds: 500 without one.
    pub search_debounce: Option<u64>,
    /// Whether the search input searches only as it loses the focus or the user presses Enter,
    /// rather than as the user types.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub search_on_blur: bool,
    /// How the search matches the searchable columns, which stays on the server.
    #[serde(skip)]
    pub search_mode: SearchMode,
    /// The groups that the user may group the records by, `group=name`, each of which keeps its
    /// records together under a row of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<TableGroup>,
    /// The group of a list whose query names none.
    pub default_group: Option<DefaultSort>,
    /// The tab that is open until the user opens another, rather than the first.
    pub default_tab: Option<String>,
    /// The import that writes the list's records from a CSV file, which the built-in `import` action
    /// opens wherever the resource places it. Absent for a user who may not import, and where the
    /// resource doesn't place the action.
    pub importer: Option<Importer>,
    /// The export of the list's records, or of the selected ones, which the built-in `export`
    /// action's dialog chooses the columns and the kind of file of. Absent for a user who may not
    /// export, and where the resource doesn't place the action.
    pub exporter: Option<Exporter>,
    /// The page sizes that the per-page selector offers, the only ones a request may ask for.
    #[serde(default)]
    pub pagination_page_options: Vec<u64>,
    /// The page size of a request that asks for none, or for one that isn't offered.
    #[serde(default)]
    pub default_pagination_page_option: u64,
    /// The most records that a bulk action runs on during the request. The list offers to select every
    /// matching record only when one of its bulk actions runs on that many.
    #[serde(default)]
    pub max_selectable_records: u64,
    /// Whether the list leaves out the offer to select every matching record.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub select_current_page_only: bool,
    /// Whether the per-page selector offers "All", the page size of `maxSelectableRecords`, which
    /// `paginationPageOptions` then holds.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub all_pagination_page_option: bool,
    /// Whether the list shows its records on one page, of up to `maxSelectableRecords`, with no
    /// page sizes, and previous and next only when more records match.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_pagination: bool,
    /// Whether the pages' links lead to the first and the last page as well.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub extreme_pagination_links: bool,
    /// The most records that the list counts: past it, the total reads as this many and more, and
    /// the list has no last page.
    pub count_limit: Option<u64>,
    /// Whether the list pages by cursor and loads the next page as its end scrolls into view, the
    /// records of each joining those above them.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub infinite_scroll: bool,
    /// Whether the browser sorts and searches the records, which the list receives all at once, up
    /// to `maxSelectableRecords`, while its filters and tabs still ask the server. The browser sums
    /// up the records that its search leaves: all of them when the list holds every match, else its
    /// own.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub client_side: bool,
    /// Whether the rows can be selected without a bulk action that allows them, for the record
    /// actions that read the selection.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub selectable: bool,
    /// Whether the browser forgets the list's search, filters, sort and page once the user leaves
    /// it, rather than returning to them.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_query_persistence: bool,
    /// Whether the list loads its records after its page, which paints the table's frame and
    /// placeholders of its rows at once, for a table whose query is slow.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub lazy_loaded: bool,
    /// Whether the list offers no Views menu, though the panel keeps saved views. It stays on the
    /// server, whose `savedViews` prop is `null`.
    #[serde(skip)]
    pub without_saved_views: bool,
    /// How dense the rows are until the viewer chooses, compact without one.
    pub density: Option<TableDensity>,
    /// The tabs above the list, each of which keeps the records it matches. The `tab` query string
    /// names the open one, and the first is open without it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<TableTab>,
    /// Where the filters show: behind a Filters button that counts the active ones and opens a
    /// popover, a bottom sheet on a phone, unless the table sets another layout.
    #[serde(default)]
    pub filters_layout: FiltersLayout,
    /// How many columns of equal width the filters take at each size of their container, each with
    /// its label above its control. Unless the table sets them, as many of four columns as keep 14rem
    /// each: one in a popover, a sheet or an aside, and up to four above a wide table.
    pub filters_form_columns: Responsive<u8>,
    /// Whether the filters wait for an Apply button rather than filtering the list as each changes.
    /// Without it, the filters of a popover, a modal and a sheet wait, and those beside the list
    /// don't.
    pub defer_filters: Option<bool>,
    /// How wide the filters' popover or modal is at most, set on every table: unless the table sets a
    /// width, `sm` for a popover and `lg` for a modal. The filters' columns follow the width it
    /// leaves them.
    pub filters_form_width: Option<Width>,
    /// How tall the filters' popover or modal grows before it scrolls, a CSS length such as `32rem`.
    pub filters_form_max_height: Option<String>,
    /// How the filters form lays the filters out in grids and sections, by name. The filters that
    /// no part names follow them, in the form's own columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters_form_schema: Vec<FiltersFormComponent>,
    /// What the list says when it has no records at all, rather than none that match.
    pub empty_state_heading: Option<String>,
    /// The text under the empty state's heading.
    pub empty_state_description: Option<String>,
    /// The icon of the empty state.
    pub empty_state_icon: Option<Icon>,
    /// How often the list reloads its records, in milliseconds.
    pub polling_interval: Option<u64>,
    /// Whether the list offers its viewer to pause and resume the polling, which the browser keeps
    /// per user.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub polling_toggle: bool,
    /// Where the row actions show, after the other columns without one.
    pub record_actions_position: Option<RecordActionsPosition>,
    /// The heading above the table.
    pub heading: Option<String>,
    /// The text under the table's heading.
    pub description: Option<String>,
    /// Whether every other row is tinted, which helps the eye follow a wide row.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub striped: bool,
    /// Whether lines part the columns as they part the rows.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub column_borders: bool,
    /// Whether a phone shows the table's rows as rows of cells, which scroll sideways, rather than
    /// as cards of label and value pairs.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_stacked_on_mobile: bool,
    /// How each record lays its columns out as a card, rather than as a row of cells, on every
    /// screen. The table then has no header, and sorts through a select.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns_layout: Vec<ColumnLayout>,
    /// How many cards of the columns layout show side by side at each size of their container, one without it.
    pub content_grid: Option<Responsive<u8>>,
    /// The headings over groups of the columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub column_groups: Vec<ColumnGroup>,
    /// Whether the table is read-only for the user: it offers no actions, and the server refuses
    /// a run of one.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub read_only: bool,
    /// Whether the user may put the records in order, which the list sends to
    /// `POST {panel}/{resource}/reorderings` as `keys`, the route keys of every record in their new order, and
    /// `key`, that of the one that the user moved. In a `tree` it sends that one alone, as `key`, `parent`, null
    /// for the top, and `before`, the sibling that it goes before, null for the last place, beside the record's
    /// `version` when the page has it.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub reorderable: bool,
    /// Shows each record under its parent, a record of the same list, while the list is in its own order
    /// with no search, filter or tab, as `recordParents` then tells of the page.
    pub tree: Option<TableTree>,
    /// The board that the list offers beside its rows, which `?layout=board` shows.
    pub board: Option<Board>,
    /// The calendar that the list offers beside its rows, which `?layout=calendar` shows.
    pub calendar: Option<Calendar>,
    /// The planner that the list offers beside its rows, which `?layout=planner` shows.
    pub planner: Option<Planner>,
    /// The names of the list page's header actions that the empty state offers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub empty_state_actions: Vec<String>,
    /// A host's component in the place of the empty state.
    pub empty_state_component: Option<EmptyStateComponent>,
    /// What a click on a row does: it opens the row's URL without one.
    pub record_click: Option<RecordClick>,
    /// What an expanded row shows of its record, whose entries load as the row expands.
    pub expansion: Option<Infolist>,
    /// Whether expanding a row collapses the one expanded before.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub expand_single: bool,
}

/// An import of a list's records from a CSV file or an Excel workbook, whose dialog maps the file's
/// columns to the importer's. `GET {panel}/{resource}/imports/example` downloads a CSV file of its
/// columns' labels and examples.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Importer {
    /// The columns that the import writes, in the dialog's order.
    pub columns: Vec<ImportColumn>,
    /// The most rows that a file may hold.
    pub max_rows: u64,
    /// The rows above the header, such as a sheet's title, which the dialog skips as the import does
    /// before it reads the header's cells. Blank rows count for nothing.
    #[serde(default, skip_serializing_if = "components::is_zero")]
    pub header_offset: u64,
    /// The encoding of a CSV file that has no byte order mark and isn't UTF-8, by its name in the
    /// WHATWG Encoding Standard in small letters, such as `windows-1258`. Such a file is in
    /// `windows-1252` without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csv_encoding: Option<String>,
    /// The components of the options that the dialog asks for under the file's columns. The request
    /// sends their values as `options`, a JSON object as text, since its body holds the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<Component>>,
    /// The labels of the choices that the options' selects start with by their defaults.
    #[serde(default, skip_serializing_if = "OptionLabels::is_empty")]
    pub option_labels: OptionLabels,
}

/// An export of a list's records, whose dialog chooses its columns and its kind of file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exporter {
    /// The columns that the file may have, in its order.
    pub columns: Vec<ExportColumn>,
    /// The IDs of the kinds of file that the dialog offers, the first chosen until the user picks
    /// another: `csv` and `xlsx`, which the renderer names, and a host's or a plugin's own.
    pub formats: Vec<String>,
    /// The names of the kinds of file that the renderer doesn't name, by ID, as a plugin's
    /// `json-lines` is "JSON Lines".
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub format_labels: BTreeMap<String, String>,
    /// The components of the options that the dialog asks for under the columns and the kinds of file,
    /// whose values the request sends as `options`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<Component>>,
    /// The labels of the choices that the options' selects start with by their defaults.
    #[serde(default, skip_serializing_if = "OptionLabels::is_empty")]
    pub option_labels: OptionLabels,
}

/// A column that an export may write, which the dialog offers as a checkbox.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportColumn {
    /// The column's name, which the request's `columns` lists.
    pub name: String,
    /// The column's header in the file.
    pub label: String,
    /// Whether the dialog starts with the column checked.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub selected: bool,
}

/// A column that an import writes, which the dialog maps to a column of the file.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportColumn {
    /// The record attribute that the column writes, the key of the request's `mapping`.
    pub name: String,
    /// The column's label, which the dialog matches the file's headers with.
    pub label: String,
    /// Whether the import needs a column of the file for it.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub required_mapping: bool,
    /// More headers that the dialog maps to the column, beside its label and name, ignoring case.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guesses: Vec<String>,
    /// The value that the example CSV file shows for the column.
    pub example: Option<String>,
}

/// A tab above a list, which keeps the records that its filters match.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableTab {
    /// The tab's value in the `tab` query string.
    pub name: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    pub icon: Option<Icon>,
    /// Whether the tab shows how many records it keeps, which the list page's `tabCounts` holds.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub badge_count: bool,
    /// The color of the tab's badge, gray without one.
    pub badge_color: Option<Color>,
}

/// A group that a table's records may be grouped by: its records follow each other, in the group's
/// order, under a row that names their group.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableGroup {
    /// The group's value in the `group` query string.
    pub name: String,
    /// The group's text in the list's grouping control, as in "Stage".
    pub label: String,
    /// Whether each group's row collapses and expands its records.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub collapsible: bool,
    /// Whether each collapsible group starts collapsed.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub collapsed: bool,
    /// Whether the groups are days, whose titles are ISO 8601 dates that the renderer shows in the
    /// panel's locale.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub date: bool,
    /// Whether choosing the group orders the groups from the highest value down, as the days of a
    /// queue newest first.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub descending: bool,
}

/// How a table's search matches the searchable columns (D41).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SearchMode {
    /// Each word of the search is contained in one of the columns, as a `like` that no index can
    /// help finds it.
    #[default]
    Contains,
    /// As `Contains`, through the trigram indexes of PostgreSQL's `pg_trgm` on the text columns.
    Trigram,
    /// The search's words in the full-text index of the text columns, the most relevant records
    /// first.
    FullText,
    /// The keys that the model's search engine finds, of which the list shows those that it holds,
    /// up to the engine's limit: the totals are approximate.
    Engine,
}

impl SearchMode {
    /// Whether the search matches the text that the columns contain, as it does by default.
    pub fn is_contains(&self) -> bool {
        *self == Self::Contains
    }

    /// Whether a search orders the records that it finds by relevance while the list asks for no
    /// sort.
    pub fn orders_by_relevance(self) -> bool {
        self == Self::FullText
    }
}

/// A layout that groups a table's records into the columns of a board, by the value of a column. A
/// move of a card writes the column through `PATCH {panel}/{resource}/{key}/columns/{column}`, as a
/// select column's cell does, and the page's `boardColumns` counts the records of each column.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Board {
    /// The model's column that a move writes, whose value each record carries.
    pub column: String,
    /// The columns of a board by an enum, in order. A board by a relation has none: its columns are
    /// related records, which the page's `boardColumns` labels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<BoardColumn>,
}

/// A table whose records nest under one another, by a column that holds the key of each record's parent.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableTree {
    /// The most levels that a move may make, counted from 1 for the records without a parent. Records
    /// that are deeper already still show.
    pub max_depth: Option<u64>,
}

/// A column of a board: a value of the board's column.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BoardColumn {
    /// The value, as text.
    pub value: String,
    /// The value's label.
    pub label: String,
    /// The value's color.
    pub color: Option<Color>,
    /// The value's icon.
    pub icon: Option<Icon>,
}

/// A layout that shows a table's records on a calendar, from the moment that a column of theirs holds.
/// A record that the user moves writes its columns through
/// `PATCH {panel}/{resource}/{key}/columns/{start}`, with its new end beside the `value`, and one that
/// they resize through `PATCH {panel}/{resource}/{key}/columns/{end}`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Calendar {
    /// The model's column that holds when a record starts, whose value each record carries.
    pub start: String,
    /// The model's column that holds when a record ends, which may be null: the moment itself, or the
    /// last day for a column of dates.
    pub end: Option<String>,
    /// The model's column that names a record, in place of the resource's record title.
    pub title: Option<String>,
    /// The color of the records on the days, `primary` unless set.
    pub color: Option<Color>,
    /// The view that opens when the query names none, the month unless set.
    pub default_view: Option<crate::props::CalendarView>,
    /// Whether the records keep their place.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_moves: bool,
    /// Whether the columns hold dates, which take whole days.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_time: bool,
    /// Whether the columns hold wall times, which no time zone shifts.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_timezone: bool,
}

/// A layout that shows a table's records in a row for each related record, over the hours of a day or
/// the days of a week or a month. A record that the user moves writes its columns through
/// `PATCH {panel}/{resource}/{key}/columns/{start}`, with its new end beside the `value`, and the key of
/// its new row, or null for the row without one, as the `row` when that changes. One that they resize
/// goes through `PATCH {panel}/{resource}/{key}/columns/{end}`. The page's `plannerRows` holds the rows.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Planner {
    /// The model's column that holds when a record starts, whose value each record carries.
    pub start: String,
    /// The model's column that holds when a record ends, which may be null: the moment itself, or the
    /// last day for a column of dates.
    pub end: Option<String>,
    /// The model's column that holds the key of the related record whose row a record is in, whose value
    /// each record carries.
    pub row: String,
    /// The model's column that names a record, in place of the resource's record title.
    pub title: Option<String>,
    /// The color of the records in the rows, `primary` unless set. A record with a `$layoutColor` has
    /// that one.
    pub color: Option<Color>,
    /// The view that opens when the query names none: unless set, the day, or the week for columns of
    /// dates, which have no day.
    pub default_view: Option<crate::props::PlannerView>,
    /// The hours that the day shows, which widen for a record outside them: the whole day unless set.
    pub hours: Option<PlannerHours>,
    /// Whether the records keep their place.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_moves: bool,
    /// Whether the columns hold dates, which take whole days.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_time: bool,
    /// Whether the columns hold wall times, which no time zone shifts.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_timezone: bool,
}

/// The hours of a day that a planner shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlannerHours {
    /// The time of the day that they start at, as in `08:00`.
    pub from: String,
    /// The time of the day that they end at, as in `18:00`, or `24:00` for the end of the day.
    pub until: String,
}

/// How much room a table's rows take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableDensity {
    /// Rows of the panel's row height, which fit the most records in view.
    Compact,
    /// Taller rows and controls, which read and tap more easily.
    Comfortable,
}

/// Where a table's row actions show. They stay in view as the other columns scroll sideways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecordActionsPosition {
    /// In a column after every other, the default.
    AfterColumns,
    /// In a column after the selection's checkboxes and before the others.
    BeforeColumns,
    /// In a column before every other, the selection's checkboxes included.
    BeforeCells,
}

/// A column a table is sorted by when its query asks for no sort, or the group it is grouped by
/// when its query names none, and the direction.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefaultSort {
    /// The name of the column the table is sorted by, or of the group.
    pub column: String,
    /// Whether the sort runs from the highest value down.
    pub descending: bool,
}

/// How a page refreshes what it shows when records change: by default it offers a refresh, and
/// with `auto` it refreshes at once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Live {
    /// Whether the page refreshes at once, rather than offering a refresh.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub auto: bool,
}

/// A table column. `component` names the renderer, for example `TextColumn`, and the remaining
/// keys are its props.
///
/// The model is open so that plugins can add columns. Halogen's own are a [`crate::BuiltinColumn`], with
/// typed props, which converts into this.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Column {
    /// The name of the renderer, such as `TextColumn`.
    pub component: String,
    /// The column the cell shows, which is also the record's key.
    pub name: String,
    /// The header's text.
    pub label: String,
    /// Whether the header sorts the table by the column.
    pub sortable: bool,
    /// Whether the table's search looks in the column.
    pub searchable: bool,
    /// Whether the column has a search of its own under its header, `search_columns[name]=..`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub searchable_individually: bool,
    /// Whether the user can hide and show the column.
    pub toggleable: bool,
    /// The props of every column that the table lays out, as [`crate::ColumnBase`] describes them.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub toggled_hidden_by_default: bool,
    /// How the header and the cells align their content. It defaults to the start.
    pub alignment: Option<Alignment>,
    /// The column's CSS width, as in `"1%"` or `"12rem"`.
    pub width: Option<String>,
    /// The size of the table's container from which the column shows. Below it, the column is hidden.
    pub visible_from: Option<ContainerSize>,
    /// Text shown on hover or focus of the header.
    pub header_tooltip: Option<String>,
    /// Whether the header wraps onto more lines rather than widen the column.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub wrap_header: bool,
    /// Where the cells' content sits within the height of their rows. It defaults to the middle.
    pub vertical_alignment: Option<VerticalAlignment>,
    /// Whether the column takes the width that the others leave, in the table and in a split.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub grow: bool,
    /// The place the column takes on a record's card, or none to leave it off the card.
    pub card: Option<CardRole>,
    /// The renderer's own props, by their camelCase names.
    #[serde(flatten)]
    pub props: Map<String, Value>,
}
