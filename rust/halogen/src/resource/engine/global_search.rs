use laravel::db::{self, Condition, Direction, raw};

use super::full_text::{found, full_text_match, ranked, relevance};
use super::model::ModelFacts;
use super::order::ShownRelated;
use super::query::ModelQuery;
use super::search::{found_by_engine, trashed_scope};
use crate::form::translatable::{searched_locales, title_locale};
use crate::global_search::{GlobalSearch, GlobalSearchColumn};
use crate::resource::BoxFuture;
use crate::table::search::Place;
use crate::table::{SearchMode, TableSpec};

/// Those of `records` outside the trash that match each term of `search` in one of `columns`, the
/// columns of `global` that the user may search, in the search mode of `table`: a full-text table's
/// index, ordered by relevance unless `global` ranks its results, when `columns` hold the text columns
/// that it covers, and the engine's records for a table that searches its model's search engine, when
/// every field that the engine matches is one of `columns`. A related record's column matches among the records that
/// `rows` leaves.
pub fn global_searched<'a>(
    model: &'a ModelFacts,
    records: ModelQuery,
    table: &'a TableSpec,
    global: &'a GlobalSearch,
    columns: &'a [GlobalSearchColumn],
    search: &'a str,
    rows: &'a ShownRelated,
) -> BoxFuture<'a, ModelQuery> {
    Box::pin(async move {
        let records = trashed_scope(model, records, None);
        let (related, own): (Vec<&GlobalSearchColumn>, Vec<&GlobalSearchColumn>) =
            columns.iter().partition(|column| column.relation().is_some());
        if asks_engine(table, columns) {
            return Ok(found_by_engine(model, records, table, search).await?.0);
        }
        let index = global.full_text_columns(table, |name| model.is_text_column(name));
        let terms = table.search_terms(search);
        let own: Vec<&str> = own
            .into_iter()
            .map(GlobalSearchColumn::name)
            .filter(|name| index.as_ref().is_none_or(|index| !index.contains(name)))
            .collect();
        let term_mode = term_mode(table);
        let mut elsewhere = Vec::with_capacity(terms.len());
        for term in &terms {
            let mut conditions = Vec::new();
            for name in &own {
                let folded = table.is_search_folded(name);
                if model.is_translated(name).await {
                    let locales = searched_locales().await;
                    conditions.push(model.translation_matches(
                        &model.qualified(name),
                        &locales,
                        term,
                        folded,
                        Place::Within,
                    )?);
                    continue;
                }
                conditions.extend(model.search_condition(name, term, folded, term_mode, rows).await?);
            }
            for column in &related {
                conditions.extend(held_by_related(model, table, column, term, Place::Within, rows).await?);
            }
            elsewhere.push(conditions);
        }
        let Some(index) = index else {
            return Ok(elsewhere
                .into_iter()
                .fold(records, |records, conditions| records.filter(db::any(conditions))));
        };
        let indexed = full_text_match(model, table, &index, &terms)?;
        let records = records.filter(found(model, indexed, elsewhere).await?);
        if global.is_ranked() {
            return Ok(records);
        }
        Ok(match relevance(model, table, &index, search)? {
            Some(relevance) => ranked(model, records, &relevance, relevance.direction),
            None => records,
        })
    })
}

/// `records`, which [`global_searched`] found and the resource's hook may have ordered, with those of the
/// highest keys first. When `global` ranks its results, those that hold the whole `search` in one of
/// `columns` come before them, then those with a column that starts with it, then the most relevant to a
/// full-text search.
///
/// # Errors
///
/// Fails when the model's connection isn't configured.
pub async fn order_found(
    model: &ModelFacts,
    mut records: ModelQuery,
    table: &TableSpec,
    global: &GlobalSearch,
    columns: &[GlobalSearchColumn],
    search: &str,
    rows: &ShownRelated,
) -> laravel::Result<ModelQuery> {
    let last = model.key_column().order(Direction::Desc);
    if !global.is_ranked() {
        return Ok(records.order_by(last));
    }
    let phrase = search.replace('"', "");
    let phrase = phrase.trim();
    if !phrase.is_empty() {
        let whole = held(model, table, columns, phrase, Place::Entirely, rows).await?;
        let start = held(model, table, columns, phrase, Place::AtStart, rows).await?;
        let place = raw!("case when {whole} then 0 when {start} then 1 else 2 end");
        records = records.order_by(db::expr(place).order(Direction::Asc));
    }
    if !asks_engine(table, columns)
        && let Some(index) = global.full_text_columns(table, |name| model.is_text_column(name))
        && let Some(relevance) = relevance(model, table, &index, search)?
    {
        records = ranked(model, records, &relevance, relevance.direction);
    }
    Ok(records.order_by(last))
}

