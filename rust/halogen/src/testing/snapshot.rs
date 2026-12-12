use std::any::TypeId;
use std::path::PathBuf;
use std::str::FromStr;

use laravel::time::{Timestamp, civil};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::http::PanelUser;
use crate::http::handlers::resources::visible_schema;
use crate::{ModelResource, Resource};

/// What a redacted value reads in a snapshot.
const REDACTED: &str = "[redacted]";

/// Asserts that the schema of the resource `R`, as `user`, whose role is `role`, may see it, is the
/// one in `tests/snapshots/<slug>.<role>.json` under the host crate, such as `posts.admin.json`, a
/// nested resource's under its own slug, such as `agenda-items.admin.json`. A
/// missing or stale snapshot is rewritten and the assertion fails, so that a change to what a role may
/// see shows in the diff of its own file, to review and commit.
///
/// The snapshot is the schema that every page of the resource sends, its form and its list's table,
/// with no relationship filter's options, which are records rather than what the role may see.
/// Before it is compared, it is redacted so that it holds the same on every run and machine:
///
/// - the application's URL, `APP_URL`, which begins the host URLs, reads `{APP_URL}`;
/// - a date and time, such as a field's default of now, reads `[timestamp]`;
/// - the default that a field's `default_with` gives the user, such as their own key as a post's
///   author, reads `[default_with]`;
/// - the value of a CSRF token, a password, a secret or an API key, by its key, such as `_token`,
///   `csrfToken`, `password`, `client_secret` or `api_key`, reads `[redacted]`, and so does a URL's
///   `signature`.
///
/// ```ignore
/// #[laravel::test]
/// async fn each_role_sees_its_own_post_form(_app: Application) -> laravel::Result<()> {
///     let admin = User::factory().admin().create().await?;
///     assert_schema_snapshot::<PostResource>(&admin, Role::Admin).await
/// }
/// ```
///
/// # Panics
///
/// Panics when the snapshot is missing or stale, after rewriting it, and when `role` isn't serialized
/// as a string.
pub async fn assert_schema_snapshot<R>(user: &R::User, role: impl Serialize) -> laravel::Result<()>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
{
    let slug = R::default().identity().slug().to_owned();
    let panel = crate::panel::current::<R::User>().await?;
    // A nested resource isn't at its slug alone, so it is found by its model under its parent's.
    let resource = match panel.find(&slug) {
        Ok(resource) => resource,
        Err(_) => panel
            .resources
            .iter()
            .find(|resource| {
                resource.identity().slug() == slug && resource.identity().model() == TypeId::of::<R::Model>()
            })
            .ok_or_else(|| laravel::abort(404))?,
    };
    let (schema, access) = visible_schema(&**resource, user).await?;
    let mut snapshot = serde_json::to_value(schema)?;
    redact_user_defaults(&mut snapshot["form"], &access.defaults());
    redact(&mut snapshot, laravel::config().app.url.trim_end_matches('/'));
    let role = match serde_json::to_value(role)? {
        Value::String(role) => role,
        role => panic!("a role names its snapshot's file, which {role} can't"),
    };
    let directory = std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(PathBuf::new, PathBuf::from);
    let path = directory.join("tests/snapshots").join(format!("{slug}.{role}.json"));
    let expected = serde_json::to_string_pretty(&snapshot)? + "\n";
    let actual = std::fs::read_to_string(&path).ok();
    if actual.as_deref() != Some(expected.as_str()) {
        std::fs::create_dir_all(path.parent().unwrap_or(&directory))?;
        std::fs::write(&path, &expected)?;
        let what = match actual {
            Some(_) => "was stale and has been rewritten",
            None => "didn't exist and has been written",
        };
        panic!("{} {what}; review and commit it", path.display());
    }
    Ok(())
}

