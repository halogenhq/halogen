use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Chart, DiscussionUser, StatsOverview, TableWidgetData};

/// A screen as the assistant composes it, which is also what a saved one keeps: queries and no data
/// (D50).
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    /// Its title.
    pub title: String,
    /// What it shows, in order.
    pub parts: Vec<ScreenPart>,
    /// A line under the title.
    pub description: Option<String>,
}

/// A part of a screen, told apart by its `type`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ScreenPart {
    /// A table of a resource's records.
    #[serde(rename = "table")]
    Table(ScreenTable),
    /// A row of figures, side by side.
    #[serde(rename = "stats")]
    Stats(ScreenStats),
    /// A chart of a resource's records, over time or by a column.
    #[serde(rename = "chart")]
    Chart(ScreenChart),
    /// A record's view.
    #[serde(rename = "record")]
    Record(ScreenRecord),
    /// A widget that the host offers to the assistant.
    #[serde(rename = "widget")]
    Widget(ScreenWidget),
    /// A text between the other parts, as Markdown.
    #[serde(rename = "text")]
    Text(ScreenText),
}

/// A table of a resource's records.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenTable {
    /// The resource's slug.
    pub resource: String,
    /// The columns that it shows, the list's own unless set.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<String>,
    /// Values by filter name.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub filters: Map<String, Value>,
    /// A group of the list, after a `-` for a descending order.
    pub group: Option<String>,
    /// The heading over it.
    pub heading: Option<String>,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
    /// How many records a page has.
    pub per_page: Option<u32>,
    /// One of the list's tabs, by name. Never with `lens`.
    pub tab: Option<String>,
    /// One of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
    pub lens: Option<String>,
    /// Words that each record matches.
    pub search: Option<String>,
    /// Columns apart by commas, each after a `-` for a descending order.
    pub sort: Option<String>,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// How much of a screen's width a part takes, where the screen is wide enough.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenPartWidth {
    /// All of it.
    #[default]
    Full,
    /// Half of it.
    Half,
    /// A third of it.
    Third,
}

/// A row of figures, side by side.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenStats {
    /// The figures.
    pub stats: Vec<ScreenStat>,
    /// The heading over it.
    pub heading: Option<String>,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// A figure over a resource's records.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenStat {
    /// What it counts.
    pub label: String,
    /// The resource's slug.
    pub resource: String,
    /// What it computes.
    pub aggregate: ScreenAggregate,
    /// The column that it computes over, for any aggregate but `count`.
    pub column: Option<String>,
    /// A date column.
    pub date: Option<String>,
    /// How many days of `date` it covers, beside the same number before them.
    pub days: Option<u32>,
    /// Values by filter name.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub filters: Map<String, Value>,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
    /// One of the list's tabs, by name. Never with `lens`.
    pub tab: Option<String>,
    /// One of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
    pub lens: Option<String>,
    /// Words that each record matches.
    pub search: Option<String>,
}

/// What a figure computes over the records that its query matches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenAggregate {
    /// How many there are.
    #[default]
    Count,
    /// The sum of a column.
    Sum,
    /// Its average.
    Avg,
    /// Its least value.
    Min,
    /// Its greatest value.
    Max,
}

/// A chart of a resource's records, over time or by a column.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenChart {
    /// The resource's slug.
    pub resource: String,
    /// How it draws.
    pub chart: ScreenChartType,
    /// What it computes.
    pub aggregate: ScreenAggregate,
    /// The column that it groups by, in place of `date`.
    pub by: Option<String>,
    /// The column that it computes over, for any aggregate but `count`.
    pub column: Option<String>,
    /// A date column.
    pub date: Option<String>,
    /// Values by filter name.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub filters: Map<String, Value>,
    /// The heading over it.
    pub heading: Option<String>,
    /// The span of each bucket of `date`.
    pub interval: Option<ScreenInterval>,
    /// How many buckets it covers, up to today's.
    pub last: Option<u32>,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
    /// One of the list's tabs, by name. Never with `lens`.
    pub tab: Option<String>,
    /// One of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
    pub lens: Option<String>,
    /// Words that each record matches.
    pub search: Option<String>,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// The drawing of a chart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenChartType {
    /// A line.
    #[default]
    Line,
    /// Bars.
    Bar,
    /// A filled line.
    Area,
    /// A pie.
    Pie,
}

/// The span of a bucket of time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenInterval {
    /// A day.
    Day,
    /// A week.
    Week,
    /// A month.
    Month,
    /// A year.
    Year,
}

/// A record's view.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenRecord {
    /// The resource's slug.
    pub resource: String,
    /// The record's route key.
    pub key: Value,
    /// The heading over it.
    pub heading: Option<String>,
    /// The key of the parent's record, for a nested resource.
    pub parent: Option<Value>,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// A widget that the host offers to the assistant.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenWidget {
    /// The widget's name.
    pub widget: String,
    /// The values of its filters, by name.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub filters: Map<String, Value>,
    /// The heading over it.
    pub heading: Option<String>,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// A text between the other parts, as Markdown.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenText {
    /// The text.
    pub text: String,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// A screen as a viewer sees it, resolved for them. The data of each part loads apart from it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenView {
    /// Its title.
    pub title: String,
    /// Its parts, in order.
    pub parts: Vec<ScreenPartView>,
    /// The line under the title.
    pub description: Option<String>,
    /// The screen as a page.
    pub url: Option<String>,
}

