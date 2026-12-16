use std::collections::{BTreeMap, HashMap};

use laravel::db::Direction;
use laravel::inertia::{ProvidesScrollMetadata, ScrollMetadata};
use laravel::pagination::{CursorPaginator, Paginator, SimplePaginator};
use serde_json::{Map, Value};

use super::ResourceEngine;
use super::finders::find;
use super::model::ModelFacts;
use super::order::{RelatedTrash, Sort};
use super::pages::{NumberedPage, counts};
use super::query::ModelQuery;
use super::records::Records;
use super::search::{filtered, trashed_scope, with_keys, without_keys};
use crate::macro_support::validate_filters;
use crate::resource::{Abilities, BoxFuture, ErasedRecord, IndexRecords, Narrowing, TableQuery};
use crate::schema::props::{ColumnSummaries, RecordGroup};
use crate::schema::{self, CELL_STATES};
use crate::table::columns::image_column::resolve_image_urls;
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
        let query = validate_filters(engine.table(), query).await?;
        trace.query(paginate(&*engine, query, &narrowing)).await
    })
}

async fn paginate(
    engine: &dyn ResourceEngine,
    query: TableQuery,
    narrowing: &Narrowing,
) -> laravel::Result<IndexRecords> {
    let (model, viewer) = (engine.model(), engine.viewer());
    let table = viewer.table(engine.table()).await?;
    let table = table.without(narrowing.withheld());
    let table = &*table;
    let query = client_query(table, query);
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
            let kept = trashed_scope(model, engine.scoped(), trashed);
            (with_keys(model, kept, keys), false)
        }
        None => filtered(engine, table, &query).await?,
    };
    let rows = RowsOf {
        engine,
        table,
        lazy_states: narrowing.lazy_states(),
        attributes: engine
            .index_attributes()
            .map(|names| row_attributes(model.route_key, engine.title_attribute(), table, names)),
        shown: table.iter_columns().map(Column::name).collect(),
    };
    let mut loaded = rows.shown.clone();
    // A group by a related record titles its groups from the related records.
    if let Some(group) = table.group_order(&query).filter(|group| group.relation.is_some()) {
        loaded.push(group.column);
    }
    let trash = RelatedTrash::read(model, viewer).await?;
    let matching = model.with_relations(narrowing.narrow(matching), &loaded, &trash);
    let sort = Sort::of(model, table, &query, trash)?;
    let (records, page) = read_page(model, table, &query, narrowing, &matching, &sort).await?;
    let (mut groups, sampled) = record_groups(engine, table, &query, &records)?;
    let rows = rows.read(&records).await?;
    let mut page_summaries = None;
    if narrowing.should_summarize() && table.has_summaries() {
        if page.is_one_of_several() {
            let on_page = with_keys(model, matching.clone(), rows.can.keys());
            page_summaries = Some(table.summarize(model, on_page).await?);
        }
        if let Some(groups) = &mut groups {
            summarize_groups(model, table, &query, matching, groups, &sampled).await?;
        }
    }
    let scroll = page.scroll();
    let mut row_values = rows.rows;
    link_related_cells(engine, table, &records, &mut row_values).await?;
    let mut records = page.fill(row_values)?;
    resolve_image_urls(table, &mut records, model.route_key, &rows.can).await?;
    viewer.label_related_cells(table, &mut records).await?;
    table.render_values(&mut records);
    Ok(IndexRecords {
        record_icon_nodes: table.record_icon_nodes(&records, &rows.record_actions),
        records,
        can: rows.can,
        record_urls: rows.record_urls,
        record_actions: rows.record_actions,
        bulk_actions: rows.bulk_actions,
        record_versions: rows.record_versions,
        groups,
        page_summaries,
        lazy_states: (narrowing.lazy_states() == LazyStates::Loaded && table.has_lazy_columns())
            .then_some(rows.lazy_states),
        filter_indicators: table.filter_indicators(&query.filters),
        scroll,
        search_capped,
    })
}

// Each cell of a `url_to_related` column links to the page of its related record that the viewer may open, through the
// related model's resource, which reads the page's related records once for each column.
async fn link_related_cells(
    engine: &dyn ResourceEngine,
    table: &TableSpec,
    records: &Records,
    rows: &mut [Value],
) -> laravel::Result<()> {
    let (model, slug) = (engine.model(), engine.slug());
    for name in table.iter_columns().filter(|column| column.links_related()).map(Column::name) {
        let Some((_, relation, _)) = model.related_column(name) else {
            continue;
        };
        let keys = records
            .iter(slug)
            .map(|record| model.related_key(&record, name))
            .collect::<laravel::Result<Vec<Value>>>()?;
        let mut asked: Vec<Value> = Vec::new();
        for key in &keys {
            if !key.is_null() && !asked.contains(key) {
                asked.push(key.clone());
            }
        }
        if asked.is_empty() {
            continue;
        }
        let links = engine.viewer().record_links(relation.related, &asked).await?;
        let links: HashMap<String, String> = asked
            .iter()
            .zip(links)
            .filter_map(|(key, link)| Some((key.to_string(), link?)))
            .collect();
        for (row, key) in rows.iter_mut().zip(&keys) {
            if let Some(link) = links.get(&key.to_string())
                && let Some(row) = row.as_object_mut()
            {
                let cells = row.entry(CELL_STATES).or_insert_with(|| Value::Object(Map::new()));
                if let Value::Object(cells) = cells {
                    let cell = cells.entry(name).or_insert_with(|| Value::Object(Map::new()));
                    if let Value::Object(cell) = cell {
                        cell.insert("url".into(), Value::String(link.clone()));
                    }
                }
            }
        }
    }
    Ok(())
}