/// Redacts the `default` of each field of `form` that `default_with` starts with a value of the
/// user's own, such as their key, by the field's name in `defaults`.
fn redact_user_defaults(form: &mut Value, defaults: &Map<String, Value>) {
    match form {
        Value::Object(object) => {
            let is_user_default = object
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|name| defaults.contains_key(name));
            for (key, value) in object {
                match is_user_default && key == "default" {
                    true => *value = Value::String("[default_with]".into()),
                    false => redact_user_defaults(value, defaults),
                }
            }
        }
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| redact_user_defaults(value, defaults)),
        _ => {}
    }
}

/// Redacts `value` for a snapshot (see [`assert_schema_snapshot`]), where `app_url` is the
/// application's URL without its trailing slash.
fn redact(value: &mut Value, app_url: &str) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                match is_secret(key) {
                    true => *value = Value::String(REDACTED.into()),
                    false => redact(value, app_url),
                }
            }
        }
        Value::Array(values) => values.iter_mut().for_each(|value| redact(value, app_url)),
        Value::String(text) if is_timestamp(text) => *text = "[timestamp]".into(),
        Value::String(text) => {
            if !app_url.is_empty() && text.starts_with(app_url) {
                text.replace_range(..app_url.len(), "{APP_URL}");
            }
            if let Some((url, query)) = text.split_once('?') {
                *text = format!("{url}?{}", redact_signature(query));
            }
        }
        _ => {}
    }
}

/// Whether the value of `key` is a CSRF token, a password, a secret or an API key, by its name in
/// any case, with or without `_` and `-`.
fn is_secret(key: &str) -> bool {
    let key: String = key
        .chars()
        .filter(|character| !matches!(character, '_' | '-'))
        .flat_map(char::to_lowercase)
        .collect();
    ["token", "csrf", "xsrf", "password", "secret", "apikey"]
        .iter()
        .any(|name| key.ends_with(name))
}

/// Whether `text` is a date and time, with or without an offset, such as `2026-12-04T10:00:00Z` or
/// `2026-12-04 10:00:00`. A date alone holds from run to run.
fn is_timestamp(text: &str) -> bool {
    text.contains(':') && (Timestamp::from_str(text).is_ok() || civil::DateTime::from_str(text).is_ok())
}

/// `query`, a URL's query string, with the value of its `signature` redacted.
fn redact_signature(query: &str) -> String {
    query
        .split('&')
        .map(|pair| match pair.split_once('=') {
            Some(("signature", _)) => format!("signature={REDACTED}"),
            _ => pair.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("&")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn host_urls_timestamps_and_secrets_are_redacted() {
        let mut schema = json!({
            "url": "http://localhost:8001/admin/posts?page=2",
            "download": "http://localhost:8001/files/cover.png?expires=1700000000&signature=a1b2",
            "elsewhere": "https://example.com/feed",
            "default": "2026-12-04T10:00:00Z",
            "local": "2026-12-04 10:00:00",
            "date": "2026-12-04",
            "time": "10:00",
            "_token": "csrf",
            "csrfToken": "csrf",
            "props": [{ "client_secret": "s3cret", "apiKey": "k", "name": "password" }],
        });
        redact(&mut schema, "http://localhost:8001");
        assert_eq!(
            schema,
            json!({
                "url": "{APP_URL}/admin/posts?page=2",
                "download": "{APP_URL}/files/cover.png?expires=1700000000&signature=[redacted]",
                "elsewhere": "https://example.com/feed",
                "default": "[timestamp]",
                "local": "[timestamp]",
                "date": "2026-12-04",
                "time": "10:00",
                "_token": "[redacted]",
                "csrfToken": "[redacted]",
                "props": [{ "client_secret": "[redacted]", "apiKey": "[redacted]", "name": "password" }],
            })
        );
    }

    #[test]
    fn only_the_defaults_of_default_using_are_redacted() {
        let mut form = json!({
            "components": [
                { "name": "user_id", "default": "60" },
                { "component": "Grid", "schema": [{ "name": "status", "default": "draft" }] },
            ],
        });
        let defaults = Map::from_iter([("user_id".to_owned(), json!(60))]);
        redact_user_defaults(&mut form, &defaults);
        assert_eq!(form["components"][0]["default"], "[default_with]");
        assert_eq!(form["components"][1]["schema"][0]["default"], "draft");
    }
}
