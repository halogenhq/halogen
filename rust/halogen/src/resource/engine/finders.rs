use std::any::type_name;
use std::collections::{HashMap, HashSet};

use laravel::db::{self, Builder, Expr};
use laravel::model::Model;
use serde::Serialize;
use serde_json::{Map, Value};

use super::ResourceEngine;
use super::query::ModelQuery;
use crate::form::input::to_wire;
use crate::macro_support::boxed;
use crate::resource::attributes::attribute_of;
use crate::resource::{BoxFuture, ErasedRecord, RecordAbility, parse_key};
use crate::schema::CheckboxListOptions;
use crate::table::option_text;
use crate::{PanelUser, ResourcePage};

// The record that a URL names by its route key, which the schema advertises as `recordRouteKeyName`. A key that doesn't
// parse, or that no record of the viewer's scope has, is a `404`.
pub(crate) async fn find(engine: &dyn ResourceEngine, key: &str) -> laravel::Result<ErasedRecord<'static>> {
    let key = engine.model().parse_route_key(key).ok_or_else(|| laravel::abort(404))?;
    by_route_key(engine, key)
        .first(engine.slug())
        .await?
        .ok_or_else(|| laravel::abort(404))
}

// The record of `find`, locked until the transaction ends, or `None` when the key doesn't parse or no record of the
// viewer's scope has it.
pub(crate) async fn find_locked(
    engine: &dyn ResourceEngine,
    key: &str,
) -> laravel::Result<Option<ErasedRecord<'static>>> {
    let Some(key) = engine.model().parse_route_key(key) else {
        return Ok(None);
    };
    by_route_key(engine, key).lock_for_update().first(engine.slug()).await
}

fn by_route_key(engine: &dyn ResourceEngine, key: Expr) -> ModelQuery {
    engine.scoped().filter(engine.model().route_key_column().eq(key))
}

/// The route key of the record of the viewer's scope whose model key is `key`.
pub fn route_key_by_key<'a>(engine: Box<dyn ResourceEngine + 'a>, key: &'a str) -> BoxFuture<'a, Option<String>> {
    Box::pin(async move {
        let model = engine.model();
        let Some(key) = model.parse_key(key) else {
            return Ok(None);
        };
        let record = engine.scoped().filter(model.key_column().eq(key)).first(engine.slug());
        record.await?.map(|record| model.route_key_of(&record)).transpose()
    })
}

/// For each of `keys`, JSON values of the model's key, the URL of the page of its record that the viewer
/// may open: its View page when `declares_view` and the policy's `view` allows the record, or else its edit
/// page when `update` does. None for a record outside the viewer's scope, which one `in (..)` query reads.
pub fn record_links<'a, U: PanelUser>(
    engine: Box<dyn ResourceEngine + 'a>,
    declares_view: bool,
    simple: bool,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<String>>> {
    Box::pin(async move {
        let (model, slug) = (engine.model(), engine.slug());
        let mut wanted = HashSet::new();
        let wanted: Vec<Expr> = keys
            .iter()
            .filter(|key| model.key_text(key).is_some_and(|key| wanted.insert(key)))
            .filter_map(|key| model.decode_key(key))
            .collect();
        let mut links = HashMap::new();
        if !wanted.is_empty() {
            let records = engine.scoped().filter(model.key_column().is_in(wanted)).get().await?;
            for record in records.iter(slug) {
                let opens_view = declares_view && engine.allows(&record, RecordAbility::View).await?.allowed();
                let route_key = model.route_key_of(&record)?;
                let page = if opens_view {
                    ResourcePage::View(route_key.as_str())
                } else if engine.allows(&record, RecordAbility::Update).await?.allowed() {
                    ResourcePage::Edit(route_key.as_str())
                } else {
                    continue;
                };
                if let Some(key) = model.key_text(&model.key_of(&record)?) {
                    links.insert(key, crate::resource_url::current_url::<U, str>(page, slug, simple)?);
                }
            }
        }
        Ok(keys
            .iter()
            .map(|key| links.get(&model.key_text(key)?).cloned())
            .collect())
    })
}

