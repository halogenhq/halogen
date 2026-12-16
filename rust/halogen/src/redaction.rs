// What a schema holds that differs from run to run or tells a secret, which neither a snapshot nor `halogen:mcp` shows.

use std::str::FromStr;

use laravel::time::{Timestamp, civil};
use serde_json::{Map, Value};

const REDACTED: &str = "[redacted]";

pub(crate) fn redact_user_defaults(form: &mut Value, defaults: &Map<String, Value>) {
    match form {
        Value::Object(object) => {
            let is_user_default = object
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|name| defaults.contains_key(name));
            for (key, value) in object {
                if is_user_default && key == "default" {
                    *value = Value::String("[default_with]".into());
                } else {
                    redact_user_defaults(value, defaults);
                }
            }
        }
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| redact_user_defaults(value, defaults)),
        _ => {}
    }
}

pub(crate) fn redact(value: &mut Value, app_url: &str) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                // An object under `password` is the JSON Schema of the field of that name.
                if is_secret(key) && !value.is_object() {
                    *value = Value::String(REDACTED.into());
                } else {
                    redact(value, app_url);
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

// A date alone holds from run to run.
fn is_timestamp(text: &str) -> bool {
    text.contains(':') && (Timestamp::from_str(text).is_ok() || civil::DateTime::from_str(text).is_ok())
}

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
            "properties": { "password": { "type": "string" } },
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
                "properties": { "password": { "type": "string" } },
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
