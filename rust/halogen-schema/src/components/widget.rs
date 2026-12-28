use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ColumnSpan, ContainerSize, DateFormat, NumberFormat, Responsive, StatProgress, is_false};
use crate::props::{RecordAbilities, RecordActionStates, RecordUrls, TableQuery, TableSummaries};
use crate::{ActionItem, Color, Form, Icon, IconNodes, Resource, Version};

/// A dashboard of the panel: its widgets, and the form of the filters that they read, which the
/// query string carries as `filters[name]`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    /// The schema version, always [`VERSION`](crate::VERSION).
    pub v: Version,
    /// The dashboard's heading and title.
    pub title: String,
    /// The dashboard's URL, the panel's own for its home dashboard, under which its filters' options
    /// load (`{url}/fields/{field}/options`) and its header actions run (`{url}/actions/{name}`).
    pub url: String,
    /// The columns that the widgets lay out in. Each spans one unless it sets its `columnSpan`.
    pub columns: Responsive<u8>,
    /// The form of the dashboard's filters, when it has any.
    pub filters: Option<Form>,
    /// Whether the browser remembers the filters that the user applied last, which a visit without
    /// filters in its query string returns to.
    #[serde(default, skip_serializing_if = "is_false")]
    pub persist_filters: bool,
    /// Whether the filters open in a modal from the page's header, rather than above the widgets.
    #[serde(default, skip_serializing_if = "is_false")]
    pub filters_in_modal: bool,
    /// The actions in the dashboard's header that the user sees, which run on no record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<ActionItem>,
    /// The widgets, in order.
    pub widgets: Vec<Widget>,
    /// How the user arranges the widgets, where the panel keeps a layout for each user.
    pub layout: Option<DashboardLayout>,
}

/// How a user arranges a dashboard: the widgets that they may add to it, and where a change goes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardLayout {
    /// The widgets that the dashboard offers and doesn't show, in their declared order.
    pub hidden: Vec<Widget>,
    /// Whether the user has a layout of their own, which `DELETE {url}` drops.
    #[serde(default, skip_serializing_if = "is_false")]
    pub customized: bool,
    /// The URL that takes a [`DashboardLayoutWrite`] by `PUT`, and `DELETE` to go back to the declared
    /// layout. Both answer with a redirect to the page that sent them.
    pub url: String,
}

/// The JSON body that arranges a dashboard for its user. A name that the dashboard doesn't have, or
/// that the user may not see, is left out without a word. A name in it twice is refused.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DashboardLayoutWrite {
    /// The names of the widgets that it doesn't show.
    pub hidden: Vec<String>,
    /// The widgets that it shows, in their order.
    pub widgets: Vec<DashboardLayoutWidget>,
}

/// A widget that a dashboard layout shows.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DashboardLayoutWidget {
    /// The widget's `name`.
    pub name: String,
    /// The width that the user chose, or none to keep the one that the widget has.
    pub column_span: Option<ColumnSpan>,
}

/// A widget of the dashboard, or of the header or footer of a resource's page. Its data is the
/// page prop `widget:{name}`, which loads right after the page, in a group of its own, unless the
/// widget is eager.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    /// The widget's key, which names its page prop `widget:{name}`.
    pub name: String,
    /// The component that renders it: `StatsOverviewWidget`, `ChartWidget`, `TableWidget`,
    /// `CalendarWidget`, or the name that the host's asset module registers a custom widget under.
    pub component: String,
    /// The widget's heading.
    pub heading: Option<String>,
    /// The text under the heading.
    pub description: Option<String>,
    /// How many of the page's widget columns it spans, one unless set.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// How often its data reloads, in milliseconds.
    pub polling_interval: Option<u64>,
    /// Whether its data comes with the page rather than right after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub eager: bool,
    /// Whether its data loads once the widget scrolls into view, as a chart's does, rather than right
    /// after the page.
    #[serde(default, skip_serializing_if = "is_false")]
    pub when_visible: bool,
    /// The size of the dashboard's grid from which the widget shows, so that a narrower one leaves it out.
    pub visible_from: Option<ContainerSize>,
    /// The height in pixels of the placeholder that holds the widget's place while its data loads,
    /// rather than the one its component takes.
    pub placeholder_height: Option<u32>,
}

