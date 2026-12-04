use super::aggregate::TrendValue;
use super::widget::{Data, WidgetContent, sealed};
use crate::schema::{self, ChartType, Color};

/// A widget's chart: a line, bar, area, pie or doughnut chart of one or more datasets, with a value
/// of each per label. The page also offers it as a table of the same values, for assistive
/// technology, and says so when it has no values.
///
/// ```ignore
/// let posts = Trend::count(Post::query(), Post::created_at).per(Interval::Day).last(30).await?;
/// ChartWidget::line().trend("Posts", &posts)
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChartWidget(schema::Chart);

impl ChartWidget {
    /// A chart of the type `chart_type`, with no data.
    pub fn new(chart_type: ChartType) -> Self {
        Self(schema::Chart {
            chart_type,
            ..schema::Chart::default()
        })
    }

    /// A line chart.
    pub fn line() -> Self {
        Self::new(ChartType::Line)
    }

    /// A bar chart.
    pub fn bar() -> Self {
        Self::new(ChartType::Bar)
    }

    /// An area chart.
    pub fn area() -> Self {
        Self::new(ChartType::Area)
    }

    /// A pie chart of the first dataset, a slice per label.
    pub fn pie() -> Self {
        Self::new(ChartType::Pie)
    }

    /// A doughnut chart of the first dataset, a slice per label.
    pub fn doughnut() -> Self {
        Self::new(ChartType::Doughnut)
    }

    /// The labels of the values, along the axis or of the slices.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Adds a dataset, with a value per label.
    pub fn dataset(mut self, dataset: Dataset) -> Self {
        self.0.datasets.push(dataset.0);
        self
    }

    /// Adds `trend`'s values as a dataset labelled `label`, and labels the values with its buckets'
    /// dates.
    pub fn trend(self, label: impl Into<String>, trend: &[TrendValue]) -> Self {
        self.labels(trend.iter().map(|value| value.date.clone()))
            .dataset(Dataset::new(label, trend.iter().map(|value| value.aggregate)))
    }
}

impl sealed::Sealed for ChartWidget {}

impl WidgetContent for ChartWidget {
    const COMPONENT: &'static str = "ChartWidget";

    fn into_data(self) -> laravel::Result<Data> {
        Data::json(self.0)
    }
}

/// A series of a [`ChartWidget`]: its label, and its values, one per label of the chart.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dataset(schema::ChartDataset);

impl Dataset {
    /// A series named `label`, of the values `data`, one for each of the chart's labels.
    pub fn new(label: impl Into<String>, data: impl IntoIterator<Item = f64>) -> Self {
        Self(schema::ChartDataset {
            label: label.into(),
            data: data.into_iter().collect(),
            color: None,
        })
    }

    /// Its color, rather than the next of the theme's chart colors.
    pub fn color(mut self, color: Color) -> Self {
        self.0.color = Some(color);
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::widgets::widget::DataKind;

    #[test]
    fn a_trend_gives_a_chart_its_labels_and_a_dataset() {
        let trend = [
            TrendValue {
                date: "2026-12-01".into(),
                aggregate: 2.0,
            },
            TrendValue {
                date: "2026-12-02".into(),
                aggregate: 0.0,
            },
        ];
        let chart = ChartWidget::bar()
            .trend("Posts", &trend)
            .dataset(Dataset::new("Comments", [1.0, 4.0]).color(Color::Info));
        let DataKind::Json(data) = chart.into_data().unwrap().0 else {
            unreachable!("a chart isn't a table");
        };
        assert_eq!(
            data,
            json!({
                "type": "bar",
                "labels": ["2026-12-01", "2026-12-02"],
                "datasets": [
                    { "label": "Posts", "data": [2.0, 0.0] },
                    { "label": "Comments", "data": [1.0, 4.0], "color": "info" },
                ],
            })
        );
    }
}
