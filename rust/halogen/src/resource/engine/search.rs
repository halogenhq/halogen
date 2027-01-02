use laravel::db::{self, Condition, Expr};
use serde_json::Value;

use super::ResourceEngine;
use super::board::{lanes, on_lanes};
use super::conditions::{condition, condition_among, relates_keys};
use super::full_text::{Relevance, found, full_text_match, relevance};
use super::model::ModelFacts;
use super::order::ShownRelated;
use super::query::ModelQuery;
use super::viewer::ErasedUser;
use crate::resource::TableQuery;
use crate::table::search::Place;
use crate::table::{Constraint, MAX_ENGINE_RESULTS, SearchMode, TableSpec, Trashed};

// The records of the viewer's scope that a table's search and filters match, and whether its search engine found more
// than the list reads of it. `table` is the one that the viewer sees, which searches and filters by no column that it
// withholds from them.
pub(crate) async fn filtered(
    engine: &dyn ResourceEngine,
    table: &TableSpec,
    query: &TableQuery,
) -> laravel::Result<(ModelQuery, bool)> {
    let (source, user) = (engine.query()?, engine.viewer().user());
    let model = source.model();
    let related = ShownRelated::read(model, engine.viewer()).await?;
    let (mut records, capped) = match &query.search {
        Some(search) => found_by_search(model, source.scoped(), table, &related, search, user).await?,
        None => (source.scoped(), false),
    };
    // A column's own search matches the text that it contains, through a trigram index in `Trigram` mode.
    let mode = match table.matching_search_mode() {
        SearchMode::Trigram => SearchMode::Trigram,
        _ => SearchMode::Contains,
    };
    for (columns, search) in table.individual_searches(query) {
        records = searched(model, records, table, &related, &columns, search, mode).await?;
    }
    let mut trashed = None;
    for constraint in table.constraints(query.tab.as_deref(), &query.filters) {
        records = match constraint {
            Constraint::Query(callback) if user.is_none() && callback.takes_user() => nothing(model, records),
            Constraint::Query(callback) => callback.apply(records, user)?,
            Constraint::Keys(callback) => {
                records.filter(model.key_column().is_in(callback.query(engine.slug(), user)?))
            }
            Constraint::Trashed(which) => {
                trashed = Some(which);
                records
            }
            Constraint::Related(name, keys) => records.filter_some(offered_condition(model, table, name, &keys, user)?),
            Constraint::Untranslated(name, locale) => records.filter(model.untranslated(name, &locale)),
            constraint => records.filter_some(condition_among(model, constraint, &related)),
        };
    }
    if let Some(board) = table.board_of(query) {
        records = on_lanes(model, records, &board.lanes, &lanes(engine, &board.lanes).await?);
    }
    if let Some(calendar) = table.calendar_of(query) {
        records = records.filter_some(calendar.constraint(query).and_then(|days| condition(model, days)));
    }
    if let Some(planner) = table.planner_of(query) {
        records = on_lanes(model, records, planner.rows(), &lanes(engine, planner.rows()).await?);
        records = records.filter_some(planner.constraint(query).and_then(|days| condition(model, days)));
    }
    Ok((trashed_scope(model, records, trashed), capped))
}

async fn found_by_search(
    model: &ModelFacts,
    records: ModelQuery,
    table: &TableSpec,
    related: &ShownRelated,
    search: &str,
    user: Option<ErasedUser<'_>>,
) -> laravel::Result<(ModelQuery, bool)> {
    let columns = table.searchable_columns();
    if let Some(callback) = table.search_callback(search) {
        let records = match user {
            Some(_) => callback.apply(records, user)?,
            None => nothing(model, records),
        };
        let records = searched(model, records, table, related, &columns, search, SearchMode::Contains).await?;
        return Ok((records, false));
    }
    match table.matching_search_mode() {
        SearchMode::Engine => found_by_engine(model, records, table, search).await,
        SearchMode::FullText => Ok((
            full_text_searched(model, records, table, related, &columns, search).await?,
            false,
        )),
        mode => Ok((
            searched(model, records, table, related, &columns, search, mode).await?,
            false,
        )),
    }
}

// The records that the table's search engine finds, at most `MAX_ENGINE_RESULTS` of them, and whether it found more.
pub(super) async fn found_by_engine(
    model: &ModelFacts,
    records: ModelQuery,
    table: &TableSpec,
    search: &str,
) -> laravel::Result<(ModelQuery, bool)> {
    let Some(engine) = table.search_engine().filter(|_| !table.search_terms(search).is_empty()) else {
        return Ok((records, false));
    };
    let mut keys = engine.keys(search, MAX_ENGINE_RESULTS + 1).await?;
    let capped = keys.len() as u64 > MAX_ENGINE_RESULTS;
    keys.truncate(MAX_ENGINE_RESULTS as usize);
    Ok((records.filter(model.key_column().is_in(keys)), capped))
}

