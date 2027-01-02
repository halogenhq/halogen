use std::collections::BTreeMap;

use laravel::http::StatusCode;
use laravel::inertia::ScrollMetadata;
use laravel::pagination::{Paginator, SimplePaginator};
use serde_json::{Map, Value};

use super::ResourceEngine;
use super::board::{self, lanes};
use super::cursor::CursorPage;
use super::finders::find;
use super::model::ModelFacts;
use super::options::{choosable, labelled};
use super::order::{ShownRelated, Sort};
use super::pages::{Listing, NumberedPage, counts};
use super::query::ModelQuery;
use super::record_navigation::count_limit;
use super::records::Records;
use super::search::{filtered, trashed_scope, with_keys};
use super::source::ModelSource;
use crate::entries::InfolistSpec;
use crate::form::translatable;
use crate::macro_support::validate_filters;
use crate::resource::{
    Abilities, BoxFuture, ErasedRecord, IndexRecords, Narrowing, RecordAbility, TableQuery, UnreadQuery,
};
use crate::schema::props::{BoardColumnRecords, ColumnSummaries, PlannerRow, RecordGroup, RecordParents};
use crate::schema::{self, CELL_STATES, SelectOption};
use crate::table::columns::image_column::resolve_image_urls;
use crate::table::source::source_page;
use crate::table::tree::Tree;
use crate::table::{Column, Constraint, LazyStates, PaginationMode, RecordUrl, TableSpec};
use crate::trace::Trace;

/// The page of records that the table's search, filters, sort and page select, within `narrowing`.
/// A page past the last one, which a bulk delete can leave behind, shows the last page, and a
/// narrowing's limit reads the first page alone.
pub fn index<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    query: TableQuery,
    narrowing: Narrowing,
) -> BoxFuture<'a, IndexRecords> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        trace.query(paginate(&*engine, query, &narrowing)).await
    })
}

async fn paginate(
    engine: &dyn ResourceEngine,
    query: TableQuery,
    narrowing: &Narrowing,
) -> laravel::Result<IndexRecords> {
    let (source, viewer) = (engine.source(), engine.viewer());
    let table = viewer.table(engine.table()).await?;
    let table = table.without(narrowing.withheld());
    let table = &*table;
    let query = validate_filters(table, query, viewer).await?;
    let listed = source.list(engine, table, &query, narrowing).await?;
    let rows = RowsOf {
        engine,
        table,
        lazy_states: narrowing.lazy_states(),
        shows_versions: table.has_editable_columns() || narrowing.moves_in_tree(),
        attributes: engine
            .index_attributes()
            .map(|names| row_attributes(source.record().route_key, engine.title_attribute(), table, names)),
        shown: table.iter_columns().map(Column::name).collect(),
        related: &listed.related,
    };
    let rows = rows.read(&listed.records).await?;
    let scroll = listed.page.scroll();
    let mut row_attributes = rows.rows;
    if let Some(model) = source.query().map(ModelSource::model) {
        link_related_cells(engine, model, table, &listed, &mut row_attributes).await?;
    }
    for (row, record) in row_attributes.iter_mut().zip(listed.records.iter(engine.slug())) {
        if let (Value::Object(row), Some(color)) = (row, table.layout_color(&query, &record)) {
            row.insert(schema::LAYOUT_COLOR.into(), serde_json::to_value(color)?);
        }
    }
    let mut records = listed.page.fill(row_attributes)?;
    resolve_image_urls(
        table,
        &mut records,
        source.record().route_key,
        &rows.can,
        narrowing.files(),
    )
    .await?;
    viewer.label_related_cells(table, &mut records).await?;
    table.render_values(&mut records);
    // The window of a relationship select asks for no values later, so they come with its rows.
    if narrowing.choices().is_some() && table.has_lazy_columns() {
        let found: Vec<_> = listed.records.iter(engine.slug()).collect();
        let loaded = table.loaded_states(&found).await?;
        let rows = records.get_mut("data").and_then(Value::as_array_mut);
        for (row, values) in rows.into_iter().flatten().zip(loaded) {
            if let Value::Object(row) = row {
                row.extend(values);
            }
        }
    }
    Ok(IndexRecords {
        record_icon_nodes: table.record_icon_nodes(&records, &rows.record_actions),
        records,
        can: rows.can,
        record_urls: rows.record_urls,
        record_actions: rows.record_actions,
        bulk_actions: rows.bulk_actions,
        record_versions: rows.record_versions,
        groups: listed.groups,
        board_columns: listed.board_columns,
        planner_rows: listed.planner_rows,
        record_parents: listed.record_parents,
        page_summaries: listed.page_summaries,
        all_summaries: listed.all_summaries,
        lazy_states: (narrowing.lazy_states() == LazyStates::Loaded && table.has_lazy_columns())
            .then_some(rows.lazy_states),
        filter_indicators: table.filter_indicators(&query.filters),
        filter_forms: table.filled_filter_forms(&query.filters, viewer).await?,
        scroll,
        search_capped: listed.search_capped,
        count: listed.count,
        options: listed.options,
    })
}

