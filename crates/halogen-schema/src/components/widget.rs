use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, NumberFormat, is_false};
use crate::{Color, Form, Icon, Version};

/// The panel's dashboard: its widgets, and the form of the filters that they read, which the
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
    /// The columns that the widgets lay out in. Each spans one unless it sets its `columnSpan`.
    pub columns: Breakpoints<u8>,
    /// The form of the dashboard's filters, when it has any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Form>,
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
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// How often its data reloads, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polling_interval: Option<u64>,
    /// Whether its data comes with the page rather than right after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub eager: bool,
}

/// The data of a `StatsOverviewWidget`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct StatsOverview {
    /// The stats, in order.
    pub stats: Vec<Stat>,
}

/// One labelled figure of a stats overview.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    /// What the stat counts.
    pub label: String,
    /// A number, which the renderer formats in the page's locale, or text shown as it is.
    #[cfg_attr(test, ts(type = "number | string | null"))]
    pub value: Value,
    /// How the renderer formats a number, such as an amount of money in a currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numeric: Option<NumberFormat>,
    /// The text under the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The icon beside the description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_icon: Option<Icon>,
    /// The color of the description, its icon and the sparkline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The points of a sparkline under the figure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chart: Vec<f64>,
}

/// The kind of a `ChartWidget`'s chart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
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
}

/// The data of a `ChartWidget`: a value of each dataset per label. A pie or doughnut chart shows
/// its first dataset, a slice per label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Chart {
    /// How the chart draws its data.
    #[serde(rename = "type")]
    pub chart_type: ChartType,
    /// The labels along the x axis, or of the slices of a pie.
    pub labels: Vec<String>,
    /// The series of values, each a line, a set of bars or a pie.
    pub datasets: Vec<ChartDataset>,
}

/// A series of a chart, with a value per label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ChartDataset {
    /// The series' name, in the legend and the table of values.
    pub label: String,
    /// The values, one for each label.
    pub data: Vec<f64>,
    /// Its color, or the next of the theme's chart colors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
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
            column_span: Breakpoints::all(ColumnSpan::Full),
            polling_interval: Some(10_000),
            eager: true,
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
            }],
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
    fn a_stat_carries_its_format_description_and_sparkline() {
        let stat = Stat {
            label: "Revenue".into(),
            value: json!(1250.5),
            numeric: Some(NumberFormat {
                currency: Some("EUR".into()),
                ..NumberFormat::default()
            }),
            description: Some("Paid orders".into()),
            description_icon: Some(Icon::TrendingUp),
            color: Some(Color::Success),
            chart: vec![1.0, 2.0],
        };
        assert_eq!(
            round_trip(StatsOverview { stats: vec![stat] }),
            json!({
                "stats": [{
                    "label": "Revenue",
                    "value": 1250.5,
                    "numeric": { "currency": "EUR" },
                    "description": "Paid orders",
                    "descriptionIcon": "trending-up",
                    "color": "success",
                    "chart": [1.0, 2.0],
                }],
            })
        );
    }

    #[test]
    fn a_dashboard_carries_its_filters_form_when_it_has_one() {
        let dashboard = Dashboard {
            v: Version,
            title: "Dashboard".into(),
            columns: Breakpoints::from(2),
            filters: None,
            widgets: Vec::new(),
        };
        assert_eq!(
            round_trip(dashboard),
            json!({ "v": 1, "title": "Dashboard", "columns": { "sm": 2 }, "widgets": [] })
        );
    }
}
