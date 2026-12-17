use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::PanelUser;
use crate::Resource;
use crate::ai::Operation;
use crate::ai::tools::{Refusal, Toolbox};
use crate::http::handlers::resources::member_record_view;
use crate::records::{ListQuery, ResourceError};
use crate::resource::engine::aggregates::{Aggregated, Aggregation, Split};
use crate::schema::{
    self, NumberFormat, Screen, ScreenAggregate, ScreenChart, ScreenChartType, ScreenInterval, ScreenPart,
    ScreenPartData, ScreenRecord, ScreenStat, ScreenStats,
};
use crate::widgets::{ChartWidget, Function};

/// The most parts that a screen holds.
pub const MAX_PARTS: usize = 12;

/// The most figures that a stats part holds.
pub const MAX_FIGURES: usize = 6;

/// A screen's part as its viewer sees it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Resolved {
    /// Text between the others.
    Text(String),
    /// What its query reads, with the figures that the model gets.
    Data(ScreenPartData, Vec<Figure>),
}

/// A value that a part shows, as the model reads it: a stat, a bucket or a group, with the number
/// format that the renderer gives it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Figure {
    pub(crate) label: String,
    pub(crate) value: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) format: Option<NumberFormat>,
}

/// What a screen names that its viewer can't read, each fault under its path, such as
/// `parts[1].date`, in the order of the parts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Faults(Vec<Fault>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Fault {
    path: String,
    message: String,
}

impl Faults {
    pub(crate) fn add(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.0.push(Fault {
            path: path.into(),
            message: message.into(),
        });
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    // Whether the part at `path` has a fault.
    pub(crate) fn holds_part(&self, path: &str) -> bool {
        self.0
            .iter()
            .any(|fault| fault.path == path || fault.path.starts_with(&format!("{path}.")))
    }
}

/// Each part of `screen` for the toolbox's user, through the reads that `list-records` passes, or
/// the faults of the parts that they can't read.
pub(crate) async fn resolve<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    screen: &Screen,
) -> laravel::Result<(Vec<Option<Resolved>>, Faults)> {
    let mut faults = Faults::default();
    if screen.parts.len() > MAX_PARTS {
        faults.add("parts", format!("A screen holds {MAX_PARTS} parts at most."));
        return Ok((Vec::new(), faults));
    }
    let mut parts = Vec::with_capacity(screen.parts.len());
    for (index, part) in screen.parts.iter().enumerate() {
        parts.push(self::part(toolbox, part, &format!("parts[{index}]"), &mut faults).await?);
    }
    Ok((parts, faults))
}

/// The part of `screen` at `index` for the toolbox's user, `None` when it has a fault or none is there.
pub(crate) async fn resolve_part<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    screen: &Screen,
    index: usize,
) -> laravel::Result<Option<Resolved>> {
    let Some(part) = screen.parts.get(index).filter(|_| screen.parts.len() <= MAX_PARTS) else {
        return Ok(None);
    };
    let mut faults = Faults::default();
    let resolved = self::part(toolbox, part, &format!("parts[{index}]"), &mut faults).await?;
    Ok(resolved.filter(|_| faults.is_empty()))
}

async fn part<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenPart,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    match part {
        ScreenPart::Text(text) => Ok(Some(Resolved::Text(text.text.clone()))),
        ScreenPart::Stats(stats) => self::stats(toolbox, stats, path, faults).await,
        ScreenPart::Chart(chart) => self::chart(toolbox, chart, path, faults).await,
        ScreenPart::Record(record) => self::record(toolbox, record, path, faults).await,
        ScreenPart::Table(_) | ScreenPart::Widget(_) => {
            faults.add(format!("{path}.type"), "This part's type isn't open to screens.");
            Ok(None)
        }
    }
}

