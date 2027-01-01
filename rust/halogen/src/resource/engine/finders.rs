use std::collections::{HashMap, HashSet};

use laravel::db::{self, Builder, Condition, Expr};
use laravel::model::Model;
use serde::Serialize;
use serde_json::Value;

use super::ResourceEngine;
use super::actions::title_of;
use super::query::ModelQuery;
use crate::form::input::to_wire;
use crate::form::options::operation_of;
use crate::form::{Field, field_of_page};
use crate::macro_support::boxed;
use crate::resource::attributes::attribute_of;
use crate::resource::{BoxFuture, ErasedRecord, RecordAbility, ResourceFacts, parse_key};
use crate::schema::CheckboxListOptions;
use crate::table::option_text;
use crate::table::tree::Tree;
use crate::{PanelUser, RecordLink, ResourcePage};

// The record that a URL names by its route key, which the schema advertises as `recordRouteKeyName`. A key that no record
// of the viewer's scope has is a `404`.
pub(crate) async fn find(engine: &dyn ResourceEngine, key: &str) -> laravel::Result<ErasedRecord<'static>> {
    engine
        .source()
        .find(key, false)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

// The record of `find`, locked until the transaction ends, or `None` when no record of the viewer's scope has the key.
pub(crate) async fn find_locked(
    engine: &dyn ResourceEngine,
    key: &str,
) -> laravel::Result<Option<ErasedRecord<'static>>> {
    engine.source().find(key, true).await
}

/// The route key of the record of the viewer's scope whose model key is `key`.
pub fn route_key_by_key<'a>(engine: Box<dyn ResourceEngine + 'a>, key: &'a str) -> BoxFuture<'a, Option<String>> {
    Box::pin(async move {
        let query = engine.query()?;
        let model = query.model();
        let Some(key) = model.parse_key(key) else {
            return Ok(None);
        };
        let record = query.scoped().filter(model.key_column().eq(key)).first(engine.slug());
        record
            .await?
            .map(|record| model.record().route_key_of(&record))
            .transpose()
    })
}

/// For each of `keys`, JSON values of the model's key, the URL of the page that the row of its record opens for the
/// viewer in the resource's list: its edit page when the policy's `update` allows the record, or else its View page when
/// `view` does. None for a record outside the viewer's scope, which one `in (..)` query reads.
pub fn record_links<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    facts: &'a ResourceFacts,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<String>>> {
    Box::pin(async move {
        let (query, slug) = (engine.query()?, engine.slug());
        let (model, records) = (query.model(), query.model().record());
        let mut wanted = HashSet::new();
        let wanted: Vec<Expr> = keys
            .iter()
            .filter(|key| records.key_text(key).is_some_and(|key| wanted.insert(key)))
            .filter_map(|key| model.decode_key(key))
            .collect();
        let mut links = HashMap::new();
        if !wanted.is_empty() {
            let reached = query.scoped().filter(model.key_column().is_in(wanted)).get().await?;
            for record in reached.iter(slug) {
                let Some(url) = link_of::<U>(&*engine, facts, &record).await? else {
                    continue;
                };
                if let Some(key) = records.key_text(&records.key_of(&record)?) {
                    links.insert(key, url);
                }
            }
        }
        Ok(keys
            .iter()
            .map(|key| links.get(&records.key_text(key)?).cloned())
            .collect())
    })
}

async fn link_of<U: PanelUser>(
    engine: &dyn ResourceEngine,
    facts: &ResourceFacts,
    record: &ErasedRecord<'_>,
) -> laravel::Result<Option<String>> {
    let pages = facts.record_pages;
    let route_key = engine.source().record().route_key_of(record)?;
    let page = if pages.edit && engine.allows(record, RecordAbility::Update).await?.allowed() {
        ResourcePage::Edit(route_key.as_str())
    } else if pages.view && engine.allows(record, RecordAbility::View).await?.allowed() {
        ResourcePage::View(route_key.as_str())
    } else {
        return Ok(None);
    };
    crate::resource_url::current_url::<U, str>(page, engine.slug(), facts.is_simple).map(Some)
}