/// For each of `keys`, JSON values of the model's key, its record of the viewer's scope when the policy's `view`
/// allows it, or `update` for a policy without `view`, as one `in (..)` query reads them.
pub fn viewable_records<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    declares_view: bool,
    keys: &'a [Value],
) -> BoxFuture<'a, Vec<Option<ErasedRecord<'static>>>> {
    Box::pin(async move {
        let (model, slug) = (engine.model(), engine.slug());
        let mut wanted = HashSet::new();
        let wanted: Vec<Expr> = keys
            .iter()
            .filter(|key| model.key_text(key).is_some_and(|key| wanted.insert(key)))
            .filter_map(|key| model.decode_key(key))
            .collect();
        let mut viewable = HashMap::new();
        if !wanted.is_empty() {
            let ability = if declares_view {
                RecordAbility::View
            } else {
                RecordAbility::Update
            };
            let records = engine.scoped().filter(model.key_column().is_in(wanted)).get().await?;
            for record in records.iter(slug) {
                if !engine.allows(&record, ability).await?.allowed() {
                    continue;
                }
                if let Some(key) = model.key_text(&model.key_of(&record)?) {
                    viewable.insert(key, model.copy(&record)?);
                }
            }
        }
        Ok(keys.iter().map(|key| viewable.remove(&model.key_text(key)?)).collect())
    })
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
        let Some(value) = edit.related_values().find(|value| value.name() == field) else {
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

/// The key of the first record of the viewer's scope whose column `name` holds `value`, or `None`
/// for a name that isn't a column of the model's or a value that its column can't hold.
pub fn find_key<'a>(engine: Box<dyn ResourceEngine + 'a>, name: &'a str, value: Value) -> BoxFuture<'a, Option<Value>> {
    Box::pin(async move {
        let model = engine.model();
        let Some(value) = model.has_column(name).then(|| model.literal(name, value)).flatten() else {
            return Ok(None);
        };
        let record = engine
            .scoped()
            .filter(model.column(name).eq(value))
            .first(engine.slug());
        record.await?.map(|record| model.key_of(&record)).transpose()
    })
}

/// The route key of the record whose key is `key`, and the key of its `parent` in the model's tree,
/// whatever the resource's query scope. It locks the record until the transaction ends.
pub fn tree_node<'a>(
    engine: Box<dyn ResourceEngine + 'a>,
    parent: &'a str,
    key: &'a Value,
) -> BoxFuture<'a, Option<(String, Value)>> {
    Box::pin(async move {
        let model = engine.model();
        let Some(key) = model.decode_key(key) else {
            return Ok(None);
        };
        let record = model
            .query()
            .lock_for_update()
            .filter(model.key_column().eq(key))
            .first(engine.slug());
        let Some(record) = record.await? else {
            return Ok(None);
        };
        let json = model.json(&record)?;
        Ok(Some((model.route_key_in(&json)?, json[parent].clone())))
    })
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

/// `json`, a record of `M` or the projection of one, as the object of its attributes.
///
/// # Errors
///
/// A `500` that names `M` when the record serializes as anything but an object.
pub fn record_object<M: ?Sized>(json: Value) -> laravel::Result<Map<String, Value>> {
    match json {
        Value::Object(attributes) => Ok(attributes),
        _ => Err(laravel::Error::msg(format!(
            "a record of `{}` serializes as something other than an object of its attributes",
            type_name::<M>()
        ))),
    }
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
    builder.filter(M::META.key.is_in(Vec::<M::Key>::new()))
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
    use serde_json::json;

    use super::super::fixtures::Article;
    use super::{record_object, required_columns};

    #[test]
    fn a_create_sets_every_column_but_the_key_and_the_optional_ones() {
        assert_eq!(required_columns::<Article>(), ["author_id", "votes", "is_featured"]);
    }

    #[test]
    fn a_record_is_the_object_of_its_attributes_or_an_error_that_names_its_type() {
        let attributes = record_object::<String>(json!({ "id": 7 })).unwrap();
        assert_eq!(attributes["id"], 7);
        let error = record_object::<String>(json!("seven")).unwrap_err();
        assert!(error.to_string().contains("alloc::string::String"), "{error}");
    }
}