/// What a widget shows when it has nothing to show: a heading, with a description, an icon and a
/// link to where its data comes from.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetEmptyState {
    /// What has nothing to show, as in "No meetups held yet".
    pub heading: String,
    /// The text under the heading, such as what to do next.
    pub description: Option<String>,
    /// The icon above the heading.
    pub icon: Option<Icon>,
    /// The link under the description.
    pub action: Option<WidgetLink>,
}

/// A link of a widget to a page of the panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetLink {
    /// The link's text.
    pub label: String,
    /// Where it leads.
    pub url: String,
}

/// The data of a `TableWidget`, and of a `CalendarWidget`, whose `query` lays the records out on the
/// table's calendar: its resource's schema and a page of its records, as a relation
/// manager's tab receives them, with the record actions that the widget offers, whether the table
/// has a pager, and its columns' summaries.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableWidgetData {
    /// The resource, as the user may see it, with the columns that the widget shows.
    pub resource: Resource,
    /// The page of records that the widget's query asks for.
    pub records: Value,
    /// What the user may do to each record of the page.
    pub can: RecordAbilities,
    /// What each record action is on each record of the page, when the widget offers them.
    pub record_actions: RecordActionStates,
    /// The drawings of the icons that the records' cells and record actions name, from the closures of
    /// the columns and the actions.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub record_icon_nodes: IconNodes,
    /// Where the rows lead that don't lead to `{resource}/{key}/edit`, or to the View page: where the
    /// table's `record_url` says, to the list that opens a simple resource's modal, or nowhere for a
    /// nested resource's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_urls: Option<RecordUrls>,
    /// The table's search, sort, filters, tab and page.
    pub query: TableQuery,
    /// The resource's list, without a query, which **Open the list** leads to with the table's own.
    /// None when the list can't show the same records: for a nested resource, for a widget that
    /// narrows its query, and for a table apart from a resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_url: Option<String>,
    /// Whether the table pages its records, rather than showing the first of them alone.
    pub paginated: bool,
    /// The summaries of the columns that summarize their values, when any of those that the widget
    /// shows does: over the records that the widget's query, search, filters and tab keep, and over
    /// the page's when they take several pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summaries: Option<TableSummaries>,
}

/// The data of a `StatsOverviewWidget`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsOverview {
    /// The stats, in order.
    pub stats: Vec<Stat>,
    /// What shows in their place when there are none.
    pub empty_state: Option<WidgetEmptyState>,
    /// The drawings of the stats' icons.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// One labelled figure of a stats overview.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    /// What the stat counts.
    pub label: String,
    /// A number, or under `numeric` the text of an exact one, as a sum of a decimal column arrives,
    /// which the renderer formats in the page's locale; under `value_format` the timestamp or the
    /// count that it writes; any other text shows as it is.
    pub value: Value,
    /// How the renderer formats a number, such as an amount of money in a currency.
    pub numeric: Option<NumberFormat>,
    /// How the renderer writes `value`, a moment, a size or a length of time. A stat has it or
    /// `numeric`, never both.
    pub value_format: Option<ValueFormat>,
    /// The icon beside the label.
    pub icon: Option<Icon>,
    /// The page that the stat leads to, such as the list of the records it counts.
    pub url: Option<String>,
    /// The text under the value.
    pub description: Option<String>,
    /// The values that the renderer writes in place of `:name` in the description, by name, as
    /// `:newest` in "Newest :newest". A `:name` that no value has stays as it is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub description_values: BTreeMap<String, FormattedValue>,
    /// The icon beside the description.
    pub description_icon: Option<Icon>,
    /// The color of the description and of the sparkline, unless they set their own, and of the target's
    /// bar, unless its thresholds do.
    pub color: Option<Color>,
    /// The color of the description and its icon.
    pub description_color: Option<Color>,
    /// The color of the sparkline.
    pub chart_color: Option<Color>,
    /// The points of a sparkline under the figure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chart: Vec<f64>,
    /// How the value compares with the one of the period before it.
    pub comparison: Option<StatComparison>,
    /// The target that the value fills a bar toward.
    pub progress: Option<StatProgress>,
    /// The range that the value and its comparison cover, one of `ranges`: the one that the viewer
    /// picked, which the query string carries as `{widget}[range]=value`, or the stat's default.
    pub range: Option<StatRange>,
    /// The ranges that the viewer picks from to reload the widget, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ranges: Vec<StatRange>,
}

