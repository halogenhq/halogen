use std::collections::{HashMap, HashSet};

use laravel::db::{self, Direction};
use laravel::pagination::Paginator;
use serde_json::Value;

use super::ResourceEngine;
use super::model::ModelFacts;
use super::query::ModelQuery;
use super::records::Records;
use super::search::trashed_scope;
use super::viewer::ErasedUser;
use crate::PanelUser;
use crate::form::OPTIONS_LIMIT;
use crate::form::translatable::searched_locales;
use crate::macro_support::table_for;
use crate::resource::{BoxFuture, Choices, ErasedRecord, RecordOptions, Resource};
use crate::schema::{self, SelectOption};
use crate::table::TableSpec;
use crate::table::search::Place;

/// The page of the records that a relationship offers the viewer, as `options` asks for it.
pub fn record_options<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    options: &'a RecordOptions,
) -> BoxFuture<'a, Paginator<SelectOption>> {
    Box::pin(async move {
        let model = engine.query()?.model();
        // The key after the title keeps the pages apart when two records share a title.
        let records = searched(&*engine, offered(&*engine, options)?, options).await?;
        let (records, page) = model
            .order_by_title(records, options.title())
            .await?
            .order_by(model.key_column().order(Direction::Asc))
            .page(options.limit(), options.page())
            .await?;
        Ok(Paginator::new(
            labelled(&*engine, &records, options)?,
            page.total(),
            page.per_page(),
            page.current_page(),
        ))
    })
}

/// The option of each of `keys`, in their order, or `None` for a record that the relationship doesn't
/// offer the viewer.
pub fn record_options_for<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    options: &'a RecordOptions,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<SelectOption>>> {
    Box::pin(async move {
        let (model, slug) = (engine.query()?.model(), engine.slug());
        let facts = model.record();
        let asked: Vec<_> = keys.iter().map(|key| facts.key_text(key)).collect();
        let wanted: HashMap<&str, _> = asked
            .iter()
            .zip(keys)
            .filter_map(|(text, key)| Some((text.as_deref()?, model.decode_key(key)?)))
            .collect();
        let mut found = HashMap::new();
        if !wanted.is_empty() {
            let records = offered(&*engine, options)?
                .filter(model.key_column().is_in(wanted.into_values()))
                .get()
                .await?;
            for record in records.iter(slug) {
                let json = option_values(&*engine, &record, options)?;
                if let Some(key) = facts.key_text(&json[facts.key]) {
                    found.insert(key, options.option(&record, &json, facts.key));
                }
            }
        }
        Ok(asked.iter().map(|key| found.get(key.as_deref()?).cloned()).collect())
    })
}

/// The titles that the resource's write events give the records whose keys are `keys`, by key, in the viewer's scope.
pub fn reported_titles<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<SelectOption>> {
    Box::pin(async move {
        let query = engine.query()?;
        let model = query.model();
        let facts = model.record();
        let wanted: Vec<_> = keys.iter().filter_map(|key| model.decode_key(key)).collect();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let records = trashed_scope(model, query.scoped(), None)
            .filter(model.key_column().is_in(wanted))
            .get()
            .await?;
        let mut titles = Vec::new();
        for record in records.iter(engine.slug()) {
            let key = facts.key_text(&facts.json(&record)?[facts.key]);
            if let (Some(key), Some(title)) = (key, engine.reported_title(&record)?) {
                titles.push(SelectOption::new(key, title));
            }
        }
        Ok(titles)
    })
}

/// Those of `keys`, as text, that no record of the model has, whatever the resource's query scope.
pub fn missing_keys<'a>(engine: Box<dyn ResourceEngine + 'a>, keys: &'a [Value]) -> BoxFuture<'a, Vec<String>> {
    Box::pin(async move {
        let model = engine.query()?.model();
        let facts = model.record();
        let wanted: Vec<_> = keys
            .iter()
            .filter_map(|key| Some((facts.key_text(key)?, model.decode_key(key)?)))
            .collect();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let column = model.key_column();
        let records = model
            .query()
            .filter(column.is_in(wanted.iter().map(|(_, key)| key.clone())))
            .get()
            .await?;
        let mut held = HashSet::new();
        for record in records.iter(engine.slug()) {
            held.extend(facts.key_text(&facts.json(&record)?[facts.key]));
        }
        Ok(wanted
            .into_iter()
            .map(|(key, _)| key)
            .filter(|key| !held.contains(key))
            .collect())
    })
}

/// Whether the relationship offers the viewer the record of each of `keys`, which one `in (..)`
/// query counts. A key that isn't one of the model's finds none.
pub fn can_choose<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    options: &'a RecordOptions,
    keys: &'a [String],
) -> BoxFuture<'a, bool> {
    Box::pin(async move {
        let model = engine.query()?.model();
        let offered = offered(&*engine, options)?;
        let Some(keys) = model.parse_keys(keys) else {
            return Ok(false);
        };
        if keys.is_empty() {
            return Ok(true);
        }
        let count = keys.len() as u64;
        let found = offered.filter(model.key_column().is_in(keys)).count().await?;
        Ok(found == count)
    })
}