/// For each of `keys`, what names its record to the viewer, whom [`viewable_records`] gives it, with the URL of the page
/// that they may open.
pub fn viewable_links<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    declares_view: bool,
    facts: &'a ResourceFacts,
    model_label: String,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<RecordLink>>> {
    Box::pin(async move {
        let records = engine.source().record();
        let mut links = HashMap::new();
        for record in viewable(&*engine, declares_view, keys).await?.into_iter().flatten() {
            let title = match title_of(&*engine, &record)?.filter(|title| !title.is_empty()) {
                Some(title) => title,
                None => records.route_key_of(&record)?,
            };
            let link = RecordLink {
                title,
                model_label: model_label.clone(),
                url: link_of::<U>(&*engine, facts, &record).await?,
            };
            if let Some(key) = records.key_text(&records.key_of(&record)?) {
                links.insert(key, link);
            }
        }
        Ok(keys
            .iter()
            .map(|key| links.get(&records.key_text(key)?).cloned())
            .collect())
    })
}

/// [`record_links`] of the records whose route keys are `keys`.
pub fn page_links<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    facts: &'a ResourceFacts,
    keys: &'a [String],
) -> BoxFuture<'a, Vec<Option<String>>> {
    Box::pin(async move {
        let source = engine.source();
        let mut links = HashMap::new();
        let reached = source.find_all(keys).await?;
        for record in reached.iter(engine.slug()) {
            if let Some(url) = link_of::<U>(&*engine, facts, &record).await? {
                links.insert(source.record().route_key_of(&record)?, url);
            }
        }
        Ok(keys.iter().map(|key| links.get(key).cloned()).collect())
    })
}

/// For each of `keys`, the URL that answers a peek at its record, when [`viewable_records`] gives it.
pub fn peek_links<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    declares_view: bool,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<String>>> {
    Box::pin(async move {
        let (facts, slug) = (engine.query()?.model().record().clone(), engine.slug().to_owned());
        let records = viewable_records(engine, declares_view, keys).await?;
        let mut links = HashMap::new();
        for record in records.iter().flatten() {
            let route_key = facts.route_key_of(record)?;
            let page = crate::resource_url::current_url::<U, str>(ResourcePage::View(&route_key), &slug, false)?;
            if let Some(key) = facts.key_text(&facts.key_of(record)?) {
                links.insert(key, format!("{page}/peek"));
            }
        }
        Ok(keys
            .iter()
            .map(|key| links.get(&facts.key_text(key)?).cloned())
            .collect())
    })
}

/// For each of `keys`, JSON values of the model's key, its record of the viewer's scope when the policy's `view`
/// allows it, or `update` for a policy without `view`, as one `in (..)` query reads them. A key that `keys` repeats
/// gives its record once.
pub fn viewable_records<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    declares_view: bool,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<ErasedRecord<'static>>>> {
    Box::pin(async move { viewable(&*engine, declares_view, keys).await })
}

async fn viewable(
    engine: &dyn ResourceEngine,
    declares_view: bool,
    keys: &[Value],
) -> laravel::Result<Vec<Option<ErasedRecord<'static>>>> {
    let (query, slug) = (engine.query()?, engine.slug());
    let (model, facts) = (query.model(), query.model().record());
    let mut wanted = HashSet::new();
    let wanted: Vec<Expr> = keys
        .iter()
        .filter(|key| facts.key_text(key).is_some_and(|key| wanted.insert(key)))
        .filter_map(|key| model.decode_key(key))
        .collect();
    let mut viewable = HashMap::new();
    if !wanted.is_empty() {
        let ability = if declares_view {
            RecordAbility::View
        } else {
            RecordAbility::Update
        };
        let records = query.scoped().filter(model.key_column().is_in(wanted)).get().await?;
        for record in records.iter(slug) {
            if !engine.allows(&record, ability).await?.allowed() {
                continue;
            }
            if let Some(key) = facts.key_text(&facts.key_of(&record)?) {
                viewable.insert(key, facts.copy(&record)?);
            }
        }
    }
    Ok(keys.iter().map(|key| viewable.remove(&facts.key_text(key)?)).collect())
}

