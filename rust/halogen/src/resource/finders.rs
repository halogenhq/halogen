//! What a resource reads of its model's records whatever the model: their route keys, their keys
//! and whether a query finds each of some keys.

use std::any::type_name;
use std::collections::HashSet;

use laravel::db::{self, Builder};
use laravel::model::Model;
use serde_json::{Map, Value};

use super::parse_key;
use crate::table::option_text;

/// The route key of a record of `M`'s JSON, which URLs and a bulk action's selection name it by.
///
/// # Errors
///
/// A `500` that names the model and the column when the JSON holds no route key.
pub fn route_key<M: Model>(record: &Value) -> laravel::Result<String> {
    let name = M::META.route_key;
    option_text(&record[name])
        .ok_or_else(|| laravel::Error::msg(format!("a `{}` record serializes no route key `{name}`", M::META.name)))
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