// The records that match each term of `search` in one of `columns`.
async fn searched(
    model: &ModelFacts,
    mut records: ModelQuery,
    table: &TableSpec,
    related: &ShownRelated,
    columns: &[&str],
    search: &str,
    mode: SearchMode,
) -> laravel::Result<ModelQuery> {
    if columns.is_empty() {
        return Ok(records);
    }
    for term in table.search_terms(search) {
        records = records.filter(db::any(
            term_conditions(model, table, related, columns, &term, mode).await?,
        ));
    }
    Ok(records)
}

// A translatable column matches its text in the request's content locale and the driver's fallback.
async fn term_conditions(
    model: &ModelFacts,
    table: &TableSpec,
    related: &ShownRelated,
    columns: &[&str],
    term: &str,
    mode: SearchMode,
) -> laravel::Result<Vec<Condition>> {
    let mut conditions = Vec::new();
    for name in columns {
        let folded = table.is_search_folded(name);
        if table.is_translatable(name) {
            let locales = crate::form::translatable::searched_locales().await;
            if !locales.is_empty() {
                conditions.push(model.translation_matches(
                    &model.qualified(name),
                    &locales,
                    term,
                    folded,
                    Place::Within,
                )?);
            }
            continue;
        }
        conditions.extend(model.search_condition(name, term, folded, mode, related).await?);
    }
    Ok(conditions)
}

// The records whose folded text columns hold every word of `search` in their full-text index, or that match each term
// in another of `columns`: a relationship's, a value's such as the key's, or a text column that the search doesn't fold.
async fn full_text_searched(
    model: &ModelFacts,
    records: ModelQuery,
    table: &TableSpec,
    related: &ShownRelated,
    columns: &[&str],
    search: &str,
) -> laravel::Result<ModelQuery> {
    let terms = table.search_terms(search);
    if columns.is_empty() || terms.is_empty() {
        return Ok(records);
    }
    let (texts, others): (Vec<&str>, Vec<&str>) = columns
        .iter()
        .partition(|name| is_in_full_text_index(model, table, name));
    let mut elsewhere = Vec::with_capacity(terms.len());
    for term in &terms {
        elsewhere.push(term_conditions(model, table, related, &others, term, SearchMode::Contains).await?);
    }
    let indexed = full_text_match(model, table, &texts, &terms)?;
    Ok(records.filter(found(model, indexed, elsewhere).await?))
}

fn is_in_full_text_index(model: &ModelFacts, table: &TableSpec, name: &str) -> bool {
    model.is_text_column(name) && table.is_search_folded(name)
}

// How a full-text search of `search` ranks the records that it finds.
pub(super) fn table_relevance(
    model: &ModelFacts,
    table: &TableSpec,
    search: &str,
) -> laravel::Result<Option<Relevance>> {
    let mut columns = table.searchable_columns();
    columns.retain(|name| is_in_full_text_index(model, table, name));
    relevance(model, table, &columns, search)
}

// The condition that the relation `name` of a relationship filter relates the record of one of `keys`, among those that
// the filter offers the user when it narrows them. A guest reaches no record through a `query_with`.
fn offered_condition(
    model: &ModelFacts,
    table: &TableSpec,
    name: &str,
    keys: &[Value],
    user: Option<ErasedUser<'_>>,
) -> laravel::Result<Option<Condition>> {
    let Some(relation) = model.relation(name).filter(|_| table.narrows_relationship(name)) else {
        return Ok(relates_keys(model, name, keys));
    };
    let keys = relation.decode_keys(keys);
    if keys.is_empty() {
        return Ok(None);
    }
    let query = relation.query().ok_or_else(|| {
        laravel::Error::msg(format!(
            "the relationship filter `{name}` narrows its records without a query of them"
        ))
    })?;
    let key = relation.key();
    let offered = table.relationship_query(name, query, user)?.select_column(key.clone());
    Ok(Some(relation.relates(key.clone().is_in(keys) & key.is_in(offered))))
}