async fn stats<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenStats,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    if part.stats.is_empty() || part.stats.len() > MAX_FIGURES {
        faults.add(
            format!("{path}.stats"),
            format!("A stats part holds 1 to {MAX_FIGURES} figures."),
        );
        return Ok(None);
    }
    let (mut stats, mut figures) = (Vec::new(), Vec::new());
    for (index, stat) in part.stats.iter().enumerate() {
        let at = format!("{path}.stats[{index}]");
        if let Some((value, comparison, format)) = self::stat(toolbox, stat, &at, faults).await? {
            figures.push(Figure {
                label: stat.label.clone(),
                value: value.clone(),
                format: format.clone(),
            });
            stats.push(schema::Stat {
                label: stat.label.clone(),
                value,
                numeric: format,
                comparison,
                ..schema::Stat::default()
            });
        }
    }
    let stats = schema::StatsOverview {
        stats,
        ..schema::StatsOverview::default()
    };
    let data = ScreenPartData::Stats(schema::ScreenStatsData { stats: Box::new(stats) });
    Ok(Some(Resolved::Data(data, figures)))
}

async fn stat<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    stat: &ScreenStat,
    at: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<(Value, Option<schema::StatComparison>, Option<NumberFormat>)>> {
    let split = match (&stat.date, stat.days) {
        (Some(date), days) => Split::Recent {
            date: date.clone(),
            days: days.unwrap_or(30),
        },
        (None, Some(_)) => {
            faults.add(
                format!("{at}.days"),
                "`days` compares the days of a `date`: name the date column.",
            );
            return Ok(None);
        }
        (None, None) => Split::Whole,
    };
    let aggregation = Aggregation {
        function: function(stat.aggregate),
        column: stat.column.clone(),
        split,
    };
    let query = ListQuery {
        read: stat.read.clone(),
        search: stat.search.clone(),
        filters: stat.filters.clone(),
        ..ListQuery::default()
    };
    let read = Read {
        resource: &stat.resource,
        parent: stat.parent.as_ref(),
        query,
    };
    Ok(match aggregate(toolbox, read, aggregation, at, faults).await? {
        Some((Aggregated::Figure { value, comparison }, _, format)) => Some((value, comparison, format)),
        _ => None,
    })
}

async fn chart<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    chart: &ScreenChart,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    let split = match (&chart.date, &chart.by) {
        (Some(date), None) => Split::Time {
            date: date.clone(),
            interval: interval(chart.interval.unwrap_or_default()),
            last: chart.last.unwrap_or(30),
        },
        (None, Some(by)) => Split::Values { by: by.clone() },
        (Some(_), Some(_)) => {
            faults.add(path, "A chart is over a `date` or `by` a column, not both.");
            return Ok(None);
        }
        (None, None) => {
            faults.add(
                path,
                "A chart needs a `date` to bucket the records by, or a column to group them `by`.",
            );
            return Ok(None);
        }
    };
    let aggregation = Aggregation {
        function: function(chart.aggregate),
        column: chart.column.clone(),
        split,
    };
    let query = ListQuery {
        read: chart.read.clone(),
        search: chart.search.clone(),
        filters: chart.filters.clone(),
        ..ListQuery::default()
    };
    let read = Read {
        resource: &chart.resource,
        parent: chart.parent.as_ref(),
        query,
    };
    let Some((aggregated, resource, format)) = aggregate(toolbox, read, aggregation, path, faults).await? else {
        return Ok(None);
    };
    let label = chart
        .heading
        .clone()
        .unwrap_or_else(|| resource.identity().plural_model_label());
    let drawing = match chart.chart {
        ScreenChartType::Line => ChartWidget::line(),
        ScreenChartType::Bar => ChartWidget::bar(),
        ScreenChartType::Area => ChartWidget::area(),
        ScreenChartType::Pie => ChartWidget::pie(),
    };
    let (drawing, figures) = match aggregated {
        Aggregated::Trend(buckets) => {
            let figures = buckets
                .iter()
                .map(|bucket| Figure {
                    label: bucket.label(),
                    value: Value::from(bucket.aggregate),
                    format: format.clone(),
                })
                .collect();
            (drawing.trend(label, &buckets), figures)
        }
        Aggregated::Groups(groups) => {
            let figures = groups
                .iter()
                .map(|group| Figure {
                    label: group.label.clone(),
                    value: Value::from(group.aggregate),
                    format: format.clone(),
                })
                .collect();
            (drawing.partition(label, &groups), figures)
        }
        Aggregated::Figure { .. } => return Ok(None),
    };
    let drawing = match format.clone() {
        Some(format) => drawing.y_axis(format),
        None => drawing,
    };
    let data = ScreenPartData::Chart(schema::ScreenChartData {
        chart: Box::new(drawing.into_schema()),
    });
    Ok(Some(Resolved::Data(data, figures)))
}