/// A range that a stat covers, up to the current moment, which the wire and the query string carry
/// as `30d`, `mtd`, `qtd` or `ytd`. The month, the quarter and the year start at midnight in the
/// panel's time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde_with::SerializeDisplay, serde_with::DeserializeFromStr)]
pub enum StatRange {
    /// The last days, of 24 hours each, which [`StatRange::days`] gives.
    Days(NonZeroU32),
    /// The month so far, from its first day.
    MonthToDate,
    /// The quarter so far, from the first day of January, April, July or October.
    QuarterToDate,
    /// The year so far, from its first day.
    YearToDate,
}

impl StatRange {
    /// The last `days` days, as `StatRange::days(30)`.
    ///
    /// # Panics
    ///
    /// When `days` is zero.
    #[track_caller]
    pub const fn days(days: u32) -> Self {
        match NonZeroU32::new(days) {
            Some(days) => Self::Days(days),
            None => panic!("a stat's range of days spans one day or more"),
        }
    }
}

impl fmt::Display for StatRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Days(days) => write!(f, "{days}d"),
            Self::MonthToDate => f.write_str("mtd"),
            Self::QuarterToDate => f.write_str("qtd"),
            Self::YearToDate => f.write_str("ytd"),
        }
    }
}

/// Why a string isn't a [`StatRange`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatRangeError(String);

