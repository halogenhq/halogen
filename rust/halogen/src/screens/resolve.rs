use std::any::TypeId;
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::PanelUser;
use crate::Resource;
use crate::ai::Operation;
use crate::ai::tools::{Refusal, Toolbox};
use crate::offered::unread_column;
use crate::records::{ExposedSchema, ListQuery, MAX_PER_PAGE, ResourceError};
use crate::resource::engine::aggregates::{Aggregated, Aggregation, Split};
use crate::resource::member_record_view;
use crate::schema::{
    self, NumberFormat, Screen, ScreenAggregate, ScreenChart, ScreenChartType, ScreenInterval, ScreenPart,
    ScreenPartData, ScreenRecord, ScreenStat, ScreenStats, ScreenTable, ScreenWidget,
};
use crate::table::FilterValue;
use crate::widgets::{
    ChartWidget, Function, GroupRow, OTHER, PartitionValue, TableDefaults, other, ranked, table_page,
};

/// A screen's part as its viewer sees it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Resolved {
    /// Text between the others.
    Text(String),
    /// What its query reads, with the figures that the model gets.
    Data {
        data: ScreenPartData,
        figures: Vec<Figure>,
        /// The list that a table's **Open the list** leads to, with its query.
        list_url: Option<String>,
        /// The component that draws a host's widget.
        component: Option<&'static str>,
    },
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
    // Those of a refused read, whose fields go under `path`.
    pub(super) fn refuse(&mut self, path: &str, error: ResourceError) -> laravel::Result<()> {
        match error {
            ResourceError::Invalid(invalid) => {
                for (field, messages) in invalid.errors() {
                    for message in messages {
                        self.add(format!("{path}.{field}"), message.clone());
                    }
                }
            }
            error => self.add(path, refused(error.into())?),
        }
        Ok(())
    }

    pub(crate) fn add(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.0.push(Fault {
            path: path.into(),
            message: message.into(),
        });
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|fault| (fault.path.as_str(), fault.message.as_str()))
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
    let mut faults = super::bounds::faults(screen);
    if !faults.is_empty() {
        return Ok((Vec::new(), faults));
    }
    let mut parts = Vec::with_capacity(screen.parts.len());
    for (index, part) in screen.parts.iter().enumerate() {
        parts.push(self::part(toolbox, part, &format!("parts[{index}]"), "", &mut faults).await?);
    }
    Ok((parts, faults))
}

/// The part of `screen` at `index` for the toolbox's user, `None` when it has a fault or none is there.
pub(crate) async fn resolve_part<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    screen: &Screen,
    index: usize,
    query: &str,
) -> laravel::Result<Option<Resolved>> {
    let Some(part) = screen
        .parts
        .get(index)
        .filter(|_| super::bounds::faults(screen).is_empty())
    else {
        return Ok(None);
    };
    let mut faults = Faults::default();
    let resolved = self::part(toolbox, part, &format!("parts[{index}]"), query, &mut faults).await?;
    Ok(resolved.filter(|_| faults.is_empty()))
}

// A table's data answers `query`, the table widget's query string, over the part's own.
async fn part<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenPart,
    path: &str,
    query: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    match part {
        ScreenPart::Text(text) => Ok(Some(Resolved::Text(text.text.clone()))),
        ScreenPart::Stats(stats) => self::stats(toolbox, stats, path, faults).await,
        ScreenPart::Chart(chart) => self::chart(toolbox, chart, path, faults).await,
        ScreenPart::Record(record) => self::record(toolbox, record, path, faults).await,
        ScreenPart::Table(table) => self::table(toolbox, table, path, query, faults).await,
        ScreenPart::Widget(widget) => self::widget(toolbox, widget, path, query, faults).await,
    }
}

pub(super) async fn stats<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenStats,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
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
    Ok(Some(Resolved::Data {
        data,
        figures,
        list_url: None,
        component: None,
    }))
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
        tab: stat.tab.clone(),
        lens: stat.lens.clone(),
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

// What a chart over a date names, with no default: the model says how it buckets the records and how far back.
const INTERVAL: &str = "A chart over a date takes an `interval`: day, week, month or year.";
const LAST: &str = "A chart over a date takes `last`: how many buckets it covers, up to today's.";