// The record as its View page shows it in a modal, past the gates of `get-record`.
async fn record<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenRecord,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    let parent = part.parent.as_ref().map(key_text);
    let resource = match toolbox.reached(&part.resource, parent, Operation::Read).await {
        Ok(resource) => resource,
        Err(refusal) => {
            faults.add(format!("{path}.resource"), refused(refusal)?);
            return Ok(None);
        }
    };
    let key = key_text(&part.key);
    match member_record_view(toolbox.panel, toolbox.user, &resource, &key).await {
        Ok(view) => {
            let data = ScreenPartData::Record(schema::ScreenRecordData { record: Box::new(view) });
            Ok(Some(Resolved::Data(data, Vec::new())))
        }
        Err(error) if matches!(error.status().as_u16(), 403 | 404) => {
            faults.add(format!("{path}.key"), "No such record, or none that you may read.");
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

// A key as a client sends it, text or a number, as text.
fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

// What a part reads of a resource: its slug, its parent's key for a nested one, and its list's query.
struct Read<'a> {
    resource: &'a str,
    parent: Option<&'a Value>,
    query: ListQuery,
}

type Aggregate<U> = (Aggregated, Arc<dyn Resource<U>>, Option<NumberFormat>);

// `aggregation` over what `read` names, past the gates of `list-records`, with the number format of the column that it
// computes over. What the viewer can't read is a fault under `at`.
async fn aggregate<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    read: Read<'_>,
    aggregation: Aggregation,
    at: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Aggregate<U>>> {
    let parent = read.parent.map(key_text);
    let resource = match toolbox.reached(read.resource, parent, Operation::List).await {
        Ok(resource) => resource,
        Err(refusal) => {
            faults.add(format!("{at}.resource"), refused(refusal)?);
            return Ok(None);
        }
    };
    let format = aggregation
        .column
        .as_deref()
        .and_then(|column| number_format(&*resource, column));
    match toolbox.records(&*resource).aggregate(read.query, aggregation).await {
        Ok(aggregated) => Ok(Some((aggregated, resource, format))),
        Err(ResourceError::Invalid(invalid)) => {
            for (field, messages) in invalid.errors() {
                for message in messages {
                    faults.add(format!("{at}.{field}"), message.clone());
                }
            }
            Ok(None)
        }
        Err(error) => {
            faults.add(at, refused(error.into())?);
            Ok(None)
        }
    }
}

// The words that the model reads of a refusal, or the application's own failure.
fn refused(refusal: Refusal) -> laravel::Result<String> {
    match refusal {
        Refusal::Tool(error) => Ok(error.message),
        Refusal::StepUp(_) => Ok("These records need an access that this conversation doesn't hold.".to_owned()),
        Refusal::Internal(error) => Err(error),
    }
}

// The format that the resource's table gives the column `name`'s numbers, such as an amount in a currency.
fn number_format<U>(resource: &dyn Resource<U>, name: &str) -> Option<NumberFormat> {
    let table = resource.schema().declared().table;
    let column = table.columns.into_iter().find(|column| column.name == name)?;
    serde_json::from_value(column.props.get("numeric")?.clone()).ok()
}

fn function(aggregate: ScreenAggregate) -> Function {
    match aggregate {
        ScreenAggregate::Count => Function::Count,
        ScreenAggregate::Sum => Function::Sum,
        ScreenAggregate::Avg => Function::Avg,
        ScreenAggregate::Min => Function::Min,
        ScreenAggregate::Max => Function::Max,
    }
}

fn interval(interval: ScreenInterval) -> schema::Interval {
    match interval {
        ScreenInterval::Day => schema::Interval::Day,
        ScreenInterval::Week => schema::Interval::Week,
        ScreenInterval::Month => schema::Interval::Month,
        ScreenInterval::Year => schema::Interval::Year,
    }
}