/// A page of records that a source read for a list, with what its query tells of them beside it.
#[derive(Debug)]
pub struct Listed {
    pub(crate) records: Records,
    pub(crate) page: Page,
    // Whether the search engine found more records than the list reads of it.
    pub(crate) search_capped: bool,
    pub(crate) count: Option<(u64, bool)>,
    pub(crate) groups: Option<Vec<RecordGroup>>,
    pub(crate) board_columns: Option<Vec<BoardColumnRecords>>,
    pub(crate) planner_rows: Option<Vec<PlannerRow>>,
    pub(crate) record_parents: Option<RecordParents>,
    pub(crate) page_summaries: Option<ColumnSummaries>,
    // A table widget's summaries of all its records, which a list's page reads after the page instead.
    pub(crate) all_summaries: Option<ColumnSummaries>,
    // The option of each record, for a relationship select's table.
    pub(crate) options: Vec<SelectOption>,
    // The related records that the relations loaded.
    pub(crate) related: ShownRelated,
}

// The page of a model's records that the table's search, filters, sort and page select within `narrowing`, with its
// groups, the summaries of its columns and the options of a relationship select's table.
pub(super) async fn model_page(
    engine: &dyn ResourceEngine,
    source: &ModelSource<'_>,
    table: &TableSpec,
    query: &TableQuery,
    narrowing: &Narrowing,
) -> laravel::Result<Listed> {
    let model = source.model();
    let (matching, search_capped) = match narrowing.keys() {
        // Within the query scope and the trash filter's choice alone, so that a cell's write reloads its row even once
        // the write moved its record out of the search, the other filters and the tab.
        Some(keys) => {
            let trashed = table
                .constraints(query.tab.as_deref(), &query.filters)
                .into_iter()
                .find_map(|constraint| match constraint {
                    Constraint::Trashed(which) => Some(which),
                    _ => None,
                });
            let kept = trashed_scope(model, source.scoped(), trashed);
            (with_keys(model, kept, keys), false)
        }
        None => filtered(engine, table, query).await?,
    };
    let matching = match narrowing.choices() {
        Some(choices) => choosable(engine, matching, choices)?,
        None => matching,
    };
    let mut loaded: Vec<&str> = table.iter_columns().map(Column::name).collect();
    // A group by a related record titles its groups from the related records.
    if let Some(group) = table.group_order(query).filter(|group| group.relation.is_some()) {
        loaded.push(group.column);
    }
    let related = ShownRelated::read(model, engine.viewer()).await?;
    let listing = Listing {
        model,
        matching: model.with_relations(narrowing.narrow(matching), &loaded, &related),
        reachable: model.with_relations(source.scoped(), &loaded, &related),
        sort: Sort::of(model, table, query, related.clone())?,
    };
    let planner = table.planner_of(query).filter(|_| narrowing.lays_out());
    let planner_rows = match &planner {
        Some(planner) => Some(planner.read_rows(lanes(engine, planner.rows()).await?, query).await?),
        None => None,
    };
    let (mut records, page, board_columns) = match table.board_of(query).filter(|_| narrowing.is_of_page()) {
        Some(board) => {
            let lanes = lanes(engine, &board.lanes).await?;
            let (records, page, columns) = board::read(table, query, &board.lanes, lanes, &listing).await?;
            (records, Page::Numbered(page), Some(columns))
        }
        None if narrowing.lays_out() && (planner.is_some() || table.calendar_of(query).is_some()) => {
            let (records, page) = page_of_days(table, &listing).await?;
            (records, Page::Numbered(page), None)
        }
        None => {
            let (records, page) = read_page(engine.slug(), table, query, narrowing, &listing).await?;
            (records, page, None)
        }
    };
    model.load_relations(&mut records, &loaded, &related).await?;
    let matching = listing.matching;
    let count = if narrowing.is_counted() && !matches!(page, Page::Numbered(_)) {
        let limit = count_limit(table);
        let counted = counts(model, vec![matching.clone()], Some(limit)).await?;
        counted.first().map(|&count| (count.min(limit), count > limit))
    } else {
        None
    };
    let is_whole = matches!(page, Page::Numbered(_) | Page::Simple(_)) && !page.is_one_of_several();
    let record_parents = match table.shown_tree() {
        Some(tree) if is_whole && narrowing.is_of_page() && table.is_untouched(query) => {
            Some(parents(engine.slug(), model, tree, &records)?)
        }
        _ => None,
    };
    let (mut groups, sampled) = record_groups(engine.slug(), model, table, query, &records, &related)?;
    let (mut page_summaries, mut all_summaries) = (None, None);
    if narrowing.should_summarize() && table.has_summaries() {
        if page.is_one_of_several() {
            let keys = records
                .iter(engine.slug())
                .map(|record| model.record().route_key_of(&record))
                .collect::<laravel::Result<Vec<_>>>()?;
            let on_page = with_keys(model, matching.clone(), &keys);
            page_summaries = Some(table.summarize(model, on_page).await?);
        }
        if narrowing.is_of_widget() {
            all_summaries = Some(table.summarize(model, matching).await?);
        } else if let Some(groups) = &mut groups {
            summarize_groups(model, table, query, matching, groups, &sampled, &related).await?;
        }
    }
    let options = match narrowing.choices() {
        Some(choices) => labelled(engine, &records, &choices.options)?,
        None => Vec::new(),
    };
    Ok(Listed {
        records,
        page,
        search_capped,
        count,
        groups,
        board_columns,
        planner_rows,
        record_parents,
        page_summaries,
        all_summaries,
        options,
        related,
    })
}