// The records outside the trash, or as a `TrashedFilter` asks, with them or only them. A model that keeps no trash has
// every record, whatever the filter asks.
pub(crate) fn trashed_scope(model: &ModelFacts, records: ModelQuery, trashed: Option<Trashed>) -> ModelQuery {
    let Some(deleted_at) = model.deletion_time() else {
        return records;
    };
    match trashed {
        None => records.filter(deleted_at.is_null()),
        Some(Trashed::With) => records,
        Some(Trashed::Only) => records.filter(deleted_at.is_not_null()),
    }
}

// No record: what a guest reaches through a closure that takes the user.
fn nothing(model: &ModelFacts, records: ModelQuery) -> ModelQuery {
    records.filter(model.key_column().is_in(Vec::<Expr>::new()))
}

// The records without those whose route keys `except` names, which a selection of every matching record leaves out.
pub(crate) fn without_keys(model: &ModelFacts, records: ModelQuery, except: &[String]) -> ModelQuery {
    let keys = model.parse_route_keys(except);
    if keys.is_empty() {
        records
    } else {
        records.filter(model.route_key_column().is_not_in(keys))
    }
}

// The records whose route keys `keys` names alone.
pub(crate) fn with_keys<'k>(
    model: &ModelFacts,
    records: ModelQuery,
    keys: impl IntoIterator<Item = &'k String>,
) -> ModelQuery {
    let keys = model.parse_route_keys(keys);
    records.filter(model.route_key_column().is_in(keys))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use laravel::db::Builder;

    use super::super::fixtures::{Article, articles};
    use super::*;
    use crate::ready::ready;
    use crate::table::{Table, TextColumn};

    fn same(records: ModelQuery, expected: Builder<Article>) {
        assert_eq!(format!("{:?}", records.downcast::<Article>()), format!("{expected:?}"));
    }

    struct Viewer {
        is_admin: bool,
    }

    fn view_title(viewer: &Viewer) -> bool {
        viewer.is_admin
    }

    #[test]
    fn an_engine_isnt_asked_for_a_user_who_may_not_see_a_column_of_its_index() {
        let asked = Arc::new(AtomicBool::new(false));
        let asks = Arc::clone(&asked);
        let mut table = TableSpec::from(
            Table::<Article>::new()
                .columns((TextColumn::new(Article::title).searchable().visible_for(view_title),))
                .searchable((Article::votes,))
                .fake_search_engine(vec!["title"], move || {
                    asks.store(true, Ordering::Relaxed);
                    vec![db::expr(4_i64)]
                }),
        );
        table.index_full_text(|name| name == "title");
        let model = articles();
        let search = |is_admin| {
            let table = ready(table.for_user(Some(&Viewer { is_admin }))).unwrap();
            let related = ShownRelated::default();
            ready(found_by_search(&model, model.query(), &table, &related, "7", None)).unwrap()
        };

        // The writer's search looks in the votes alone.
        let (records, capped) = search(false);
        same(
            records,
            Article::query().filter(db::any([db::col("articles.votes").eq(db::expr(7_i64))])),
        );
        assert!(!capped && !asked.load(Ordering::Relaxed));
        let (records, _) = search(true);
        same(
            records,
            Article::query().filter(db::col("articles.id").is_in([db::expr(4_i64)])),
        );
        assert!(asked.load(Ordering::Relaxed));
    }

    #[test]
    fn a_model_with_a_trash_keeps_its_records_out_of_it_unless_a_filter_asks() {
        let model = articles().deleted_at(Article::deleted_at);
        let deleted_at = || db::col("articles.deleted_at");
        for (trashed, expected) in [
            (None, Article::query().filter(deleted_at().is_null())),
            (Some(Trashed::With), Article::query()),
            (Some(Trashed::Only), Article::query().filter(deleted_at().is_not_null())),
        ] {
            same(trashed_scope(&model, model.query(), trashed), expected);
        }
    }

    #[test]
    fn a_model_without_a_trash_has_every_record() {
        let model = articles();
        for trashed in [None, Some(Trashed::With), Some(Trashed::Only)] {
            same(trashed_scope(&model, model.query(), trashed), Article::query());
        }
    }

    #[test]
    fn a_selection_names_records_by_the_route_keys_that_parse() {
        let model = articles();
        let keys = ["7".to_owned(), "x".to_owned()];
        let key = || db::col("articles.id");
        same(
            with_keys(&model, model.query(), &keys),
            Article::query().filter(key().is_in([db::expr(7_i64)])),
        );
        same(
            without_keys(&model, model.query(), &keys),
            Article::query().filter(key().is_not_in([db::expr(7_i64)])),
        );
        same(without_keys(&model, model.query(), &keys[1..]), Article::query());
    }
}
