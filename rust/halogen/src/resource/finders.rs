//! What a resource reads of its model's records whatever the model: their route keys, their keys
//! and whether a query finds each of some keys.

use std::collections::HashSet;

use laravel::db::{self, Builder};
use laravel::model::Model;
use serde_json::Value;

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