// What each of `records`, which are the whole list, stands under in `tree`.
fn parents(slug: &str, model: &ModelFacts, tree: Tree, records: &Records) -> laravel::Result<RecordParents> {
    let facts = model.record();
    let keys = records
        .iter(slug)
        .map(|record| Ok((facts.key_text(&facts.key_of(&record)?), facts.route_key_of(&record)?)))
        .collect::<laravel::Result<BTreeMap<_, _>>>()?;
    let mut parents = BTreeMap::new();
    for record in records.iter(slug) {
        let above = facts.attribute(&record, tree.parent)?;
        if !above.is_null() {
            parents.insert(facts.route_key_of(&record)?, keys.get(&facts.key_text(&above)).cloned());
        }
    }
    Ok(RecordParents(parents))
}

// Each cell of a `url_to_related` column that shows its related record links to the page of it that the viewer may open,
// and each of a `peek` column to what answers its peek, through the related model's resource.
async fn link_related_cells(
    engine: &dyn ResourceEngine,
    model: &ModelFacts,
    table: &TableSpec,
    listed: &Listed,
    rows: &mut [Value],
) -> laravel::Result<()> {
    for column in table
        .iter_columns()
        .filter(|column| column.links_related() || column.peek().is_some())
    {
        let name = column.name();
        let Some((_, relation, _)) = model.related_column(name) else {
            continue;
        };
        let keys = listed
            .records
            .iter(engine.slug())
            .map(|record| model.related_key(&record, name, &listed.related))
            .collect::<laravel::Result<Vec<Value>>>()?;
        if column.links_related() {
            let links = engine.viewer().record_links(relation.related.into(), &keys).await?;
            set_in_cells(rows, name, "url", links);
        }
        if let Some(peek) = column.peek() {
            let peeks = engine.viewer().peek_links(relation.related.into(), peek, &keys).await?;
            set_in_cells(rows, name, "peek", peeks);
        }
    }
    Ok(())
}

