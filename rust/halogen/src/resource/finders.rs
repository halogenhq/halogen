use std::any::type_name;
use std::collections::HashSet;

use laravel::db::{self, Builder};
use laravel::model::Model;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Map, Value};

use super::attributes::attribute_of;
use super::{RecordOptions, parse_key};
use crate::form::input::to_wire;
use crate::macro_support::boxed;
use crate::table::option_text;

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

/// The route keys of `records`, as URLs and a bulk action's selection name them.
///
/// # Errors
///
/// As [`route_key`] fails.
pub fn route_keys<M: Model + Serialize>(records: &[M]) -> laravel::Result<Vec<String>> {
    records.iter().map(route_key_of).collect()
}

fn named_by<M: Model>(key: &Value) -> laravel::Result<String> {
    option_text(key).ok_or_else(|| {
        let (name, route_key) = (M::META.name, M::META.route_key);
        laravel::Error::msg(format!("a `{name}` record serializes no route key `{route_key}`"))
    })
}

/// `records` as the options of a relationship, labelled as `options` labels them.
///
/// # Errors
///
/// Fails when a record doesn't serialize.
pub fn select_options<M: Model + Serialize>(
    records: &[M],
    options: &RecordOptions,
) -> laravel::Result<Vec<crate::schema::SelectOption>> {
    let key = M::META.key.name();
    records
        .iter()
        .map(|record| Ok(options.option(record, &record_json(record)?, key)))
        .collect()
}

/// The first record of `query`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn first_record<M: Model>(query: Builder<M>) -> laravel::Result<Option<M>> {
    boxed(|| query.first()).await
}

/// The record of `query` whose key is `key`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn find_record<M: Model>(query: Builder<M>, key: M::Key) -> laravel::Result<Option<M>> {
    boxed(|| query.find(key)).await
}

/// The page of `query`'s records that `options` asks for, with their total.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn offered_page<M: Model>(query: &Builder<M>, options: &RecordOptions) -> laravel::Result<Paginator<M>> {
    query.paginate(options.limit()).page(options.page()).await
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
pub async fn finds_every_key<M: Model>(query: Builder<M>, keys: &[String]) -> laravel::Result<bool> {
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

    use super::record_object;

    #[test]
    fn a_record_is_the_object_of_its_attributes_or_an_error_that_names_its_type() {
        let attributes = record_object::<String>(json!({ "id": 7 })).unwrap();
        assert_eq!(attributes["id"], 7);
        let error = record_object::<String>(json!("seven")).unwrap_err();
        assert!(error.to_string().contains("alloc::string::String"), "{error}");
    }
}
