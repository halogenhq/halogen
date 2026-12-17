use std::fmt::Display;

use laravel::cache;
use laravel::db::{self, Builder, FromRow, col};
use laravel::time::ToSpan;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Settings;

const TABLE: &str = "halogen_settings";

/// Whose group a row holds: the application's, or a tenant's by its key.
#[derive(Clone)]
pub(crate) struct Scope(String);

impl Scope {
    pub(crate) fn application() -> Self {
        Self(String::new())
    }

    pub(crate) fn tenant(key: impl Display) -> Self {
        Self(key.to_string())
    }

    /// A tenant's key as the panel holds it, the JSON of its model's key.
    pub(crate) fn tenant_key(key: Value) -> Self {
        match key {
            Value::String(key) => Self(key),
            key => Self(key.to_string()),
        }
    }
}

/// A group as its row holds it, and as the cache keeps it: its JSON, with its secrets encrypted, and the
/// number of saves that wrote it.
#[derive(Clone, Serialize, Deserialize, FromRow)]
struct Row {
    payload: String,
    revision: i64,
}

impl Row {
    fn empty() -> Self {
        Self {
            payload: "{}".to_owned(),
            revision: 0,
        }
    }
}

fn cache_key(name: &str, scope: &Scope) -> String {
    format!("halogen-settings:{name}:{}", scope.0)
}

fn query(name: &str, scope: &Scope) -> Builder {
    db::table(TABLE)
        .filter(col("name").eq(name.to_owned()))
        .filter(col("tenant").eq(scope.0.clone()))
}

async fn read(name: &str, scope: &Scope, locked: bool) -> laravel::Result<Option<Row>> {
    let query = query(name, scope);
    let query = if locked { query.lock_for_update() } else { query };
    query.first::<Row>().await
}

async fn cached(name: &str, scope: &Scope) -> laravel::Result<Row> {
    let cache = cache::memo()?;
    let key = cache_key(name, scope);
    if let Some(row) = cache.get::<Row>(&key).await? {
        return Ok(row);
    }
    let row = read(name, scope, false).await?.unwrap_or_else(Row::empty);
    // `add` keeps what a save put after this read began, where `put` would bring the old values back.
    cache.add(&key, &row, 1.days()).await?;
    Ok(row)
}

pub(crate) async fn load<S: Settings>(name: &'static str, scope: Scope) -> laravel::Result<S> {
    let row = cached(name, &scope).await?;
    let mut stored: Value = serde_json::from_str(&row.payload)?;
    walk(&mut stored, S::json_schema().as_value(), &mut |secret| {
        let text = secret.as_str().unwrap_or_default();
        *secret = Value::String(laravel::crypt::decrypt_string(text)?);
        Ok(())
    })?;
    let mut group = object(serde_json::to_value(S::default())?)?;
    group.extend(object(stored)?);
    Ok(serde_json::from_value(Value::Object(group))?)
}

pub(crate) async fn save<S: Settings>(name: &'static str, scope: Scope, group: &S) -> laravel::Result<()> {
    let mut values = serde_json::to_value(group)?;
    walk(&mut values, S::json_schema().as_value(), &mut |secret| {
        let text = secret.as_str().unwrap_or_default();
        *secret = Value::String(laravel::crypt::encrypt_string(text)?);
        Ok(())
    })?;
    let values = object(values)?;
    let row = db::transaction(async |_| {
        let current = read(name, &scope, true).await?;
        let mut payload = match &current {
            Some(row) => object(serde_json::from_str(&row.payload)?)?,
            None => Map::new(),
        };
        // The stored values that the struct doesn't declare stay, so a release that is rolled back finds them.
        payload.extend(values);
        let row = Row {
            payload: serde_json::to_string(&payload)?,
            revision: current.as_ref().map_or(0, |row| row.revision) + 1,
        };
        let now = laravel::now().timestamp();
        if current.is_some() {
            query(name, &scope)
                .update(db::values! {
                    payload: row.payload.clone(),
                    revision: row.revision,
                    updated_at: now,
                })
                .await?;
        } else {
            db::table(TABLE)
                .insert(db::values! {
                    name: name,
                    tenant: scope.0.clone(),
                    payload: row.payload.clone(),
                    revision: row.revision,
                    created_at: now,
                    updated_at: now,
                })
                .await?;
        }
        Ok(row)
    })
    .await?;
    let key = cache_key(name, &scope);
    db::after_commit(move || async move { cache::memo()?.put(&key, &row, 1.days()).await }).await
}

/// The group's revision, read with its row locked, which the first read inserts so that a save has a row to
/// lock too.
pub(crate) async fn version(name: &'static str, scope: Scope) -> laravel::Result<Option<String>> {
    if let Some(row) = read(name, &scope, true).await? {
        return Ok(Some(row.revision.to_string()));
    }
    let now = laravel::now().timestamp();
    db::table(TABLE)
        .insert_or_ignore(db::values! {
            name: name,
            tenant: scope.0.clone(),
            payload: "{}",
            revision: 0,
            created_at: now,
            updated_at: now,
        })
        .await?;
    let row = read(name, &scope, true).await?.unwrap_or_else(Row::empty);
    Ok(Some(row.revision.to_string()))
}

/// Calls `secret` on each value of `value` that `schema` says no read returns, a `Secret`'s, through the
/// objects and lists around it.
fn walk(
    value: &mut Value,
    schema: &Value,
    secret: &mut impl FnMut(&mut Value) -> laravel::Result<()>,
) -> laravel::Result<()> {
    if value.is_null() {
        return Ok(());
    }
    if schema.get("writeOnly") == Some(&Value::Bool(true)) {
        return secret(value);
    }
    if let (Value::Object(values), Some(Value::Object(properties))) = (&mut *value, schema.get("properties")) {
        for (name, schema) in properties {
            if let Some(value) = values.get_mut(name) {
                walk(value, schema, secret)?;
            }
        }
    }
    if let (Value::Array(items), Some(schema)) = (&mut *value, schema.get("items")) {
        for item in items {
            walk(item, schema, secret)?;
        }
    }
    if let Some(Value::Array(schemas)) = schema.get("anyOf") {
        for schema in schemas {
            walk(value, schema, secret)?;
        }
    }
    Ok(())
}

fn object(value: Value) -> laravel::Result<Map<String, Value>> {
    match value {
        Value::Object(values) => Ok(values),
        _ => Err(laravel::Error::msg(
            "a group of settings is a struct, whose JSON is an object",
        )),
    }
}