/// The query string that opens the resource's `list` on every record that its global search finds in
/// `columns` by the words of `table`, or `None` when the list searches other columns or in another way.
pub fn all_results(
    list: &TableSpec,
    table: &TableSpec,
    columns: &[GlobalSearchColumn],
    search: &str,
) -> Option<String> {
    let mut searched: Vec<String> = list.searchable_columns().into_iter().map(str::to_owned).collect();
    let mut own: Vec<String> = columns.iter().map(GlobalSearchColumn::table_name).collect();
    searched.sort_unstable();
    own.sort_unstable();
    own.dedup();
    let finds_alike = searched == own
        && list.search_terms(search) == table.search_terms(search)
        && matches!(list.matching_search_mode(), SearchMode::Engine) == asks_engine(table, columns);
    if finds_alike { list.query_of_all(search) } else { None }
}

// `matches`, of the related records that `rows` leaves of `relation`.
fn among(matches: Condition, rows: &ShownRelated, relation: &str) -> Condition {
    match rows.shown(relation) {
        Some(shown) => matches & shown,
        None => matches,
    }
}

// The condition that a related record, of those that `rows` leaves, holds `phrase` at `place` in its column `column`, or
// `None` when the column holds no text.
async fn held_by_related(
    model: &ModelFacts,
    table: &TableSpec,
    column: &GlobalSearchColumn,
    phrase: &str,
    place: Place,
    rows: &ShownRelated,
) -> laravel::Result<Option<Condition>> {
    let (name, folded) = (column.name(), table.is_search_folded(&column.table_name()));
    let Some(relation) = column.relation().and_then(|relation| model.relation(relation)) else {
        return Ok(None);
    };
    let matches = if title_locale(relation.related.into(), name).await.is_some() {
        model.translation_matches(name, &searched_locales().await, phrase, folded, place)?
    } else if model.is_related_text(relation.name(), name) {
        model.text_matches(db::col(name), phrase, folded, term_mode(table), place)?
    } else {
        return Ok(None);
    };
    Ok(Some(relation.relates(among(matches, rows, relation.name()))))
}

// The condition that one of `columns` holds `phrase` at `place`.
async fn held(
    model: &ModelFacts,
    table: &TableSpec,
    columns: &[GlobalSearchColumn],
    phrase: &str,
    place: Place,
    rows: &ShownRelated,
) -> laravel::Result<Condition> {
    let mode = term_mode(table);
    let mut conditions = Vec::with_capacity(columns.len());
    for column in columns {
        let name = column.name();
        let folded = table.is_search_folded(&column.table_name());
        match column.relation() {
            Some(_) => conditions.extend(held_by_related(model, table, column, phrase, place, rows).await?),
            None if model.is_text_column(name) => {
                conditions.push(model.text_matches(model.column(name), phrase, folded, mode, place)?);
            }
            None if model.is_translated(name).await => {
                conditions.push(model.translation_matches(
                    &model.qualified(name),
                    &searched_locales().await,
                    phrase,
                    folded,
                    place,
                )?);
            }
            None => {}
        }
    }
    Ok(db::any(conditions))
}

// The engine matches a term in every text field of the model's index, so the search asks it only when each of those is
// a column that the user may search, and otherwise searches the columns.
fn asks_engine(table: &TableSpec, columns: &[GlobalSearchColumn]) -> bool {
    let fields = table.engine_text_fields();
    matches!(table.matching_search_mode(), SearchMode::Engine)
        && !fields.is_empty()
        && fields.iter().all(|field| {
            columns
                .iter()
                .any(|column| column.relation().is_none() && column.name() == *field)
        })
}

fn term_mode(table: &TableSpec) -> SearchMode {
    match table.matching_search_mode() {
        SearchMode::FullText | SearchMode::Engine => SearchMode::Contains,
        mode => mode,
    }
}