fn set_in_cells(rows: &mut [Value], column: &str, prop: &str, urls: Vec<Option<String>>) {
    for (row, url) in rows.iter_mut().zip(urls) {
        let (Some(url), Some(row)) = (url, row.as_object_mut()) else {
            continue;
        };
        if row.get(column).is_none_or(Value::is_null) {
            continue;
        }
        let cells = row.entry(CELL_STATES).or_insert_with(|| Value::Object(Map::new()));
        cells[column][prop] = Value::String(url);
    }
}

// The records of the days that a calendar or a planner shows, as many as a selection may hold, on one page of as many as
// there are.
async fn page_of_days(table: &TableSpec, listing: &Listing<'_>) -> laravel::Result<(Records, Paginator<()>)> {
    let most = table.selection_limit();
    let records = listing.first(None, most).await?;
    let read = records.len() as u64;
    let total = if read < most {
        read
    } else {
        let counted = counts(listing.model, vec![listing.matching.clone()], table.counts_up_to()).await?;
        counted.into_iter().sum::<u64>().max(read)
    };
    let items = vec![(); records.len()];
    Ok((records, Paginator::new(items, total, total.max(1), 1)))
}

async fn read_page(
    resource: &str,
    table: &TableSpec,
    query: &TableQuery,
    narrowing: &Narrowing,
    listing: &Listing<'_>,
) -> laravel::Result<(Records, Page)> {
    if let Some(limit) = narrowing.limit() {
        let (records, page) = listing.simple_page(limit, None).await?;
        return Ok((records, Page::Limited(page)));
    }
    let per_page = narrowing.per_page(table, query.per_page);
    let (records, page) = match table.pagination_mode() {
        PaginationMode::Default => {
            let page = NumberedPage {
                page: query.page,
                per_page,
                total: query.total,
                count_limit: table.counts_up_to(),
            };
            let (records, page) = page.read(listing).await?;
            (records, Page::Numbered(page))
        }
        PaginationMode::Simple => {
            let (records, page) = listing.simple_page(per_page, query.page).await?;
            (records, Page::Simple(page))
        }
        PaginationMode::Cursor | PaginationMode::Infinite => {
            let (records, page) = CursorPage::read(resource, listing, per_page, query.cursor.clone()).await?;
            (records, Page::Cursor(page))
        }
    };
    Ok((
        records,
        if narrowing.should_keep_query_string() {
            page.with_query_string()
        } else {
            page
        },
    ))
}

// The paginator of a page whose records the rows replace.
#[derive(Debug)]
pub(crate) enum Page {
    // The first records alone, which no page follows.
    Limited(SimplePaginator<()>),
    Numbered(Paginator<()>),
    Simple(SimplePaginator<()>),
    Cursor(CursorPage),
    // A page of a record store's rows, which the store counted, or not.
    Source {
        total: Option<u64>,
        page: u64,
        per_page: u64,
    },
}

