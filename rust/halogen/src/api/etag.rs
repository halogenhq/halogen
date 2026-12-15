// A tag holds the route key beside the version, so that one `If-Match` can name several records and a tag of another
// record never matches (RFC 9110, section 8.8.3).

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

pub(crate) fn etag(key: &str, version: &Value) -> String {
    format!("\"{}\"", URL_SAFE_NO_PAD.encode(json!([key, version]).to_string()))
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum IfMatch {
    Any,
    Versions(Vec<(String, Value)>),
}

impl IfMatch {
    pub(crate) fn parse(header: &str) -> Self {
        if header.trim() == "*" {
            return Self::Any;
        }
        let versions = tags(header)
            .into_iter()
            .filter(|tag| !tag.is_weak)
            .filter_map(|tag| decode(tag.opaque))
            .collect();
        Self::Versions(versions)
    }

    pub(crate) fn version_of(&self, key: &str, current: &Value) -> Option<Value> {
        match self {
            Self::Any => Some(current.clone()),
            Self::Versions(versions) => versions
                .iter()
                .find(|(tagged, _)| tagged == key)
                .map(|(_, version)| version.clone()),
        }
    }
}

// The weak comparison (RFC 9110, section 13.1.2).
pub(crate) fn none_match_fails(header: &str, etag: &str) -> bool {
    if header.trim() == "*" {
        return true;
    }
    let opaque = etag.trim_matches('"');
    tags(header).iter().any(|tag| tag.opaque == opaque)
}

struct Tag<'a> {
    is_weak: bool,
    opaque: &'a str,
}

fn tags(header: &str) -> Vec<Tag<'_>> {
    let mut tags = Vec::new();
    let mut rest = header;
    loop {
        rest = rest.trim_start_matches(|c: char| c == ',' || c.is_ascii_whitespace());
        if rest.is_empty() {
            return tags;
        }
        let (is_weak, quoted) = match rest.strip_prefix("W/") {
            Some(quoted) => (true, quoted),
            None => (false, rest),
        };
        let Some(open) = quoted.strip_prefix('"') else {
            rest = rest.find(',').map_or("", |comma| &rest[comma..]);
            continue;
        };
        let Some(close) = open.find('"') else {
            return tags;
        };
        tags.push(Tag {
            is_weak,
            opaque: &open[..close],
        });
        rest = &open[close + 1..];
    }
}

fn decode(opaque: &str) -> Option<(String, Value)> {
    let bytes = URL_SAFE_NO_PAD.decode(opaque).ok()?;
    match serde_json::from_slice(&bytes).ok()? {
        Value::Array(mut pair) if pair.len() == 2 => {
            let version = pair.pop()?;
            let Value::String(key) = pair.pop()? else {
                return None;
            };
            Some((key, version))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_is_strong_opaque_and_names_its_record_and_version() {
        let tag = etag("12", &json!(3));
        assert!(tag.starts_with('"') && tag.ends_with('"'));
        assert!(
            tag[1..tag.len() - 1]
                .bytes()
                .all(|byte| byte == 0x21 || (0x23..=0x7e).contains(&byte)),
            "{tag} is made of RFC 9110's etagc"
        );
        let header = format!("{tag}, {}", etag("13", &json!("2026-12-13 10:00:00")));
        let asked = IfMatch::parse(&header);
        assert_eq!(asked.version_of("12", &json!(4)), Some(json!(3)));
        assert_eq!(asked.version_of("13", &json!(4)), Some(json!("2026-12-13 10:00:00")));
        assert_eq!(asked.version_of("14", &json!(4)), None, "a tag of another record");
    }

    #[test]
    fn a_star_matches_the_current_version_and_a_weak_tag_none() {
        assert_eq!(IfMatch::parse(" * ").version_of("12", &json!(4)), Some(json!(4)));
        let weak = format!("W/{}", etag("12", &json!(3)));
        assert_eq!(IfMatch::parse(&weak).version_of("12", &json!(3)), None);
        assert_eq!(IfMatch::parse("\"someone else's\"").version_of("12", &json!(3)), None);
        assert_eq!(IfMatch::parse("garbage, \"").version_of("12", &json!(3)), None);
    }

    #[test]
    fn if_none_match_compares_weakly() {
        let tag = etag("12", &json!(3));
        assert!(none_match_fails(&tag, &tag));
        assert!(none_match_fails(&format!("\"x\", W/{tag}"), &tag));
        assert!(none_match_fails("*", &tag));
        assert!(!none_match_fails(&etag("12", &json!(2)), &tag));
    }
}
