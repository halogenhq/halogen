use laravel::db;

use super::full_text::{found, full_text_match, ranked, relevance};
use super::model::ModelFacts;
use super::order::RelatedTrash;
use super::query::ModelQuery;
use super::search::{found_by_engine, trashed_scope};
use crate::global_search::{GlobalSearch, GlobalSearchColumn};
use crate::resource::BoxFuture;
use crate::table::{SearchMode, TableSpec};

/// Those of `records` outside the trash that match each term of `search` in one of `columns`, the
/// columns of `global` that the user may search, in the search mode of `table`: a full-text table's
/// index, ordered by relevance, when `columns` hold the text columns that it covers, and the engine's
/// records for a table that searches its model's search engine, when every field that the engine
/// matches is one of `columns`.
pub fn global_searched<'a>(
    model: &'a ModelFacts,
    records: ModelQuery,
    table: &'a TableSpec,
    global: &'a GlobalSearch,
    columns: &'a [GlobalSearchColumn],
    search: &'a str,
) -> BoxFuture<'a, ModelQuery> {
    Box::pin(async move {
        let records = trashed_scope(model, records, None);
        let mode = table.matching_search_mode();
        let (related, own): (Vec<&GlobalSearchColumn>, Vec<&GlobalSearchColumn>) =
            columns.iter().partition(|column| column.relation().is_some());
        // The engine matches a term in every text field of the model's index, so the search asks it only when each of
        // those is a column that the user may search, and otherwise searches the columns.
        let engine_fields = table.engine_text_fields();
        let engine_covers = !engine_fields.is_empty()
            && engine_fields
                .iter()
                .all(|field| own.iter().any(|column| column.name() == *field));
        if matches!(mode, SearchMode::Engine) && engine_covers {
            return Ok(found_by_engine(model, records, table, search).await?.0);
        }
        let index = global.full_text_columns(table, |name| model.is_text_column(name));
        let terms = table.search_terms(search);
        let own: Vec<&str> = own
            .into_iter()
            .map(GlobalSearchColumn::name)
            .filter(|name| index.as_ref().is_none_or(|index| !index.contains(name)))
            .collect();
        let term_mode = match mode {
            SearchMode::FullText | SearchMode::Engine => SearchMode::Contains,
            mode => mode,
        };
        let mut elsewhere = Vec::with_capacity(terms.len());
        for term in &terms {
            let mut conditions = Vec::new();
            for name in &own {
                let folded = table.is_search_folded(name);
                conditions.extend(
                    model
                        .search_condition(name, term, folded, term_mode, &RelatedTrash::default())
                        .await?,
                );
            }
            for column in &related {
                if let Some(name) = column.relation()
                    && let Some(relation) = model.relation(name)
                    && model.is_related_text(name, column.name())
                {
                    let folded = table.is_search_folded(&column.table_name());
                    let matches = model.text_matches(column.name(), term, folded, term_mode)?;
                    conditions.push(relation.relates(matches));
                }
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
        Ok(match relevance(model, table, &index, search)? {
            Some(relevance) => ranked(model, records, &relevance, relevance.direction),
            None => records,
        })
    })
}