impl Page {
    fn with_query_string(self) -> Self {
        match self {
            Self::Limited(page) => Self::Limited(page),
            Self::Numbered(page) => Self::Numbered(page.with_query_string()),
            Self::Simple(page) => Self::Simple(page.with_query_string()),
            Self::Cursor(page) => Self::Cursor(page.with_query_string()),
            source @ Self::Source { .. } => source,
        }
    }

    // A list that scrolls on holds no page to summarize apart from all its records.
    fn is_one_of_several(&self) -> bool {
        match self {
            Self::Numbered(page) => page.previous_page_url().is_some() || page.next_page_url().is_some(),
            Self::Simple(page) => page.previous_page_url().is_some() || page.next_page_url().is_some(),
            Self::Limited(_) | Self::Cursor(_) | Self::Source { .. } => false,
        }
    }

    fn scroll(&self) -> Option<ScrollMetadata> {
        match self {
            Self::Cursor(page) => Some(page.scroll()),
            _ => None,
        }
    }

    fn fill(self, rows: Vec<Value>) -> laravel::Result<Value> {
        let mut filled = rows.into_iter();
        let row = |()| filled.next();
        Ok(match self {
            Self::Numbered(page) => serde_json::to_value(page.map(row))?,
            Self::Limited(page) | Self::Simple(page) => serde_json::to_value(page.map(row))?,
            Self::Cursor(page) => page.fill(row)?,
            Self::Source { total, page, per_page } => source_page(filled.collect(), total, page, per_page, "page")?,
        })
    }
}

// The attributes of a record that its row carries: its route key, its title, and the table's columns with the columns
// of their descriptions that it doesn't withhold.
fn row_attributes(
    route_key: &str,
    title: Option<&str>,
    table: &TableSpec,
    names: &[&'static str],
) -> Vec<&'static str> {
    let is_shown = |name: &str| {
        name == route_key
            || title == Some(name)
            || table
                .iter_columns()
                .any(|column| column.name() == name || (column.description() == Some(name) && !table.is_withheld(name)))
            || table.shown_board().is_some_and(|board| board.column() == name)
            || table
                .shown_calendar()
                .is_some_and(|calendar| calendar.columns().any(|column| column == name))
            || table
                .shown_planner()
                .is_some_and(|planner| planner.columns().any(|column| column == name))
    };
    names.iter().copied().filter(|name| is_shown(name)).collect()
}

struct RowsOf<'e> {
    engine: &'e dyn ResourceEngine,
    table: &'e TableSpec,
    lazy_states: LazyStates,
    // Whether each row goes with its record's version, which a write from the list sends.
    shows_versions: bool,
    // None carries the whole record.
    attributes: Option<Vec<&'static str>>,
    shown: Vec<&'static str>,
    related: &'e ShownRelated,
}

// The rows of a page, with what goes beside them by route key.
#[derive(Default)]
struct Rows {
    rows: Vec<Value>,
    can: BTreeMap<String, Abilities>,
    record_urls: BTreeMap<String, Option<String>>,
    record_actions: BTreeMap<String, BTreeMap<String, schema::RecordActionState>>,
    bulk_actions: BTreeMap<String, Vec<String>>,
    record_versions: BTreeMap<String, Value>,
    lazy_states: BTreeMap<String, Map<String, Value>>,
}