/// Those of `records`, the records of the related resource's scope, that a relation manager's Attach or
/// Associate offers the viewer: as the action's `query_with` narrows them, without those of `related`,
/// the records that the owner already has.
pub fn linkable(
    engine: &dyn ResourceEngine,
    records: ModelQuery,
    related: Option<ModelQuery>,
    options: &RecordOptions,
) -> laravel::Result<ModelQuery> {
    let key = engine.query()?.model().key_column();
    let records = match related {
        Some(related) => records.filter(!key.clone().is_in(related.select_column(key))),
        None => records,
    };
    narrowed(engine, records, options)
}

/// The options of those of `records` that match the search of `options`, by title.
pub fn link_options<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    records: ModelQuery,
    options: &'a RecordOptions,
) -> BoxFuture<'a, Vec<SelectOption>> {
    Box::pin(async move {
        let model = engine.query()?.model();
        let records = searched(&*engine, records, options).await?;
        let records = model
            .order_by_title(records, options.title())
            .await?
            .limit(options.limit())
            .get()
            .await?;
        labelled(&*engine, &records, options)
    })
}

/// Gives each relationship filter of `table` in `schema`, of the relations `filters`, the options that
/// its related resource in `related` offers `user`: one record more than the page carries, which tells
/// that the filter searches the rest, and none to a guest or to a filter that searches them all. A
/// select filter's `options_with` gives `user` its options too.
pub fn offer_related<'a, U: PanelUser>(
    table: &'a TableSpec,
    filters: &'a [&'a str],
    user: Option<&'a U>,
    related: &'a [(&'a str, &'a dyn Resource<U>)],
    schema: &'a mut schema::Table,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        let table = table_for(table, user).await?;
        for &filter in filters {
            let mut options = Vec::new();
            if let Some(user) = user
                && table.loads_relationship_options(filter)
                && let Some((_, resource)) = related.iter().find(|(name, _)| *name == filter)
                && let Some(asked) = table.relationship_options(filter, OPTIONS_LIMIT + 1)
            {
                options = resource.reads().record_options(user, &asked).await?.into_items();
            }
            table.fill_relationship_options(schema, filter, options);
        }
        if let Some(user) = user {
            table.fill_loaded_options(schema, ErasedUser::new(user)).await?;
        }
        Ok(())
    })
}

// Those of `matching`, the records that a table's query finds, that the table may choose. A closure of the host's
// narrows them in a subquery, since an order that it adds would come before the table's.
pub(super) fn choosable(
    engine: &dyn ResourceEngine,
    matching: ModelQuery,
    choices: &Choices,
) -> laravel::Result<ModelQuery> {
    let (model, options) = (engine.query()?.model(), &choices.options);
    let offered = match &choices.linkable {
        Some(linkable) => linkable.clone(),
        None if options.modifies_query() => offered(engine, options)?,
        None => return Ok(selectable(model, matching, options)),
    };
    let key = model.key_column();
    Ok(matching.filter(key.clone().is_in(offered.select_column(key))))
}

// The records of the viewer's scope that a relationship offers: as it narrows them, without the record
// being edited when it ignores it.
fn offered(engine: &dyn ResourceEngine, options: &RecordOptions) -> laravel::Result<ModelQuery> {
    let query = engine.query()?;
    narrowed(engine, selectable(query.model(), query.scoped(), options), options)
}

fn selectable(model: &ModelFacts, records: ModelQuery, options: &RecordOptions) -> ModelQuery {
    let records = trashed_scope(model, records, None);
    match options.except().and_then(|key| model.parse_route_key(key)) {
        Some(key) => records.filter(model.route_key_column().ne(key)),
        None => records,
    }
}

fn narrowed(engine: &dyn ResourceEngine, records: ModelQuery, options: &RecordOptions) -> laravel::Result<ModelQuery> {
    options.modify_query(records, engine.viewer().user())
}

async fn searched(
    engine: &dyn ResourceEngine,
    records: ModelQuery,
    options: &RecordOptions,
) -> laravel::Result<ModelQuery> {
    let Some(term) = options.search() else {
        return Ok(records);
    };
    let (model, table) = (engine.query()?.model(), engine.table());
    let mut conditions = Vec::new();
    for name in options.search_columns() {
        conditions.push(if model.is_translated(name).await {
            model.translation_matches(
                &model.qualified(name),
                &searched_locales().await,
                term,
                true,
                Place::Within,
            )?
        } else {
            let mode = table.column_search_mode(name);
            model.text_matches(model.column(name), term, true, mode, Place::Within)?
        });
    }
    Ok(records.filter(db::any(conditions)))
}

pub(super) fn labelled(
    engine: &dyn ResourceEngine,
    records: &Records,
    options: &RecordOptions,
) -> laravel::Result<Vec<SelectOption>> {
    let facts = engine.source().record();
    records
        .iter(engine.slug())
        .map(|record| {
            let json = option_values(engine, &record, options)?;
            Ok(options.option(&record, &json, facts.key))
        })
        .collect()
}

// The values that an option is built from, with the title as the panel's driver translates it.
fn option_values(
    engine: &dyn ResourceEngine,
    record: &ErasedRecord<'_>,
    options: &RecordOptions,
) -> laravel::Result<Value> {
    let mut json = engine.source().record().json(record)?;
    if let Some(title) = engine.translated(record, options.title())? {
        json[options.title()] = title.into();
    }
    Ok(json)
}