async fn chart<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    chart: &ScreenChart,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    let split = match (&chart.date, &chart.by) {
        (Some(date), None) => {
            if chart.interval.is_none() {
                faults.add(format!("{path}.interval"), INTERVAL);
            }
            if chart.last.is_none() {
                faults.add(format!("{path}.last"), LAST);
            }
            let (Some(every), Some(last)) = (chart.interval, chart.last) else {
                return Ok(None);
            };
            Split::Time {
                date: date.clone(),
                interval: interval(every),
                last,
            }
        }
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
        tab: chart.tab.clone(),
        lens: chart.lens.clone(),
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
        Aggregated::Related { related, groups } => {
            let Some(groups) =
                named_by_related(toolbox, related, groups, function(chart.aggregate), path, faults).await?
            else {
                return Ok(None);
            };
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
    Ok(Some(Resolved::Data {
        data,
        figures,
        list_url: None,
        component: None,
    }))
}

// The resource's table, past the gates and the whitelist of `list-records`, with the columns that it names, which pages,
// sorts, searches and filters in place.
async fn table<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenTable,
    path: &str,
    query: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    let parent = part.parent.as_ref().map(key_text);
    let is_nested = parent.is_some();
    let resource = match toolbox.reached(&part.resource, parent, Operation::List).await {
        Ok(resource) => resource,
        Err(refusal) => {
            faults.add(format!("{path}.resource"), refused(refusal)?);
            return Ok(None);
        }
    };
    let (lens, schema) = match toolbox.records(&*resource).checked(list_query(part)).await {
        Ok(checked) => checked,
        Err(error) => {
            faults.refuse(path, error)?;
            return Ok(None);
        }
    };
    for (index, column) in part.columns.iter().enumerate() {
        if !schema.columns.iter().any(|name| name == column) {
            faults.add(
                format!("{path}.columns[{index}]"),
                unread_column(column, &schema.columns),
            );
        }
    }
    if faults.holds_part(path) {
        return Ok(None);
    }
    let shown = lens.as_ref().unwrap_or(&resource);
    let per_page = part.per_page.map(|asked| page_size(&schema, u64::from(asked)));
    let own = own_query(part, per_page);
    let defaults = TableDefaults::of_screen(shown.identity().model(), part.columns.clone());
    let page = table_page(toolbox.panel, toolbox.user, &**shown, defaults, &over(&own, query)).await?;
    let count = page
        .records
        .get("total")
        .cloned()
        .unwrap_or_else(|| Value::from(page.records["data"].as_array().map_or(0, Vec::len)));
    let figures = vec![Figure {
        label: shown.identity().plural_model_label(),
        value: count,
        format: None,
    }];
    let list_url = (!is_nested).then(|| {
        let list = format!("{}/{}", toolbox.panel.base_path(), shown.identity().slug());
        if own.is_empty() { list } else { format!("{list}?{own}") }
    });
    let data = ScreenPartData::Table(schema::ScreenTableData {
        table: Box::new(serde_json::from_value(serde_json::to_value(page)?)?),
    });
    Ok(Some(Resolved::Data {
        data,
        figures,
        list_url,
        component: None,
    }))
}

pub(super) fn list_query(part: &ScreenTable) -> ListQuery {
    ListQuery {
        tab: part.tab.clone(),
        lens: part.lens.clone(),
        search: part.search.clone(),
        filters: part.filters.clone(),
        sort: part.sort.clone(),
        group: part.group.clone(),
        per_page: part.per_page.map(u64::from),
        ..ListQuery::default()
    }
}

// The part's query as its list's query string, whose address names a lens.
pub(super) fn own_query(part: &ScreenTable, per_page: Option<u64>) -> String {
    let mut query = form_urlencoded::Serializer::new(String::new());
    let pairs = [
        ("tab", part.tab.as_ref()),
        ("search", part.search.as_ref()),
        ("sort", part.sort.as_ref()),
        ("group", part.group.as_ref()),
    ];
    for (name, value) in pairs {
        if let Some(value) = value {
            query.append_pair(name, value);
        }
    }
    if let Some(per_page) = per_page {
        query.append_pair("per_page", &per_page.to_string());
    }
    for (name, value) in &part.filters {
        if let Some(value) = FilterValue::from_json(value) {
            for (key, value) in value.query_pairs(&format!("filter[{name}]")) {
                query.append_pair(&key, &value);
            }
        }
    }
    query.finish()
}

// The page size of a table that the viewer pages on: the largest up to `asked` that the list offers, or its smallest.
pub(super) fn page_size(schema: &ExposedSchema, asked: u64) -> u64 {
    let offered = || schema.page_sizes.iter().copied();
    let wanted = asked.clamp(1, MAX_PER_PAGE);
    let within = offered().filter(|&size| size <= wanted).max();
    within.or_else(|| offered().min()).unwrap_or(wanted)
}

// `asked`, the table's own query string as the viewer pages, sorts, searches and filters it, over `own`: a key that it
// sends takes the place of the part's, and a filter of its own all of the part's filters.
fn over(own: &str, asked: &str) -> String {
    let keys: Vec<String> = form_urlencoded::parse(asked.as_bytes())
        .map(|(key, _)| key.into_owned())
        .collect();
    let filters = keys.iter().any(|key| key.starts_with("filter["));
    let mut query = form_urlencoded::Serializer::new(String::new());
    for (key, value) in form_urlencoded::parse(own.as_bytes()) {
        let replaced = if key.starts_with("filter[") {
            filters
        } else {
            keys.iter().any(|asked| *asked == key)
        };
        if !replaced {
            query.append_pair(&key, &value);
        }
    }
    for (key, value) in form_urlencoded::parse(asked.as_bytes()) {
        query.append_pair(&key, &value);
    }
    query.finish()
}