impl RowsOf<'_> {
    async fn read(&self, records: &Records) -> laravel::Result<Rows> {
        let (engine, table, slug) = (self.engine, self.table, self.engine.slug());
        let versions = engine.versions();
        let answers = engine
            .answers(
                records,
                versions.record_actions || !versions.toolbar_actions.is_empty() || self.shows_versions,
            )
            .await?;
        let translated = table.translatable_columns();
        let shown = if translated.is_empty() {
            None
        } else {
            translatable::shown_in().await
        };
        let mut page = Rows::default();
        let mut keys = Vec::with_capacity(records.len());
        for (record, answers) in records.iter(slug).zip(answers) {
            let mut row = self.row(&record)?;
            if let (Some((driver, locale)), Value::Object(values)) = (&shown, &mut row) {
                translatable::translate(values, &record, &translated, &**driver, locale)?;
            }
            if let Value::Object(values) = &mut row
                && let Some(column) = engine.title_attribute()
                && matches!(values.get(column), Some(Value::Object(_)))
                && !values.contains_key(schema::RECORD_TITLE)
                && let Some(title) = engine.translated(&record, column)?
            {
                values.insert(schema::RECORD_TITLE.into(), Value::String(title));
            }
            let key = engine.source().record().route_key_in(&row)?;
            match table.record_url_of(&record) {
                RecordUrl::Page => {}
                RecordUrl::Url(url) => {
                    page.record_urls.insert(key.clone(), Some(url));
                }
                RecordUrl::Disabled => {
                    page.record_urls.insert(key.clone(), None);
                }
            }
            let is_selectable = !answers.bulk_actions.is_empty();
            let runs_versioned = || {
                let mut names = answers.bulk_actions.iter();
                names.any(|name| versions.toolbar_actions.contains(name))
            };
            if let Some(version) = answers.version
                && (self.shows_versions || runs_versioned())
            {
                page.record_versions.insert(key.clone(), version);
            }
            if let Some(actions) = answers.record_actions {
                page.record_actions.insert(key.clone(), actions);
            }
            if is_selectable {
                page.bulk_actions.insert(key.clone(), answers.bulk_actions);
            }
            if self.lazy_states == LazyStates::Loaded {
                page.lazy_states.insert(key.clone(), table.lazy_states(&record));
            }
            page.can.insert(key.clone(), answers.can);
            page.rows.push(row);
            keys.push(key);
        }
        for column in table.shown_columns() {
            let Some(trend) = column.trend() else {
                continue;
            };
            let ownership = engine.query()?.model().tenant_ownership;
            let counted = engine.viewer().counted(trend.related(), ownership).await?;
            let records: Vec<_> = records.iter(slug).collect();
            let values = trend
                .values(&records, |query| query.filter_some(counted.clone()))
                .await?;
            for (row, values) in page.rows.iter_mut().zip(values) {
                if let Value::Object(row) = row {
                    row.insert(column.column().name().to_owned(), values);
                }
            }
        }
        // A loaded column reads its values for all the rows at once.
        if !page.lazy_states.is_empty() {
            let records: Vec<_> = records.iter(slug).collect();
            for (key, values) in keys.iter().zip(table.loaded_states(&records).await?) {
                if let Some(states) = page.lazy_states.get_mut(key) {
                    states.extend(values);
                }
            }
        }
        Ok(page)
    }

    fn row(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        let source = self.engine.source();
        let relations = match source.query().map(ModelSource::model) {
            Some(model) => model.relation_values(record, &self.shown, self.related)?,
            None => Map::new(),
        };
        let facts = source.record();
        let mut row = match &self.attributes {
            Some(names) => Value::Object(facts.attributes(record, names, relations)?),
            None => {
                let mut row = facts.json(record)?;
                if let Value::Object(attributes) = &mut row {
                    if let Some(source) = source.query() {
                        for relation in source.model().hidden_relations(record, &self.shown, self.related) {
                            attributes.remove(relation);
                        }
                    }
                    attributes.extend(relations);
                }
                row
            }
        };
        if let Value::Object(attributes) = &mut row {
            attributes.extend(record_states(self.engine, self.table, record, self.lazy_states)?);
        }
        Ok(row)
    }
}

