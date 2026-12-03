use serde::Serialize;
use serde_json::Value;

use super::widget::{Data, WidgetContent, sealed};
use crate::schema::{self, Breakpoints, Color, ColumnSpan, Icon};

/// A widget's labelled figures, side by side, such as the number of posts and the revenue, each with
/// an optional description and sparkline.
///
/// ```ignore
/// StatsOverviewWidget::new([
///     Stat::new("Unique views", 192_100).description("32k increase").description_icon(Icon::TrendingUp),
///     Stat::sum(Order::total).label("Revenue").await?.color(Color::Success),
/// ])
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatsOverviewWidget {
    stats: Vec<Stat>,
}

impl StatsOverviewWidget {
    pub fn new(stats: impl IntoIterator<Item = Stat>) -> Self {
        Self {
            stats: stats.into_iter().collect(),
        }
    }
}

impl sealed::Sealed for StatsOverviewWidget {}

impl WidgetContent for StatsOverviewWidget {
    const COMPONENT: &'static str = "StatsOverviewWidget";

    /// Every column, as the stats lay out side by side.
    fn column_span() -> Breakpoints<ColumnSpan> {
        Breakpoints::all(ColumnSpan::Full)
    }

    fn into_data(self) -> laravel::Result<Data> {
        Data::json(schema::StatsOverview {
            stats: self.stats.into_iter().map(|stat| stat.0).collect(),
        })
    }
}

/// A figure of a [`StatsOverviewWidget`]: its label and value, which a number or text gives. The
/// renderer formats a number in the page's locale. [`Stat::count`] and [`Stat::sum`] compute the
/// value from a model's records. It serializes as the page receives it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Stat(schema::Stat);

impl Stat {
    pub fn new(label: impl Into<String>, value: impl Into<Value>) -> Self {
        Self(schema::Stat {
            label: label.into(),
            value: value.into(),
            ..schema::Stat::default()
        })
    }

    /// The text under the figure, such as "32k increase".
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.0.description = Some(description.into());
        self
    }

    /// The icon beside the description.
    pub fn description_icon(mut self, icon: Icon) -> Self {
        self.0.description_icon = Some(icon);
        self
    }

    /// The color of the description and the sparkline.
    pub fn color(mut self, color: Color) -> Self {
        self.0.color = Some(color);
        self
    }

    /// A sparkline of `points` under the figure, such as a [`Trend`](super::Trend)'s values.
    pub fn chart(mut self, points: impl IntoIterator<Item = f64>) -> Self {
        self.0.chart = points.into_iter().collect();
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::widgets::widget::DataKind;

    fn data(content: impl WidgetContent) -> Value {
        match content.into_data().unwrap().0 {
            DataKind::Json(value) => value,
            DataKind::Table(_) => unreachable!("a stats overview isn't a table"),
        }
    }

    #[test]
    fn a_stats_overview_lists_its_stats_in_order() {
        let overview = StatsOverviewWidget::new([
            Stat::new("Posts", 12).description("Published").color(Color::Success),
            Stat::new("Bounce rate", "21%")
                .description_icon(Icon::TrendingDown)
                .chart([3.0, 1.5]),
        ]);
        assert_eq!(
            data(overview),
            json!({
                "stats": [
                    { "label": "Posts", "value": 12, "description": "Published", "color": "success" },
                    {
                        "label": "Bounce rate",
                        "value": "21%",
                        "descriptionIcon": "trending-down",
                        "chart": [3.0, 1.5],
                    },
                ],
            })
        );
    }
}