impl fmt::Display for StatRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` isn't a stat's range, such as `30d`, `mtd`, `qtd` or `ytd`",
            self.0
        )
    }
}

impl std::error::Error for StatRangeError {}

impl FromStr for StatRange {
    type Err = StatRangeError;

    fn from_str(range: &str) -> Result<Self, Self::Err> {
        match range {
            "mtd" => Ok(Self::MonthToDate),
            "qtd" => Ok(Self::QuarterToDate),
            "ytd" => Ok(Self::YearToDate),
            _ => range
                .strip_suffix('d')
                .filter(|days| days.bytes().all(|digit| digit.is_ascii_digit()) && !days.starts_with('0'))
                .and_then(|days| days.parse().ok())
                .map(Self::Days)
                .ok_or_else(|| StatRangeError(range.to_owned())),
        }
    }
}

/// How the renderer writes a value that a number or a timestamp gives, in the reader's locale and a
/// moment in their time zone, so that no server words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ValueFormat {
    /// A moment, an RFC 3339 timestamp, as `format` writes it, as in "3 hours ago".
    Moment {
        /// How the moment shows.
        format: DateFormat,
    },
    /// A size, a count of bytes, in the largest unit of 1,000 that keeps it at one or more, as in
    /// "1.2 GB".
    Bytes,
    /// A length of time, a count of seconds, in its two largest units, as in "2 hr, 5 min".
    Duration,
}

/// A value with how the renderer writes it, in the reader's locale and a moment in their time zone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormattedValue {
    /// A timestamp under `moment`, a count of bytes under `bytes` and of seconds under `duration`.
    pub value: Value,
    /// How the renderer writes the value.
    pub format: ValueFormat,
}

/// How a stat's value, an aggregate over the last `days`, compares with the same aggregate over the
/// `days` before them, which the renderer words as "+12% vs the previous 30 days".
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct StatComparison {
    /// The change as a fraction of the previous value, as `0.12` for 12% more, or none when the
    /// previous value was zero or none.
    pub change: Option<f64>,
    /// How many days each of the two periods spans.
    pub days: u32,
}

/// The kind of a `ChartWidget`'s chart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartType {
    /// A line through the values.
    #[default]
    Line,
    /// A bar for each value.
    Bar,
    /// A line with the area under it filled.
    Area,
    /// A pie with a slice for each value.
    Pie,
    /// A pie with a hole in its middle.
    Doughnut,
    /// A polygon for each dataset over a spoke per label.
    Radar,
    /// A slice of the same angle per label, whose length is its value.
    PolarArea,
    /// A dot at each of a dataset's points.
    Scatter,
    /// A circle at each of a dataset's points, sized by the point's third value.
    Bubble,
}

/// The span of time that each value of a chart over time counts, from the start of the bucket that
/// its label names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Interval {
    /// A minute.
    Minute,
    /// An hour.
    Hour,
    /// A calendar day.
    #[default]
    Day,
    /// A week, from the day that weeks start on.
    Week,
    /// A calendar month.
    Month,
    /// A calendar year.
    Year,
}

/// How a line or an area joins its values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Curve {
    /// Straight lines, which never suggest a value between two that didn't happen, as counts need.
    #[default]
    Linear,
    /// A smooth curve through the values.
    Smooth,
    /// Steps, level from each value to the next.
    Step,
}

impl Curve {
    fn is_linear(&self) -> bool {
        *self == Self::Linear
    }
}

/// The data of a `ChartWidget`: a value of each dataset per label, or for a scatter or bubble
/// chart, each dataset's points. A pie, doughnut or polar area chart shows its first dataset, a
/// slice per label.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chart {
    /// How the chart draws its data.
    #[serde(rename = "type")]
    pub chart_type: ChartType,
    /// The labels along the category axis, around a radar, or of a pie's slices.
    pub labels: Vec<String>,
    /// The series of values, each a line, a set of bars or a pie.
    pub datasets: Vec<ChartDataset>,
    /// When the labels are the starts of buckets of time, the span of each bucket. The labels are
    /// then ISO 8601 dates, as `2026-12-03`, or for a minute or an hour, times in UTC, as
    /// `2026-12-03T10:00:00Z`, which the renderer writes in the page's locale and time zone.
    pub interval: Option<Interval>,
    /// Whether the last label's bucket is still in progress, as today's is, which the renderer
    /// marks.
    #[serde(default, skip_serializing_if = "is_false")]
    pub partial: bool,
    /// Whether the datasets' values stack on each other rather than stand side by side.
    #[serde(default, skip_serializing_if = "is_false")]
    pub stacked: bool,
    /// Whether the bars lie along the horizontal axis, with the labels down the side.
    #[serde(default, skip_serializing_if = "is_false")]
    pub horizontal: bool,
    /// How the value axis writes its numbers.
    pub y_axis: Option<NumberFormat>,
    /// The BCP 47 locale that writes the buckets' dates and the values, as in `"vi-VN"`, rather
    /// than the page's formatting locale. The value axis's own `locale` comes first.
    pub locale: Option<String>,
    /// The tallest the drawing grows, in pixels.
    pub max_height: Option<u32>,
    /// Whether the viewer may collapse the chart's drawing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// How a line or an area joins its values: with straight lines unless set.
    #[serde(default, skip_serializing_if = "Curve::is_linear")]
    pub curve: Curve,
    /// The chart's filter, whose options the viewer picks from to reload the chart.
    pub filter: Option<ChartFilter>,
    /// What shows in the drawing's place when there are no values.
    pub empty_state: Option<WidgetEmptyState>,
    /// The drawing of the empty state's icon.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// A series of a chart, with a value per label, or with points.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartDataset {
    /// The series' name, in the legend and the table of values.
    pub label: String,
    /// The values, one for each label.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data: Vec<f64>,
    /// The points of a scatter or bubble chart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<ChartPoint>,
    /// The list of the records behind each value or point, in their order, `None` for one without a
    /// list. Empty when none has one that the user may open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub urls: Vec<Option<String>>,
    /// Its color, or the next of the theme's chart colors.
    pub color: Option<Color>,
}

/// A point of a scatter or bubble chart.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartPoint {
    /// Its value along the horizontal axis.
    pub x: f64,
    /// Its value along the vertical axis.
    pub y: f64,
    /// A bubble's size, relative to the other bubbles'.
    pub r: Option<f64>,
}

/// A chart's filter: the option that the chart shows, and the options that the viewer picks from,
/// which the query string carries as `{widget}[filter]=value`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartFilter {
    /// The value of the option that the chart shows.
    pub value: String,
    /// The options, in order.
    pub options: Vec<ChartFilterOption>,
}

/// An option of a chart's filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartFilterOption {
    /// What the query string carries.
    pub value: String,
    /// What the viewer reads.
    pub label: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_widget_leaves_out_what_it_doesnt_set() {
        let widget = Widget {
            name: "posts-overview".into(),
            component: "StatsOverviewWidget".into(),
            ..Widget::default()
        };
        assert_eq!(
            round_trip(widget),
            json!({ "name": "posts-overview", "component": "StatsOverviewWidget" })
        );
    }

    #[test]
    fn a_widget_round_trips_with_every_key() {
        let widget = Widget {
            name: "posts-chart".into(),
            component: "ChartWidget".into(),
            heading: Some("Posts".into()),
            description: Some("Per day".into()),
            column_span: Responsive::all(ColumnSpan::Full),
            polling_interval: Some(10_000),
            eager: true,
            when_visible: true,
            visible_from: Some(ContainerSize::Lg),
            placeholder_height: Some(320),
        };
        assert_eq!(
            round_trip(widget),
            json!({
                "name": "posts-chart",
                "component": "ChartWidget",
                "heading": "Posts",
                "description": "Per day",
                "columnSpan": { "default": "full" },
                "pollingInterval": 10_000,
                "eager": true,
                "whenVisible": true,
                "visibleFrom": "lg",
                "placeholderHeight": 320,
            })
        );
    }

    #[test]
    fn a_chart_names_its_type() {
        let chart = Chart {
            chart_type: ChartType::Doughnut,
            labels: vec!["Draft".into()],
            datasets: vec![ChartDataset {
                label: "Posts".into(),
                data: vec![3.0],
                color: Some(Color::Success),
                ..ChartDataset::default()
            }],
            ..Chart::default()
        };
        assert_eq!(
            round_trip(chart),
            json!({
                "type": "doughnut",
                "labels": ["Draft"],
                "datasets": [{ "label": "Posts", "data": [3.0], "color": "success" }],
            })
        );
    }

    #[test]
    fn a_chart_over_time_carries_its_interval_and_options() {
        let chart = Chart {
            chart_type: ChartType::PolarArea,
            labels: vec!["2026-11-30".into(), "2026-12-07".into()],
            datasets: vec![ChartDataset {
                label: "Posts".into(),
                points: vec![ChartPoint {
                    x: 1.0,
                    y: 2.0,
                    r: Some(3.0),
                }],
                ..ChartDataset::default()
            }],
            interval: Some(Interval::Week),
            partial: true,
            stacked: true,
            horizontal: true,
            y_axis: Some(NumberFormat {
                compact: true,
                ..NumberFormat::default()
            }),
            locale: Some("vi-VN".into()),
            max_height: Some(240),
            collapsible: true,
            curve: Curve::Smooth,
            icon_nodes: IconNodes::new(),
            filter: Some(ChartFilter {
                value: "year".into(),
                options: vec![ChartFilterOption {
                    value: "year".into(),
                    label: "Last year".into(),
                }],
            }),
            empty_state: Some(WidgetEmptyState {
                heading: "No posts yet".into(),
                action: Some(WidgetLink {
                    label: "New post".into(),
                    url: "/admin/posts/create".into(),
                }),
                ..WidgetEmptyState::default()
            }),
        };
        assert_eq!(
            round_trip(chart),
            json!({
                "type": "polarArea",
                "labels": ["2026-11-30", "2026-12-07"],
                "datasets": [{ "label": "Posts", "points": [{ "x": 1.0, "y": 2.0, "r": 3.0 }] }],
                "interval": "week",
                "partial": true,
                "stacked": true,
                "horizontal": true,
                "yAxis": { "compact": true },
                "locale": "vi-VN",
                "maxHeight": 240,
                "collapsible": true,
                "curve": "smooth",
                "filter": { "value": "year", "options": [{ "value": "year", "label": "Last year" }] },
                "emptyState": {
                    "heading": "No posts yet",
                    "action": { "label": "New post", "url": "/admin/posts/create" },
                },
            })
        );
    }

    #[test]
    fn a_stat_carries_its_format_description_link_comparison_and_sparkline() {
        let stat = Stat {
            label: "Revenue".into(),
            value: json!(1250.5),
            numeric: Some(NumberFormat {
                currency: Some("EUR".into()),
                ..NumberFormat::default()
            }),
            icon: Some(Icon::Banknote),
            url: Some("/admin/orders?tab=paid".into()),
            description: Some("Paid orders".into()),
            description_icon: Some(Icon::TrendingUp),
            color: Some(Color::Success),
            description_color: Some(Color::Gray),
            chart_color: Some(Color::Info),
            chart: vec![1.0, 2.0],
            comparison: Some(StatComparison {
                change: Some(0.12),
                days: 30,
            }),
            ..Stat::default()
        };
        assert_eq!(
            round_trip(StatsOverview {
                stats: vec![stat],
                ..StatsOverview::default()
            }),
            json!({
                "stats": [{
                    "label": "Revenue",
                    "value": 1250.5,
                    "numeric": { "currency": "EUR" },
                    "icon": "banknote",
                    "url": "/admin/orders?tab=paid",
                    "description": "Paid orders",
                    "descriptionIcon": "trending-up",
                    "color": "success",
                    "descriptionColor": "gray",
                    "chartColor": "info",
                    "chart": [1.0, 2.0],
                    "comparison": { "change": 0.12, "days": 30 },
                }],
            })
        );
    }

    #[test]
    fn a_stat_carries_its_ranges_and_the_one_it_covers() {
        let stat = Stat {
            label: "New subscribers".into(),
            value: json!(42),
            range: Some(StatRange::MonthToDate),
            ranges: vec![
                StatRange::days(7),
                StatRange::days(30),
                StatRange::MonthToDate,
                StatRange::QuarterToDate,
                StatRange::YearToDate,
            ],
            comparison: Some(StatComparison { change: None, days: 21 }),
            ..Stat::default()
        };
        assert_eq!(
            round_trip(stat),
            json!({
                "label": "New subscribers",
                "value": 42,
                "comparison": { "change": null, "days": 21 },
                "range": "mtd",
                "ranges": ["7d", "30d", "mtd", "qtd", "ytd"],
            })
        );
    }

    #[test]
    fn a_stat_range_reads_only_what_the_contract_writes() {
        for range in ["0d", "07d", "+7d", "d", "7", "7D", "mtd ", "wtd"] {
            assert!(range.parse::<StatRange>().is_err(), "{range}");
        }
        assert_eq!("90d".parse(), Ok(StatRange::days(90)));
        assert_eq!("ytd".parse(), Ok(StatRange::YearToDate));
    }

    #[test]
    fn a_stat_carries_a_moment_and_its_descriptions_values_for_the_renderer_to_write() {
        let stat = Stat {
            label: "Newest backup".into(),
            value: json!("2026-12-17T09:30:00Z"),
            value_format: Some(ValueFormat::Moment {
                format: DateFormat::Since,
            }),
            description: Some("Takes :size".into()),
            description_values: BTreeMap::from([(
                "size".into(),
                FormattedValue {
                    value: json!(1_250_000_000),
                    format: ValueFormat::Bytes,
                },
            )]),
            ..Stat::default()
        };
        assert_eq!(
            round_trip(stat),
            json!({
                "label": "Newest backup",
                "value": "2026-12-17T09:30:00Z",
                "valueFormat": { "type": "moment", "format": "since" },
                "description": "Takes :size",
                "descriptionValues": { "size": { "value": 1_250_000_000, "format": { "type": "bytes" } } },
            })
        );
    }

    #[test]
    fn a_dashboard_carries_its_filters_form_when_it_has_one() {
        let dashboard = Dashboard {
            v: Version,
            title: "Dashboard".into(),
            url: "/admin".into(),
            columns: Responsive::new(2),
            ..Dashboard::default()
        };
        assert_eq!(
            round_trip(dashboard.clone()),
            json!({ "v": 1, "title": "Dashboard", "url": "/admin", "columns": { "default": 2 }, "widgets": [] })
        );
        let remembered = Dashboard {
            persist_filters: true,
            filters_in_modal: true,
            ..dashboard
        };
        assert_eq!(
            round_trip(remembered),
            json!({
                "v": 1,
                "title": "Dashboard",
                "url": "/admin",
                "columns": { "default": 2 },
                "persistFilters": true,
                "filtersInModal": true,
                "widgets": [],
            })
        );
    }
}