// What the list's row of `record` carries beside its attributes: the values of the table's computed columns, as `lazy`
// says, and the record's own title.
fn record_states(
    engine: &dyn ResourceEngine,
    table: &TableSpec,
    record: &ErasedRecord<'_>,
    lazy: LazyStates,
) -> laravel::Result<Map<String, Value>> {
    let mut states = table.computed_states(record, lazy);
    if let Some(title) = engine.own_title(record)? {
        states.insert(schema::RECORD_TITLE.into(), Value::String(title));
    }
    Ok(states)
}

type PageGroups = (Option<Vec<RecordGroup>>, Vec<(Value, bool)>);

// The groups of a page's `records` when `query` groups them: each run of records with one value of the group's column,
// or for a group by a related record, of the key of the one that `related` leaves. With each comes the key of its first
// record, and whether it is the group of the records without a value.
fn record_groups(
    slug: &str,
    model: &ModelFacts,
    table: &TableSpec,
    query: &TableQuery,
    records: &Records,
    related: &ShownRelated,
) -> laravel::Result<PageGroups> {
    let Some(group) = table.group_order(query) else {
        return Ok((None, Vec::new()));
    };
    let is_related = group
        .relation
        .is_some_and(|relation| model.foreign_key(relation).is_some());
    let values = records
        .iter(slug)
        .map(|record| {
            if is_related {
                let title = model
                    .relation_values(&record, &[group.column], related)?
                    .remove(group.column)
                    .unwrap_or(Value::Null);
                Ok((model.related_key(&record, group.column, related)?, title))
            } else {
                let value = model.record().attribute(&record, group.column)?;
                Ok((value.clone(), value))
            }
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    let groups = table.record_groups(query, values);
    let sampled = groups
        .iter()
        .flatten()
        .map(|group| {
            let first = records.get(slug, group.start as usize);
            Ok((model.record().key_of(&first)?, group.key.is_none()))
        })
        .collect::<laravel::Result<_>>()?;
    Ok((groups, sampled))
}

// Gives each of `groups` the summaries of its records among the `matching` ones, the groups by a value told apart by
// `sampled` as `record_groups` gives it.
async fn summarize_groups(
    model: &ModelFacts,
    table: &TableSpec,
    query: &TableQuery,
    matching: ModelQuery,
    groups: &mut [RecordGroup],
    sampled: &[(Value, bool)],
    related: &ShownRelated,
) -> laravel::Result<()> {
    let Some(group) = table.summarized_group(query) else {
        return Ok(());
    };
    let summaries = if group.is_by_day() {
        table.summarize_days(model, matching, group, groups).await?
    } else {
        // A group by a related record holds the records of one foreign key.
        let (column, shown) = match group.relation() {
            Some(relation) => match model.foreign_key(relation) {
                Some(foreign) => (foreign.name, related.shown(relation)),
                None => return Ok(()),
            },
            None => (group.name(), None),
        };
        // The records whose related record the list leaves out are those of the group without one.
        let blank = match group.relation().and_then(|relation| model.relation(relation)) {
            Some(relation) if shown.is_some() => relation.is_unrelated(shown),
            _ => model.column(column).is_null(),
        };
        table.summarize_groups(model, matching, column, blank, sampled).await?
    };
    for (group, summaries) in groups.iter_mut().zip(summaries) {
        group.summaries = summaries
            .into_iter()
            .map(|(name, kinds)| (name, Value::Object(kinds.into_iter().collect())))
            .collect();
    }
    Ok(())
}

/// How many records each of `tabs` keeps, by name, at most one past the table's count limit, or `None` when the count
/// fails, which is reported.
pub fn tab_counts<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    tabs: Vec<String>,
) -> BoxFuture<'a, Option<BTreeMap<String, u64>>> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let queries: Vec<TableQuery> = tabs
            .iter()
            .map(|tab| TableQuery {
                tab: Some(tab.clone()),
                ..TableQuery::default()
            })
            .collect();
        let counted = engine.source().counts(&*engine, &table, &queries, table.counts_up_to());
        match trace.query(counted).await {
            Ok(counts) => Ok(Some(tabs.into_iter().zip(counts).collect())),
            Err(error) => {
                laravel::report(error);
                Ok(None)
            }
        }
    })
}