// A widget that the assistant offers, with its typed filters, which its own visibility shows to the user or not.
async fn widget<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenWidget,
    path: &str,
    query: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Resolved>> {
    let unknown = format!("No widget `{}` is open to you.", part.widget);
    let Some(widget) = toolbox
        .panel
        .ai
        .assistant
        .as_ref()
        .and_then(|assistant| assistant.offered_widget(&part.widget))
    else {
        faults.add(format!("{path}.widget"), unknown);
        return Ok(None);
    };
    let panel = crate::panel::current::<U>().await?;
    let user = toolbox.user.clone();
    match widget
        .lone_data(panel, user, part.filters.clone(), query.to_owned())
        .await
    {
        Ok(Some(data)) => Ok(Some(Resolved::Data {
            data: ScreenPartData::Widget(schema::ScreenWidgetData { data }),
            figures: Vec::new(),
            list_url: None,
            component: Some(widget.component()),
        })),
        Ok(None) => {
            faults.add(format!("{path}.widget"), unknown);
            Ok(None)
        }
        Err(error) if error.status() == 422 => {
            faults.add(format!("{path}.filters"), laravel::errors::public_message(&error));
            Ok(None)
        }
        Err(error) => Err(error),
    }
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
    match member_record_view(toolbox.panel, toolbox.user, &*resource, &key).await {
        Ok(view) => {
            let data = ScreenPartData::Record(schema::ScreenRecordData { record: Box::new(view) });
            Ok(Some(Resolved::Data {
                data,
                figures: Vec::new(),
                list_url: None,
                component: None,
            }))
        }
        Err(error) if matches!(error.status().as_u16(), 403 | 404) => {
            faults.add(format!("{path}.key"), "No such record, or none that you may read.");
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

// A key as a client sends it, text or a number, as text.
pub(super) fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

// The groups of a chart by a relation, named by the related records that the viewer may see, through their resource's
// gates as `get-record` passes them, which one query reads for the 49 of the most value. "Other" holds the rest, the
// rows that relate none and those of the records that the viewer may not see.
async fn named_by_related<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    related: TypeId,
    groups: Vec<GroupRow<Value>>,
    function: Function,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<Vec<PartitionValue>>> {
    let Some(resource) = toolbox.panel.unnested_resource_of(related) else {
        faults.add(format!("{path}.by"), "These records relate none that you may read.");
        return Ok(None);
    };
    let slug = resource.identity().slug();
    let resource = match toolbox.reached(slug, None, Operation::Read).await {
        Ok(resource) => resource,
        Err(refusal) => {
            faults.add(format!("{path}.by"), refused(refusal)?);
            return Ok(None);
        }
    };
    let (ranked, mut rest) = ranked(groups);
    let keys: Vec<Value> = ranked.iter().map(|row| row.key.clone()).collect();
    let titles = toolbox
        .records(&*resource)
        .viewable_titles(&keys)
        .await
        .map_err(laravel::Error::from)?;
    let mut shown = Vec::with_capacity(ranked.len() + 1);
    for (row, title) in ranked.into_iter().zip(titles) {
        match title {
            Some(label) => shown.push(PartitionValue {
                label,
                aggregate: row.value,
            }),
            None => rest.push(row),
        }
    }
    if let Some(aggregate) = other(function, &rest) {
        shown.push(PartitionValue {
            label: toolbox.panel.trans(OTHER, &[]),
            aggregate,
        });
    }
    Ok(Some(shown))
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
        Err(error) => {
            faults.refuse(at, error)?;
            Ok(None)
        }
    }
}

// The words that the model reads of a refusal, or the application's own failure.
pub(super) fn refused(refusal: Refusal) -> laravel::Result<String> {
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn part() -> ScreenTable {
        serde_json::from_value(json!({
            "resource": "posts", "tab": "needs_review", "search": "rust", "sort": "-submitted_at",
            "per_page": 10, "filters": { "stage": ["draft", "review"] }, "columns": ["title", "stage"]
        }))
        .unwrap()
    }

    #[test]
    fn a_table_part_reads_as_its_lists_query_string() {
        assert_eq!(
            own_query(&part(), Some(10)),
            "tab=needs_review&search=rust&sort=-submitted_at&per_page=10&filter%5Bstage%5D%5B%5D=draft&filter%5Bstage%5D%5B%5D=review"
        );
    }

    #[test]
    fn what_the_viewer_asks_takes_the_place_of_the_parts_own() {
        let own = own_query(&part(), Some(10));
        let paged = over(&own, "page=2&sort=title");
        assert!(paged.contains("tab=needs_review") && paged.contains("filter%5Bstage%5D"));
        assert!(paged.ends_with("page=2&sort=title") && !paged.contains("submitted_at"));
        let filtered = over(&own, "filter%5Bstage%5D=published");
        assert!(!filtered.contains("draft") && filtered.ends_with("filter%5Bstage%5D=published"));
    }
}
