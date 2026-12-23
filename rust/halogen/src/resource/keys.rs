use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Parses a record's key from a URL segment into its type, such as `i64` or `String`. Resources
/// find records by the model's route key, which is its key unless `#[model(route_key = "..")]`.
/// A segment that isn't a valid key is a `404`, like a key that no record has.
pub fn parse_key<K: DeserializeOwned>(key: &str) -> laravel::Result<K> {
    serde_json::from_value(Value::String(key.to_owned()))
        .or_else(|_| serde_json::from_str(key))
        .map_err(|_| laravel::abort(404))
}

// RFC 3986's unreserved characters.
pub(crate) const UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

// A key such as `a/b?c` stays one segment rather than adding a path, a query or a fragment.
pub(crate) fn key_segment(key: &str) -> String {
    utf8_percent_encode(key, UNRESERVED).to_string()
}

/// Decodes a record's key from its JSON value, such as a foreign key in a record, into its type.
/// A key that a URL segment would carry as text, such as `"42"` for an `i64`, decodes too.
pub fn decode_key<K: DeserializeOwned>(value: &Value) -> Option<K> {
    match value {
        Value::Null => None,
        Value::String(text) => parse_key(text).ok(),
        value => serde_json::from_value(value.clone()).ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_key_is_one_path_segment() {
        assert_eq!(key_segment("42"), "42");
        assert_eq!(key_segment("my-post_1.v2~"), "my-post_1.v2~");
        assert_eq!(key_segment("a/b?c#d e%"), "a%2Fb%3Fc%23d%20e%25");
        assert_eq!(key_segment("café"), "caf%C3%A9");
    }

    #[test]
    fn keys_parse_into_the_model_key_type() {
        assert_eq!(parse_key::<i64>("42").unwrap(), 42);
        assert_eq!(parse_key::<String>("42").unwrap(), "42");
        assert_eq!(parse_key::<String>("hello-world").unwrap(), "hello-world");
        for bad in ["abc", "4.2", "", "99999999999999999999"] {
            assert_eq!(parse_key::<i64>(bad).unwrap_err().status(), 404, "{bad}");
        }
    }

    #[test]
    fn keys_decode_from_json() {
        use serde_json::json;
        assert_eq!(decode_key::<i64>(&json!(42)), Some(42));
        assert_eq!(decode_key::<i64>(&json!("42")), Some(42));
        assert_eq!(decode_key::<String>(&json!("news")), Some("news".to_owned()));
        assert_eq!(decode_key::<i64>(&json!(null)), None);
        assert_eq!(decode_key::<i64>(&json!("x")), None);
    }
}