/// The options that the related value of the field `field` offers the viewer for the record of the viewer's scope
/// whose route key is `key`, or for a new record without one: `None` when the form keeps no such value under `field`.
/// A record outside the scope is a `404`, and one whose View and edit pages the policy keeps from the viewer a `403`.
pub(crate) fn related_options<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    field: &'a str,
    key: Option<&'a str>,
) -> BoxFuture<'a, Option<CheckboxListOptions>> {
    Box::pin(async move {
        let user = engine.viewer().user().ok_or_else(|| laravel::abort(403))?;
        let edit = engine.edit_form();
        let plugins = edit
            .form
            .fields()
            .filter(|candidate| candidate.related_value().is_some());
        let asked = field_of_page(plugins, field, operation_of(key)).and_then(Field::related_value);
        let Some(value) = asked.or_else(|| edit.related_values().find(|value| value.name() == field)) else {
            return Ok(None);
        };
        let record = match key {
            Some(key) => {
                let record = find(&*engine, key).await?;
                let opens = engine.allows(&record, RecordAbility::View).await?.allowed()
                    || engine.allows(&record, RecordAbility::Update).await?.allowed();
                if !opens {
                    return Err(laravel::abort(403));
                }
                Some(record)
            }
            None => None,
        };
        value.options(record.as_ref(), user.as_any()).await
    })
}

/// Several records have the value that a row of an import names one by, so the row writes none of them.
#[derive(Debug)]
pub(crate) struct SeveralRecords;

impl std::fmt::Display for SeveralRecords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("several records match a row of the import")
    }
}

impl std::error::Error for SeveralRecords {}

/// A row of an import wrote nothing: another one held its record for too long, or the cache is away.
#[derive(Debug)]
pub(crate) struct RecordNotLocked(pub(crate) laravel::Error);

impl std::fmt::Display for RecordNotLocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the import couldn't lock the record of a row: {}", self.0)
    }
}

impl std::error::Error for RecordNotLocked {}

/// The record that `query` finds for a row of an import, which fails with [`SeveralRecords`] on a second one.
pub(crate) async fn only(query: ModelQuery, slug: &str) -> laravel::Result<Option<ErasedRecord<'static>>> {
    let mut found = query.limit(2).get().await?.into_owned(slug);
    if found.len() > 1 {
        return Err(SeveralRecords.into());
    }
    Ok(found.pop())
}

/// The key of the record of the viewer's scope whose column `name` holds `value`, or `None` for a
/// name that isn't a column of the model's or a value that its column can't hold. Several of them
/// are an error.
pub fn find_key<'a>(engine: Box<dyn ResourceEngine + 'a>, name: &'a str, value: Value) -> BoxFuture<'a, Option<Value>> {
    Box::pin(async move {
        let query = engine.query()?;
        let model = query.model();
        let Some(value) = model.has_column(name).then(|| model.literal(name, value)).flatten() else {
            return Ok(None);
        };
        let record = only(query.scoped().filter(model.column(name).eq(value)), engine.slug()).await?;
        record.map(|record| model.record().key_of(&record)).transpose()
    })
}

// As many records as a tree select offers.
const TREE_LIMIT: usize = 1000;

/// Whether the record whose route key is `record`, or one that isn't created yet for none, may sit in `tree` under the
/// one whose key is `above`, whatever the resource's query scope. It locks each row that it reads until the transaction
/// ends, so that two saves that move records at once can't close a loop between them.
pub(crate) async fn tree_takes(
    engine: &dyn ResourceEngine,
    tree: Tree,
    record: Option<&str>,
    above: &Value,
) -> laravel::Result<bool> {
    if record.is_none() && tree.max_depth.is_none() {
        return Ok(true);
    }
    let model = engine.query()?.model();
    let (mut key, mut ancestors) = (above.clone(), HashSet::new());
    while let Some(id) = model.decode_key(&key)
        && ancestors.len() < TREE_LIMIT
        && ancestors.insert(option_text(&key))
    {
        let found = model.query().filter(model.key_column().eq(id)).lock_for_update();
        let Some(found) = found.first(engine.slug()).await? else {
            break;
        };
        if Some(model.record().route_key_of(&found)?.as_str()) == record {
            return Ok(false);
        }
        key = model.record().attribute(&found, tree.parent)?;
    }
    let Some(max_depth) = tree.max_depth else {
        return Ok(true);
    };
    // How many levels start at the record, read no further than one past the most.
    let mut height = 0_u64;
    let mut level = match record.and_then(|record| model.parse_route_key(record)) {
        Some(key) => model.query().filter(model.route_key_column().eq(key)).keys().await?,
        None => Vec::new(),
    };
    while !level.is_empty() && height <= max_depth {
        height += 1;
        let under = model.query().filter(model.column(tree.parent).is_in(level));
        level = under.lock_for_update().keys().await?;
    }
    Ok(ancestors.len() as u64 + height.max(1) <= max_depth)
}

