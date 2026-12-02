use std::collections::BTreeSet;

use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::PanelUser;
use crate::{Panel, Resource, TableQuery};

/// The records to delete: the route keys in `keys`, or with `all`, every record that the table's
/// search and filters in the query string match, as the "select all" banner offers.
#[derive(Deserialize, Validate)]
struct BulkDeletion {
    #[serde(default)]
    keys: Vec<String>,
    #[serde(default)]
    all: bool,
}

/// Deletes the selected records under the `delete` policy of each, and reports what it skipped
/// rather than failing the whole selection.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Redirect> {
    let resource = panel.find(&slug)?;
    let input: BulkDeletion = request.json()?;
    let keys = if input.all {
        let query = TableQuery::parse(request.uri().query().unwrap_or_default());
        matching_keys(resource, &user, query).await?
    } else {
        input.keys.into_iter().collect::<BTreeSet<_>>().into_iter().collect()
    };
    let deleted = resource.destroy_many(&user, &keys).await?;
    let skipped = keys.len() as u64 - deleted;
    let kind = if deleted == 0 && skipped > 0 {
        "error"
    } else {
        "success"
    };
    inertia::flash("toast", json!({ "type": kind, "message": summary(deleted, skipped) }))?;
    Ok(Redirect::back())
}

/// The route keys of every record the query's search and filters match, read page by page in key
/// order. It stops at the last page, or at a page with no new keys for a paginator without pages.
async fn matching_keys<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
    query: TableQuery,
) -> laravel::Result<Vec<String>> {
    let key_name = resource.schema().record_route_key_name;
    let mut keys = BTreeSet::new();
    for page in 1.. {
        let query = TableQuery {
            sort: None,
            descending: false,
            page: Some(page),
            per_page: Some(100),
            ..query.clone()
        };
        let records = resource.index(user, query).await?;
        let found = records["data"].as_array().map(Vec::as_slice).unwrap_or_default();
        let before = keys.len();
        keys.extend(found.iter().filter_map(|record| route_key(&record[&key_name])));
        let last_page = records["last_page"].as_u64();
        if keys.len() == before || last_page.is_some_and(|last| page >= last) {
            break;
        }
    }
    Ok(keys.into_iter().collect())
}

fn route_key(value: &Value) -> Option<String> {
    match value {
        Value::String(key) => Some(key.clone()),
        Value::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

fn summary(deleted: u64, skipped: u64) -> String {
    match skipped {
        0 => format!("Deleted {deleted}."),
        _ => format!("Deleted {deleted}, skipped {skipped}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_what_was_deleted_and_skipped() {
        assert_eq!(summary(4, 0), "Deleted 4.");
        assert_eq!(summary(4, 1), "Deleted 4, skipped 1.");
        assert_eq!(summary(0, 2), "Deleted 0, skipped 2.");
    }

    #[test]
    fn route_keys_are_strings_or_numbers() {
        assert_eq!(route_key(&json!(42)).as_deref(), Some("42"));
        assert_eq!(route_key(&json!("hello-world")).as_deref(), Some("hello-world"));
        assert_eq!(route_key(&Value::Null), None);
    }
}
