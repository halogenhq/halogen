use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, ContainerSize, NumberFormat, Responsive, is_false};
use crate::props::{RecordAbilities, RecordActionStates, TableQuery};
use crate::{ActionItem, Color, Form, Icon, Resource, Version};

/// A dashboard of the panel: its widgets, and the form of the filters that they read, which the
/// query string carries as `filters[name]`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    /// The schema version, always [`VERSION`](crate::VERSION).
    #[cfg_attr(test, ts(type = "1"))]
    pub v: Version,
    /// The dashboard's heading and title.
    pub title: String,
    /// The dashboard's URL, the panel's own for its home dashboard, under which its filters' options
    /// load (`{url}/fields/{field}/options`) and its header actions run (`{url}/actions/{name}`).
    pub url: String,
    /// The columns that the widgets lay out in. Each spans one unless it sets its `columnSpan`.
    pub columns: Responsive<u8>,
    /// The form of the dashboard's filters, when it has any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Form>,
    /// Whether the browser remembers the filters that the user applied last, which a visit without
    /// filters in its query string returns to.
    #[serde(default, skip_serializing_if = "is_false")]
    pub persist_filters: bool,
    /// Whether the filters open in a modal from the page's header, rather than above the widgets.
    #[serde(default, skip_serializing_if = "is_false")]
    pub filters_in_modal: bool,
    /// The actions in the dashboard's header, which run on no record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<ActionItem>,
    /// The widgets, in order.
    pub widgets: Vec<Widget>,
}

/// A widget of the dashboard, or of the header or footer of a resource's page. Its data is the
/// page prop `widget:{name}`, which loads right after the page, in a group of its own, unless the
/// widget is eager.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    /// The widget's key, which names its page prop `widget:{name}`.
    pub name: String,
    /// The component that renders it: `StatsOverviewWidget`, `ChartWidget`, `TableWidget`, or the
    /// name that the host's asset module registers a custom widget under.
    pub component: String,
    /// The widget's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How many of the page's widget columns it spans, one unless set.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// How often its data reloads, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polling_interval: Option<u64>,
    /// Whether its data comes with the page rather than right after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub eager: bool,
    /// Whether its data loads once the widget scrolls into view, as a chart's does, rather than right
    /// after the page.
    #[serde(default, skip_serializing_if = "is_false")]
    pub when_visible: bool,
    /// The size of the dashboard's grid from which the widget shows, so that a narrower one leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_from: Option<ContainerSize>,
    /// The height in pixels of the placeholder that holds the widget's place while its data loads,
    /// rather than the one its component takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder_height: Option<u32>,
}

/// What a widget shows when it has nothing to show: a heading, with a description, an icon and a
/// link to where its data comes from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct WidgetEmptyState {
    /// What has nothing to show, as in "No meetups held yet".
    pub heading: String,
    /// The text under the heading, such as what to do next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The icon above the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The link under the description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<WidgetLink>,
}

/// A link of a widget to a page of the panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct WidgetLink {
    /// The link's text.
    pub label: String,
    /// Where it leads.
    pub url: String,
}

/// The data of a `TableWidget`: its resource's schema and a page of its records, as a relation
/// manager's tab receives them, with the record actions that the widget offers, and whether the
/// table has a pager.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableWidgetData {
    /// The resource, as the user may see it, with the columns that the widget shows.
    pub resource: Resource,
    /// The page of records that the widget's query asks for.
    #[cfg_attr(test, ts(type = "Records"))]
    pub records: Value,
    /// What the user may do to each record of the page.
    pub can: RecordAbilities,
    /// What each record action is on each record of the page, when the widget offers them.
    pub record_actions: RecordActionStates,
    /// The table's search, sort, filters, tab and page.
    pub query: TableQuery,
    /// Whether the table pages its records, rather than showing the first of them alone.
    pub paginated: bool,
}

/// The data of a `StatsOverviewWidget`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct StatsOverview {
    /// The stats, in order.
    pub stats: Vec<Stat>,
    /// What shows in their place when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_state: Option<WidgetEmptyState>,
}

/// One labelled figure of a stats overview.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    /// What the stat counts.
    pub label: String,
    /// A number, or under `numeric` the text of an exact one, as a sum of a decimal column arrives,
    /// which the renderer formats in the page's locale; any other text shows as it is.
    #[cfg_attr(test, ts(type = "number | string | null"))]
    pub value: Value,
    /// How the renderer formats a number, such as an amount of money in a currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numeric: Option<NumberFormat>,
    /// The icon beside the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The page that the stat leads to, such as the list of the records it counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The text under the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The icon beside the description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_icon: Option<Icon>,
    /// The color of the description and of the sparkline, unless they set their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The color of the description and its icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_color: Option<Color>,
    /// The color of the sparkline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_color: Option<Color>,
    /// The points of a sparkline under the figure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chart: Vec<f64>,
    /// How the value compares with the one of the period before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comparison: Option<StatComparison>,
}

/// How a stat's value, an aggregate over the last `days`, compares with the same aggregate over the
/// `days` before them, which the renderer words as "+12% vs the previous 30 days".
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct StatComparison {
    /// The change as a fraction of the previous value, as `0.12` for 12% more, or none when the
    /// previous value was zero or none.
    pub change: Option<f64>,
    /// How many days each of the two periods spans.
    pub days: u32,
}

/// The kind of a `ChartWidget`'s chart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_axis: Option<NumberFormat>,
    /// The BCP 47 locale that writes the buckets' dates and the values, as in `"vi-VN"`, rather
    /// than the page's formatting locale. The value axis's own `locale` comes first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The tallest the drawing grows, in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<u32>,
    /// Whether the viewer may collapse the chart's drawing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// How a line or an area joins its values: with straight lines unless set.
    #[serde(default, skip_serializing_if = "Curve::is_linear")]
    pub curve: Curve,
    /// The chart's filter, whose options the viewer picks from to reload the chart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<ChartFilter>,
    /// What shows in the drawing's place when there are no values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_state: Option<WidgetEmptyState>,
}

/// A series of a chart, with a value per label, or with points.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ChartDataset {
    /// The series' name, in the legend and the table of values.
    pub label: String,
    /// The values, one for each label.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data: Vec<f64>,
    /// The points of a scatter or bubble chart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<ChartPoint>,
    /// Its color, or the next of the theme's chart colors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
}

/// A point of a scatter or bubble chart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ChartPoint {
    /// Its value along the horizontal axis.
    pub x: f64,
    /// Its value along the vertical axis.
    pub y: f64,
    /// A bubble's size, relative to the other bubbles'.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
}

/// A chart's filter: the option that the chart shows, and the options that the viewer picks from,
/// which the query string carries as `{widget}[filter]=value`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ChartFilter {
    /// The value of the option that the chart shows.
    pub value: String,
    /// The options, in order.
    pub options: Vec<ChartFilterOption>,
}

/// An option of a chart's filter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
            url: Some("/admin/orders?filter[tab]=paid".into()),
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
        };
        assert_eq!(
            round_trip(StatsOverview {
                stats: vec![stat],
                empty_state: None,
            }),
            json!({
                "stats": [{
                    "label": "Revenue",
                    "value": 1250.5,
                    "numeric": { "currency": "EUR" },
                    "icon": "banknote",
                    "url": "/admin/orders?filter[tab]=paid",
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
    fn a_dashboard_carries_its_filters_form_when_it_has_one() {
        let dashboard = Dashboard {
            v: Version,
            title: "Dashboard".into(),
            url: "/admin".into(),
            columns: Responsive::from(2),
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