/// `record` as the wire holds it.
///
/// # Errors
///
/// Fails when the record doesn't serialize.
pub fn record_json<M: Serialize>(record: &M) -> laravel::Result<Value> {
    Ok(to_wire(serde_json::to_value(record)?))
}

/// The route key of a record of `M`'s JSON, which URLs and a bulk action's selection name it by.
///
/// # Errors
///
/// A `500` that names the model and the column when the JSON holds no route key.
pub fn route_key<M: Model>(record: &Value) -> laravel::Result<String> {
    named_by::<M>(&record[M::META.route_key])
}

/// The route key of `record`, which URLs and a bulk action's selection name it by.
///
/// # Errors
///
/// As [`route_key`] fails.
pub fn route_key_of<M: Model + Serialize>(record: &M) -> laravel::Result<String> {
    named_by::<M>(&attribute_of(record, M::META.route_key)?)
}

fn named_by<M: Model>(key: &Value) -> laravel::Result<String> {
    option_text(key).ok_or_else(|| {
        let (name, route_key) = (M::META.name, M::META.route_key);
        laravel::Error::msg(format!("a `{name}` record serializes no route key `{route_key}`"))
    })
}

/// The first record of `query`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn first_record<M: Model>(query: Builder<M>) -> laravel::Result<Option<M>> {
    boxed(|| query.first()).await
}

/// The columns of `M` that a create must set.
pub fn required_columns<M: Model>() -> Vec<&'static str> {
    M::META
        .columns
        .iter()
        .filter(|column| column.required)
        .map(|column| column.name)
        .collect()
}

/// The key of `record`, which a `unique` rule ignores on edit.
///
/// # Panics
///
/// When the model's columns leave out its key, which `#[model]` never does.
pub fn key_value<M: Model>(record: &M) -> db::Value<'_> {
    let key = M::META.key.name();
    let column = M::META
        .columns
        .iter()
        .find(|column| column.name == key)
        .expect("a model's columns include its key");
    (column.value)(record)
}

/// `builder` matching no record: what a guest reaches through a hook that takes `&User`, and a
/// nested resource that no parent record binds.
pub fn reaches_nothing<M: Model>(builder: Builder<M>) -> Builder<M> {
    builder.filter(no_record::<M>())
}

/// The condition that no record of `M` meets.
pub fn no_record<M: Model>() -> Condition {
    M::META.key.is_in(Vec::<M::Key>::new())
}

/// Whether `query` finds a record for each of `keys`, its model's keys as text, which one `in (..)`
/// query counts. A key that isn't one of the model's finds none.
///
/// # Errors
///
/// Fails when the count fails.
pub(crate) async fn finds_every_key<M: Model>(query: Builder<M>, keys: &[String]) -> laravel::Result<bool> {
    let Some(keys) = keys
        .iter()
        .map(|key| parse_key::<M::Key>(key).ok())
        .collect::<Option<HashSet<M::Key>>>()
    else {
        return Ok(false);
    };
    if keys.is_empty() {
        return Ok(true);
    }
    let count = keys.len() as u64;
    let found = query
        .filter(M::META.key.is_in(keys.into_iter().collect::<Vec<_>>()))
        .count()
        .await?;
    Ok(found == count)
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Article;
    use super::required_columns;

    #[test]
    fn a_create_sets_every_column_but_the_key_and_the_optional_ones() {
        assert_eq!(required_columns::<Article>(), ["author_id", "votes", "is_featured"]);
    }
}