/// The summaries of the table's columns, but those `withheld`, over every record that `query`
/// selects, or `None` for a table without any.
pub fn summaries<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    query: TableQuery,
    withheld: Vec<&'static str>,
) -> BoxFuture<'a, Option<ColumnSummaries>> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let table = table.without(&withheld);
        if !table.has_summaries() {
            return Ok(None);
        }
        let query = validate_filters(&table, query, engine.viewer()).await?;
        trace.query(engine.source().summaries(&*engine, &table, &query)).await
    })
}

/// The route keys of at most `limit` records that `query` selects, but those that `except` names.
pub fn matching_keys<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    query: TableQuery,
    except: Vec<String>,
    limit: u64,
) -> BoxFuture<'a, Vec<String>> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let names = table.unread(&query, engine.viewer()).await?;
        if !names.is_empty() {
            return Err(laravel::Error::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                UnreadQuery { names },
            ));
        }
        let keys = engine.source().keys(&*engine, &table, &query, &except, limit);
        trace.query(keys).await
    })
}

/// The names of the filters of `query` that a program hears of: those whose value the table doesn't read, or whose form
/// has no such field for the user. A page leaves both out.
pub fn unread_filters<'a>(engine: Box<dyn ResourceEngine + 'a>, query: &'a TableQuery) -> BoxFuture<'a, Vec<String>> {
    Box::pin(async move {
        let table = engine.viewer().table(engine.table()).await?;
        let unread = table.unread(query, engine.viewer()).await?;
        let refused = query.filters.iter().filter(|(name, value)| {
            let input = table.filter_named(name).and_then(|filter| filter.input());
            input.is_some_and(|input| input.sets_locked(value))
                || unread
                    .iter()
                    .any(|one| one.strip_prefix("filters.") == Some(name.as_str()))
        });
        Ok(refused.map(|(name, _)| name.clone()).collect())
    })
}

/// What the table's row expansion shows the viewer of the record at `key`.
pub fn expansion<'a>(engine: Box<dyn ResourceEngine + 'a>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>> {
    Box::pin(async move {
        // The expansion belongs to the list, so it shows what the list may.
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let mut record = trace.query(find(&*engine, key)).await?;
        if table.expansion().is_some_and(InfolistSpec::has_private_files)
            && !engine.allows(&record, RecordAbility::View).await?.allowed()
        {
            record = record.without_private_files();
        }
        let Value::Object(attributes) = engine.source().record().json(&record)? else {
            return Ok(None);
        };
        engine.viewer().expansion_states(&table, &record, &attributes).await
    })
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Article;
    use super::row_attributes;
    use crate::table::{Table, TableSpec, TextColumn};

    #[test]
    fn a_row_carries_the_route_key_the_title_and_what_the_built_table_shows() {
        let table = TableSpec::from(
            Table::<Article>::new().columns((TextColumn::new(Article::votes).description(Article::author_id),)),
        );
        // `deleted_at` is a column that the declaration names, which this table, as its user sees it, leaves out.
        let names = &["id", "title", "votes", "author_id", "deleted_at"];
        assert_eq!(
            row_attributes("id", Some("title"), &table, names),
            ["id", "title", "votes", "author_id"]
        );
        assert_eq!(row_attributes("id", None, &table, names), ["id", "votes", "author_id"]);
    }

    #[test]
    fn a_row_leaves_out_a_description_that_the_table_withholds() {
        let table = TableSpec::from(Table::<Article>::new().columns((
            TextColumn::new(Article::votes).description(Article::author_id),
            TextColumn::new(Article::author_id).hidden(),
        )));
        assert_eq!(
            row_attributes("id", None, &table, &["id", "votes", "author_id"]),
            ["id", "votes"]
        );
    }
}
