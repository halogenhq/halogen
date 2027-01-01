use serde::Serialize;
use serde::de::DeserializeOwned;

use super::aggregate::{PartitionValue, TrendValue};
use super::stats::{EmptyState, ListLink, ListUrl};
use super::widget::{Data, DataKind, WidgetContent, sealed};
use crate::ModelResource;
use crate::i18n::Label;
use crate::icon_nodes;
use crate::options::HasOptions;
use crate::schema::{self, ChartType, Color, Curve, NumberFormat};

/// A widget's chart: a line, bar, area, pie, doughnut, radar, polar area, scatter or bubble chart
/// of one or more datasets, with a value of each per label, or for a scatter or bubble chart, with
/// points. The page also offers it as a table of the same values, for assistive technology, and
/// says so when it has no values.
///
/// ```ignore
/// let posts = Trend::of(Post::query(), Post::created_at).per(Interval::Week).last(8).count().await?;
/// ChartWidget::bar().trend("Posts", &posts)
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ChartWidget {
    chart: schema::Chart,
    // Those of each dataset, which the panel opens for the user as it reads the chart's data.
    #[serde(skip)]
    links: Vec<Vec<Option<ListLink>>>,
}

/// A chart's filter: a type whose every value is an option, such as an enum with
/// `#[derive(HasOptions)]`, whose serde name the query string carries. A chart shows the one that
/// [`Context::chart_filter`](super::Context::chart_filter) reads, which is the type's default
/// until the viewer picks another.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't filter a chart",
    label = "a chart's filter is an enum of its options",
    note = "derive `HasLabel`, `HasOptions`, `Default`, `Serialize` and `Deserialize` on a unit-only enum"
)]
pub trait ChartFilter: HasOptions + Default + Serialize + DeserializeOwned + Send + Sync {}

impl<T: HasOptions + Default + Serialize + DeserializeOwned + Send + Sync> ChartFilter for T {}

pub(crate) fn filter_value<F: Serialize>(value: &F) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(text)) => text,
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

impl ChartWidget {
    pub(crate) fn into_schema(self) -> schema::Chart {
        self.chart
    }

    pub(super) fn into_parts(self) -> (schema::Chart, Vec<Vec<Option<ListLink>>>) {
        (self.chart, self.links)
    }

