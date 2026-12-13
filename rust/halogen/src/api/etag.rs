//! A record's version token (D24) as an entity tag (RFC 9110, section 8.8.3): a strong, opaque tag of
//! the record's route key and its version, so that one `If-Match` can name several records, as a bulk
//! action that requires their versions takes them, and a tag of another record never matches.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

/// The entity tag of the record whose route key is `key` at `version`, quoted.
pub(crate) fn etag(key: &str, version: &Value) -> String {
    format!("\"{}\"", URL_SAFE_NO_PAD.encode(json!([key, version]).to_string()))
}

/// What an `If-Match` header asks for.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum IfMatch {
    /// `*`: any current representation.
    Any,
    /// The records' versions that its strong tags name, by route key. A weak tag, or one that isn't
    /// Halogen's, names none.
    Versions(Vec<(String, Value)>),
}

impl IfMatch {
    /// The `If-Match` of `header`.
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

    /// The version that it names of the record whose route key is `key`: `current`, its version now,
    /// for `*`, or none when no tag names the record.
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

/// Whether `If-None-Match`'s `header` names `etag`, by the weak comparison that RFC 9110 asks of it
/// (section 13.1.2): `*`, or a tag whose opaque part is the same, weak or not.
pub(crate) fn none_match_fails(header: &str, etag: &str) -> bool {
    if header.trim() == "*" {
        return true;
    }
    let opaque = etag.trim_matches('"');
    tags(header).iter().any(|tag| tag.opaque == opaque)
}

/// One entity tag of a header's list.
struct Tag<'a> {
    is_weak: bool,
    opaque: &'a str,
}

/// The entity tags of a comma-separated list, each `"opaque"` or `W/"opaque"`; text that isn't one is
/// skipped.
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

/// The route key and the version that an opaque tag of [`etag`]'s holds.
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