// `query` as the server reads it for `table`: without its search when the browser searches the records of a client-side
// table itself.
fn client_query(table: &TableSpec, query: TableQuery) -> TableQuery {
    if !table.is_client_side() {
        return query;
    }
    TableQuery {
        search: None,
        search_columns: BTreeMap::new(),
        ..query
    }
}

async fn read_page(
    model: &ModelFacts,
    table: &TableSpec,
    query: &TableQuery,
    narrowing: &Narrowing,
    matching: &ModelQuery,
    sort: &Sort<'_>,
) -> laravel::Result<(Records, Page)> {
    if let Some(limit) = narrowing.limit() {
        let (records, page) = sort.apply(matching.clone())?.simple_page(limit, None).await?;
        return Ok((records, Page::Limited(page)));
    }
    let per_page = narrowing.per_page(table.per_page(query.per_page));
    let (records, page) = match table.pagination_mode() {
        PaginationMode::Default => {
            let page = NumberedPage {
                page: query.page,
                per_page,
                total: query.total,
                count_limit: table.counts_up_to(),
            };
            let (records, page) = page.read(model, matching, sort).await?;
            (records, Page::Numbered(page))
        }
        PaginationMode::Simple => {
            let ordered = sort.apply(matching.clone())?;
            let (records, page) = ordered.simple_page(per_page, query.page).await?;
            (records, Page::Simple(page))
        }
        PaginationMode::Cursor | PaginationMode::Infinite => {
            let ordered = sort.apply(matching.clone())?;
            let (records, page) = ordered.cursor_page(per_page, query.cursor.clone()).await?;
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
enum Page {
    // The first records alone, which no page follows.
    Limited(SimplePaginator<()>),
    Numbered(Paginator<()>),
    Simple(SimplePaginator<()>),
    Cursor(CursorPaginator<()>),
}

impl Page {
    fn with_query_string(self) -> Self {
        match self {
            Self::Limited(page) => Self::Limited(page),
            Self::Numbered(page) => Self::Numbered(page.with_query_string()),
            Self::Simple(page) => Self::Simple(page.with_query_string()),
            Self::Cursor(page) => Self::Cursor(page.with_query_string()),
        }
    }

    // A list that scrolls on holds no page to summarize apart from all its records.
    fn is_one_of_several(&self) -> bool {
        match self {
            Self::Numbered(page) => page.previous_page_url().is_some() || page.next_page_url().is_some(),
            Self::Simple(page) => page.previous_page_url().is_some() || page.next_page_url().is_some(),
            Self::Limited(_) | Self::Cursor(_) => false,
        }
    }

    fn scroll(&self) -> Option<ScrollMetadata> {
        match self {
            Self::Cursor(page) => Some(page.scroll_metadata()),
            _ => None,
        }
    }

    fn fill(self, rows: Vec<Value>) -> laravel::Result<Value> {
        let mut rows = rows.into_iter();
        let row = |()| rows.next();
        Ok(match self {
            Self::Numbered(page) => serde_json::to_value(page.map(row))?,
            Self::Limited(page) | Self::Simple(page) => serde_json::to_value(page.map(row))?,
            Self::Cursor(page) => serde_json::to_value(page.map(row))?,
        })
    }
}

// The attributes of a record that its row carries: its route key, its title, and the table's columns with the columns
// of their descriptions that it doesn't withhold.
fn row_attributes(
    route_key: &str,
    title: Option<&str>,
    table: &TableSpec,
    names: &'static [&'static str],
) -> Vec<&'static str> {
    let is_shown = |name: &str| {
        name == route_key
            || title == Some(name)
            || table
                .iter_columns()
                .any(|column| column.name() == name || (column.description() == Some(name) && !table.is_withheld(name)))
    };
    names.iter().copied().filter(|name| is_shown(name)).collect()
}

struct RowsOf<'e> {
    engine: &'e dyn ResourceEngine,
    table: &'e TableSpec,
    lazy_states: LazyStates,
    // None carries the whole record.
    attributes: Option<Vec<&'static str>>,
    shown: Vec<&'static str>,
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
        let writes_cells = table.has_editable_columns();
        let answers = engine
            .answers(
                records,
                versions.record_actions || versions.toolbar_actions || writes_cells,
            )
            .await?;
        let mut page = Rows::default();
        let mut keys = Vec::with_capacity(records.len());
        for (record, answers) in records.iter(slug).zip(answers) {
            let row = self.row(&record)?;
            let key = engine.model().route_key_in(&row)?;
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
            if let Some(version) = answers.version
                && (is_selectable && versions.toolbar_actions || writes_cells)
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
        let model = self.engine.model();
        let relations = model.relation_values(record, &self.shown)?;
        let mut row = match &self.attributes {
            Some(names) => Value::Object(model.attributes(record, names, relations)?),
            None => {
                let mut row = model.json(record)?;
                if let Value::Object(attributes) = &mut row {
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
// or for a group by a related record, of its foreign key. With each comes the key of its first record, and whether it is
// the group of the records without a value.
fn record_groups(
    engine: &dyn ResourceEngine,
    table: &TableSpec,
    query: &TableQuery,
    records: &Records,
) -> laravel::Result<PageGroups> {
    let (model, slug) = (engine.model(), engine.slug());
    let Some(group) = table.group_order(query) else {
        return Ok((None, Vec::new()));
    };
    let foreign = group.relation.and_then(|relation| model.foreign_key(relation));
    let values = records
        .iter(slug)
        .map(|record| match foreign {
            Some(foreign) => {
                let title = model.relation_values(&record, &[group.column])?.remove(group.column);
                Ok((model.attribute(&record, foreign.name)?, title.unwrap_or(Value::Null)))
            }
            None => {
                let value = model.attribute(&record, group.column)?;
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
            Ok((model.key_of(&first)?, group.key.is_none()))
        })
        .collect::<laravel::Result<_>>()?;
    Ok((groups, sampled))
}

// Gives each of `groups` the summaries of its records among the `matching` ones, the groups told apart by `sampled` as
// `record_groups` gives it.
async fn summarize_groups(
    model: &ModelFacts,
    table: &TableSpec,
    query: &TableQuery,
    matching: ModelQuery,
    groups: &mut [RecordGroup],
    sampled: &[(Value, bool)],
) -> laravel::Result<()> {
    // A group by a related record holds the records of one foreign key.
    let column = table.summarized_group(query).and_then(|column| {
        match table.group_order(query).and_then(|group| group.relation) {
            Some(relation) => model.foreign_key(relation).map(|foreign| foreign.name),
            None => Some(column),
        }
    });
    let Some(column) = column else {
        return Ok(());
    };
    let summaries = table.summarize_groups(model, matching, column, sampled).await?;
    for (group, summaries) in groups.iter_mut().zip(summaries) {
        group.summaries = summaries
            .into_iter()
            .map(|(name, kinds)| (name, Value::Object(kinds.into_iter().collect())))
            .collect();
    }
    Ok(())
}

/// How many records each of `tabs` keeps, by name, at most one past the table's count limit.
pub fn tab_counts<'a>(engine: Box<dyn ResourceEngine + 'a>, tabs: Vec<String>) -> BoxFuture<'a, BTreeMap<String, u64>> {
    Box::pin(async move {
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let mut kept = Vec::with_capacity(tabs.len());
        for tab in &tabs {
            let query = TableQuery {
                tab: Some(tab.clone()),
                ..TableQuery::default()
            };
            kept.push(filtered(&*engine, &table, &query).await?.0);
        }
        let counts = trace.query(counts(engine.model(), kept, table.counts_up_to())).await?;
        Ok(tabs.into_iter().zip(counts).collect())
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
        let query = validate_filters(engine.table(), query).await?;
        let (matching, _) = filtered(&*engine, &table, &client_query(&table, query)).await?;
        Ok(Some(trace.query(table.summarize(engine.model(), matching)).await?))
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
        let (model, slug) = (engine.model(), engine.slug());
        let trace = Trace::new(slug, "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let query = client_query(&table, validate_filters(&table, query).await?);
        let (matching, _) = filtered(&*engine, &table, &query).await?;
        let records = without_keys(model, matching, &except, table.selection_limit())
            .order_by(model.key_column().order(Direction::Asc))
            .limit(limit)
            .get();
        let records = trace.query(records).await?;
        records.iter(slug).map(|record| model.route_key_of(&record)).collect()
    })
}

/// What the table's row expansion shows the viewer of the record at `key`.
pub fn expansion<'a>(engine: Box<dyn ResourceEngine + 'a>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>> {
    Box::pin(async move {
        // The expansion belongs to the list, so it shows what the list may.
        let trace = Trace::new(engine.slug(), "index");
        engine.authorize_view_any(trace).await?;
        let table = engine.viewer().table(engine.table()).await?;
        let record = trace.query(find(&*engine, key)).await?;
        let Value::Object(attributes) = engine.model().json(&record)? else {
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