    /// A chart of the type `chart_type`, with no data.
    pub fn new(chart_type: ChartType) -> Self {
        Self {
            chart: schema::Chart {
                chart_type,
                ..schema::Chart::default()
            },
            links: Vec::new(),
        }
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

    /// A radar chart: a spoke per label, and a polygon per dataset.
    pub fn radar() -> Self {
        Self::new(ChartType::Radar)
    }

    /// A polar area chart of the first dataset: a slice of the same angle per label, whose length is
    /// its value.
    pub fn polar_area() -> Self {
        Self::new(ChartType::PolarArea)
    }

    /// A scatter chart of the datasets' points, each built with [`Dataset::points`].
    pub fn scatter() -> Self {
        Self::new(ChartType::Scatter)
    }

    /// A bubble chart of the datasets' points, each built with [`Dataset::bubbles`].
    pub fn bubble() -> Self {
        Self::new(ChartType::Bubble)
    }

    /// The labels of the values, along the axis, around a radar or of the slices.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.chart.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Adds a dataset, with a value per label or with points.
    pub fn dataset(mut self, dataset: Dataset) -> Self {
        self.chart.datasets.push(dataset.dataset);
        self.links.push(dataset.links);
        self
    }

    /// Adds `trend`'s values as a dataset labelled `label`, and labels the values with its buckets,
    /// which the renderer writes in the page's locale. The bucket still in progress, such as today's,
    /// is marked as such.
    pub fn trend(mut self, label: impl Into<Label>, trend: &[TrendValue]) -> Self {
        self.chart.interval = trend.first().map(|value| value.interval);
        self.chart.partial = trend.last().is_some_and(|value| value.partial);
        self.labels(trend.iter().map(TrendValue::label)).dataset(Dataset {
            links: trend.iter().map(|value| value.link.clone()).collect(),
            ..Dataset::new(label, trend.iter().map(|value| value.aggregate))
        })
    }

    /// Adds `partition`'s values as a dataset labelled `label`, and labels the values with its
    /// groups' labels.
    pub fn partition(self, label: impl Into<Label>, partition: &[PartitionValue]) -> Self {
        self.labels(partition.iter().map(|value| value.label.clone()))
            .dataset(Dataset {
                links: partition.iter().map(|value| value.link.clone()).collect(),
                ..Dataset::new(label, partition.iter().map(|value| value.aggregate))
            })
    }

    /// Stacks the datasets' values on each other, as the parts of a whole, rather than side by side.
    pub fn stacked(mut self) -> Self {
        self.chart.stacked = true;
        self
    }

    /// Lays a bar chart on its side, with the labels down the side and the bars across.
    pub fn horizontal(mut self) -> Self {
        self.chart.horizontal = true;
        self
    }

    /// Writes the value axis's numbers, and the values in the tooltip and the table, as `format`
    /// says, such as an amount of money or in their short form.
    pub fn y_axis(mut self, format: NumberFormat) -> Self {
        self.chart.y_axis = Some(format);
        self
    }

    /// Writes the buckets' dates and the values in the BCP 47 locale `locale`, such as `"vi-VN"`,
    /// rather than in the page's formatting locale, as for figures that their readers know in one
    /// country's form. A [`y_axis`](Self::y_axis) format's own `locale` comes first for the values.
    ///
    /// # Panics
    ///
    /// When `locale` isn't a BCP 47 language tag.
    #[track_caller]
    pub fn locale(mut self, locale: &str) -> Self {
        let tag = match crate::i18n::tag_of(locale) {
            Ok(tag) => tag,
            Err(problem) => panic!("the chart's locale: {problem}"),
        };
        self.chart.locale = Some(tag);
        self
    }

    /// Lets the drawing grow no taller than `pixels`.
    pub fn max_height(mut self, pixels: u32) -> Self {
        self.chart.max_height = Some(pixels);
        self
    }

    /// Lets the viewer collapse the drawing, leaving its table of values.
    pub fn collapsible(mut self) -> Self {
        self.chart.collapsible = true;
        self
    }

    /// How a line or an area joins its values: straight unless set, as counts need, since a curve
    /// suggests values between them that never happened.
    pub fn curve(mut self, curve: Curve) -> Self {
        self.chart.curve = curve;
        self
    }

    /// Offers the options of `F` above the chart, with `selected` picked: the value that
    /// [`Context::chart_filter`](super::Context::chart_filter) read, each labelled in the request's
    /// locale. Picking another reloads the chart with it.
    pub fn filter<F: ChartFilter>(mut self, selected: &F) -> Self {
        self.chart.filter = Some(schema::ChartFilter {
            value: filter_value(selected),
            options: F::options()
                .into_iter()
                .map(|(value, label)| schema::ChartFilterOption {
                    value: filter_value(&value),
                    label: label.text(),
                })
                .collect(),
        });
        self
    }

    /// What shows in the drawing's place when the chart has no values.
    pub fn empty_state(mut self, empty_state: EmptyState) -> Self {
        self.chart.empty_state = Some(empty_state.into_schema());
        self
    }
}

impl sealed::Sealed for ChartWidget {}

impl WidgetContent for ChartWidget {
    const COMPONENT: &'static str = "ChartWidget";

    const WHEN_VISIBLE: bool = true;

    fn into_data(mut self) -> laravel::Result<Data> {
        self.chart.icon_nodes = icon_nodes::of(&self.chart.empty_state);
        Ok(Data(DataKind::Chart(Box::new(self))))
    }
}

/// A series of a [`ChartWidget`]: its label, and its values, one per label of the chart, or its
/// points.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dataset {
    dataset: schema::ChartDataset,
    links: Vec<Option<ListLink>>,
}

impl Dataset {
    fn of(dataset: schema::ChartDataset) -> Self {
        Self {
            dataset,
            links: Vec::new(),
        }
    }

    /// A series named `label`, of the values `data`, one for each of the chart's labels.
    pub fn new(label: impl Into<Label>, data: impl IntoIterator<Item = f64>) -> Self {
        Self::of(schema::ChartDataset {
            label: label.into().text(),
            data: data.into_iter().collect(),
            ..schema::ChartDataset::default()
        })
    }

    /// A scatter chart's series named `label`, of its points, each `(x, y)`.
    pub fn points(label: impl Into<Label>, points: impl IntoIterator<Item = (f64, f64)>) -> Self {
        Self::of(schema::ChartDataset {
            label: label.into().text(),
            points: points
                .into_iter()
                .map(|(x, y)| schema::ChartPoint { x, y, r: None })
                .collect(),
            ..schema::ChartDataset::default()
        })
    }

    /// A bubble chart's series named `label`, of its bubbles, each `(x, y, size)`.
    pub fn bubbles(label: impl Into<Label>, bubbles: impl IntoIterator<Item = (f64, f64, f64)>) -> Self {
        Self::of(schema::ChartDataset {
            label: label.into().text(),
            points: bubbles
                .into_iter()
                .map(|(x, y, r)| schema::ChartPoint { x, y, r: Some(r) })
                .collect(),
            ..schema::ChartDataset::default()
        })
    }

    /// Its color, rather than the next of the theme's chart colors.
    pub fn color(mut self, color: Color) -> Self {
        self.dataset.color = Some(color);
        self
    }