/// A part of a screen as a viewer sees it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScreenPartView {
    /// What it shows.
    pub r#type: ScreenPartKind,
    /// The component that draws a host's widget.
    pub component: Option<String>,
    /// Where its data answers, a `ScreenPartData`. Text and a notice have none.
    pub data_url: Option<String>,
    /// The heading over it.
    pub heading: Option<String>,
    /// The resource's list with the table's query, which **Open the list** leads to.
    pub list_url: Option<String>,
    /// The Markdown of a text, or a notice's words.
    pub text: Option<String>,
    /// How much of the screen's width it takes, all of it unless set.
    pub width: Option<ScreenPartWidth>,
}

/// The kind of a part as its viewer sees it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScreenPartKind {
    /// A table.
    #[default]
    Table,
    /// Figures.
    Stats,
    /// A chart.
    Chart,
    /// A record.
    Record,
    /// A widget of the host.
    Widget,
    /// Text.
    Text,
    /// Why a part can't show, such as a resource that the viewer may not open.
    Notice,
}

/// The data of a part, under the part's own query string, told apart by its `type`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ScreenPartData {
    /// A table's page of records.
    #[serde(rename = "table")]
    Table(ScreenTableData),
    /// The figures.
    #[serde(rename = "stats")]
    Stats(ScreenStatsData),
    /// The chart's values.
    #[serde(rename = "chart")]
    Chart(ScreenChartData),
    /// The record.
    #[serde(rename = "record")]
    Record(ScreenRecordData),
    /// A host's widget's data.
    #[serde(rename = "widget")]
    Widget(ScreenWidgetData),
}

/// A table's page of records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenTableData {
    /// The table, as a table widget's.
    pub table: Box<TableWidgetData>,
}

/// The figures.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenStatsData {
    /// The figures, as a stats widget's.
    pub stats: Box<StatsOverview>,
}

/// The chart's values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenChartData {
    /// The chart, as a chart widget's.
    pub chart: Box<Chart>,
}

/// The record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenRecordData {
    /// The record, as its View page shows it in a modal.
    pub record: Box<crate::props::RecordView>,
}

/// A host's widget's data.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenWidgetData {
    /// The data, which its component reads.
    pub data: Value,
}

/// A screen in an AI client: what the `show-screen` tool of a panel's MCP server answers under
/// `_meta["halogenhq.dev/screen"]`, for the card that the client draws. It holds only what its reader
/// may see, though a client keeps it from the model.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct McpScreen {
    /// The build of the document that draws it, which the document's `ui://` address names. A card of
    /// another build shows only the way to the panel.
    pub v: String,
    /// When it was read, in RFC 3339.
    pub read_at: String,
    /// The panel that it comes from.
    pub panel: McpScreenPanel,
    /// The screen. Its `url` is the page of the panel that shows the same.
    pub screen: ScreenView,
    /// The data of each part, by the part's `dataUrl`, so that the card asks the server for nothing.
    pub data: BTreeMap<String, ScreenPartData>,
}

/// What a card reads of the panel: its address, and how it writes words, numbers and dates for the user.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct McpScreenPanel {
    /// The panel's name.
    pub brand_name: String,
    /// The panel's address, with its origin.
    pub url: String,
    /// The language of its words, as a BCP 47 tag.
    pub locale: String,
    /// The locale that numbers and dates are written in, as a BCP 47 tag.
    pub formatting_locale: String,
    /// The IANA time zone that dates and times are written in.
    pub timezone: String,
}

/// A screen that a user keeps.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedScreen {
    /// Its ID, a ULID.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its page.
    pub url: String,
    /// When it last changed, in RFC 3339.
    pub updated_at: String,
    /// The line under the title.
    pub description: Option<String>,
    /// Whether the viewer saved it, and so may change it.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub is_own: bool,
    /// Who saved it. Absent on the viewer's own, and once their account is gone.
    pub owner: Option<DiscussionUser>,
    /// Whether the sidebar lists it.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub pinned: bool,
    /// Whether the team sees it.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub shared: bool,
}

/// The JSON body that saves a screen, `POST {panel}/screens`, or changes one of the user's, `PATCH
/// {panel}/screens/{id}`, which keeps what it leaves out. A new one names a call's screen in
/// `source` or a saved screen in `copy`, never both.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedScreenWrite {
    /// A saved screen that the viewer may open, whose queries a new one keeps, private to the
    /// viewer. Only `POST` takes it.
    pub copy: Option<String>,
    /// Whether the sidebar lists it.
    pub pinned: Option<bool>,
    /// Whether the team sees it.
    pub shared: Option<bool>,
    /// The call whose screen to keep. A change replaces its own with it.
    pub source: Option<ScreenSource>,
    /// Its title, the screen's own unless set.
    pub title: Option<String>,
}

/// The call whose screen a save keeps. The browser never sends a screen of its own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScreenSource {
    /// The conversation's ID.
    pub conversation_id: String,
    /// The call's ID.
    pub tool_call_id: String,
}