    /// The list of the records behind each value or point, in their order, `None` for one without a
    /// list. The table of values links to those that the user may see, for numbers that no
    /// [`Trend`](super::Trend) or [`Partition`](super::Partition) reads, whose `url_with` links them.
    pub fn urls<R: ModelResource>(mut self, urls: impl IntoIterator<Item = impl Into<Option<ListUrl<R>>>>) -> Self {
        self.links = urls.into_iter().map(|url| url.into().map(ListUrl::into_link)).collect();
        self
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::civil::date;
    use laravel::time::tz::TimeZone;
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::i18n::Label;
    use crate::options::HasLabel;
    use crate::schema::Interval;
    use crate::widgets::widget::DataKind;

    fn data(chart: ChartWidget) -> serde_json::Value {
        let DataKind::Chart(chart) = chart.into_data().unwrap().0 else {
            unreachable!("a chart is one");
        };
        serde_json::to_value(chart).unwrap()
    }

    #[test]
    fn a_trend_gives_a_chart_its_buckets_and_a_dataset() {
        let week = |day, aggregate, partial| TrendValue {
            start: date(2026, 11, day).to_zoned_datetime(TimeZone::UTC).unwrap(),
            interval: Interval::Week,
            aggregate,
            partial,
            link: None,
        };
        let chart = ChartWidget::bar()
            .trend("Posts", &[week(23, 2.0, false), week(30, 0.0, true)])
            .dataset(Dataset::new("Comments", [1.0, 4.0]).color(Color::Info))
            .stacked();
        assert_eq!(
            data(chart),
            json!({
                "type": "bar",
                "labels": ["2026-11-23", "2026-11-30"],
                "datasets": [
                    { "label": "Posts", "data": [2.0, 0.0] },
                    { "label": "Comments", "data": [1.0, 4.0], "color": "info" },
                ],
                "interval": "week",
                "partial": true,
                "stacked": true,
            })
        );
    }

    #[test]
    fn a_partition_labels_its_slices() {
        let chart = ChartWidget::doughnut().partition(
            "Posts",
            &[PartitionValue::new("Rust", 3.0), PartitionValue::new("Web", 1.0)],
        );
        assert_eq!(
            data(chart),
            json!({
                "type": "doughnut",
                "labels": ["Rust", "Web"],
                "datasets": [{ "label": "Posts", "data": [3.0, 1.0] }],
            })
        );
    }

    #[test]
    fn a_scatter_chart_plots_points_and_a_bubble_chart_sizes_them() {
        let scatter = ChartWidget::scatter().dataset(Dataset::points("Posts", [(1.0, 2.0)]));
        assert_eq!(
            data(scatter)["datasets"],
            json!([{ "label": "Posts", "points": [{ "x": 1.0, "y": 2.0 }] }])
        );
        let bubble = ChartWidget::bubble().dataset(Dataset::bubbles("Posts", [(1.0, 2.0, 5.0)]));
        assert_eq!(
            data(bubble)["datasets"],
            json!([{ "label": "Posts", "points": [{ "x": 1.0, "y": 2.0, "r": 5.0 }] }])
        );
    }

    #[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Period {
        #[default]
        LastYear,
        AllTime,
    }

    impl HasLabel for Period {
        fn label(&self) -> Label {
            match self {
                Self::LastYear => "Last year".into(),
                Self::AllTime => "All time".into(),
            }
        }
    }

    impl HasOptions for Period {
        const VALUES: &'static [Self] = &[Self::LastYear, Self::AllTime];
    }

    #[test]
    fn a_chart_offers_its_filters_options_by_their_serde_names() {
        let chart = ChartWidget::area()
            .filter(&Period::AllTime)
            .curve(Curve::Step)
            .y_axis(NumberFormat {
                compact: true,
                ..NumberFormat::default()
            })
            .max_height(240)
            .collapsible()
            .horizontal();
        assert_eq!(
            data(chart),
            json!({
                "type": "area",
                "labels": [],
                "datasets": [],
                "filter": {
                    "value": "all_time",
                    "options": [
                        { "value": "last_year", "label": "Last year" },
                        { "value": "all_time", "label": "All time" },
                    ],
                },
                "curve": "step",
                "yAxis": { "compact": true },
                "maxHeight": 240,
                "collapsible": true,
                "horizontal": true,
            })
        );
    }

    #[test]
    fn a_chart_pins_its_locale() {
        assert_eq!(data(ChartWidget::line().locale("vi-VN"))["locale"], json!("vi-VN"));
        assert!(data(ChartWidget::line()).get("locale").is_none());
    }

    #[test]
    #[should_panic(expected = "the chart's locale: \"en_US_US\" isn't a BCP 47 language tag")]
    fn a_charts_locale_is_a_language_tag() {
        let _ = ChartWidget::line().locale("en_US_US");
    }
}
