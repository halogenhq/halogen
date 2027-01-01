// The version of a record as the panel and the HTTP API send and read it (D24): a strong entity tag. A tag holds the
// route key beside the version, so that one `If-Match` can name several records and a tag of another record never
// matches (RFC 9110, section 8.8.3).

use std::collections::BTreeMap;
use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::http::{HeaderMap, StatusCode, header};
use serde::{Deserialize, Serialize};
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
        let versions = parsed(header)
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

/// The version of a record that a write is for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpectedVersion {
    /// The request names none, which a write that needs one refuses.
    #[default]
    Missing,
    /// Whichever version the record has.
    Any,
    /// The version that the writer read.
    Read(Value),
    /// None that the record could have: a weak tag, another record's or no tag at all.
    Other,
}

impl ExpectedVersion {
    /// The version that the request's `If-Match` names of the record whose route key is `key`.
    pub(crate) fn of_request(headers: &HeaderMap, key: &str) -> Self {
        // Bytes that aren't text name no version of the record.
        match headers.get(header::IF_MATCH) {
            Some(named) => named.to_str().map_or(Self::Other, |text| Self::named(text, key)),
            None => Self::Missing,
        }
    }

    /// The version that `text`, a tag or `*`, names of the record whose route key is `key`.
    pub(crate) fn named(text: &str, key: &str) -> Self {
        if text.trim().is_empty() {
            return Self::Missing;
        }
        match IfMatch::parse(text) {
            IfMatch::Any => Self::Any,
            tags => tags.version_of(key, &Value::Null).map_or(Self::Other, Self::Read),
        }
    }

    /// The version that a program read, whose write without one is over whichever the record has.
    pub(crate) fn of_program(version: Option<Value>) -> Self {
        match version {
            Some(version) if !version.is_null() => Self::Read(version),
            _ => Self::Any,
        }
    }

    /// The version that the writer read, if it read one.
    pub(crate) fn read(&self) -> Option<&Value> {
        match self {
            Self::Read(version) => Some(version),
            _ => None,
        }
    }

    /// Whether the write compares the version with the record's.
    pub(crate) fn is_compared(&self) -> bool {
        matches!(self, Self::Read(_) | Self::Other)
    }

    /// Whether the write may run on a record at `current`.
    pub(crate) fn allows(&self, current: &Value) -> bool {
        match self {
            Self::Any => true,
            Self::Read(version) => version_text(version) == version_text(current),
            Self::Missing | Self::Other => false,
        }
    }
}

pub(crate) fn version_text(version: &Value) -> String {
    match version {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A write that names no version where it needs one, which the panel's middleware answers.
#[derive(Debug)]
pub(crate) struct VersionMissing;

impl VersionMissing {
    pub(crate) fn error() -> laravel::Error {
        laravel::Error::new(StatusCode::PRECONDITION_REQUIRED, Self)
    }
}

impl fmt::Display for VersionMissing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("The write names no version of the record.")
    }
}

impl std::error::Error for VersionMissing {}

/// The entity tags of a list's records, by route key.
pub(crate) fn tags(versions: &BTreeMap<String, Value>) -> BTreeMap<String, String> {
    versions
        .iter()
        .map(|(key, version)| (key.clone(), etag(key, version)))
        .collect()
}

// The weak comparison (RFC 9110, section 13.1.2).
pub(crate) fn none_match_fails(header: &str, etag: &str) -> bool {
    if header.trim() == "*" {
        return true;
    }
    let opaque = etag.trim_matches('"');
    parsed(header).iter().any(|tag| tag.opaque == opaque)
}

struct Tag<'a> {
    is_weak: bool,
    opaque: &'a str,
}

fn parsed(header: &str) -> Vec<Tag<'_>> {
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
    fn a_write_is_for_the_version_that_its_request_names() {
        let headers = |named: &str| HeaderMap::from_iter([(header::IF_MATCH, named.parse().unwrap())]);
        let sent = |named: &str| ExpectedVersion::of_request(&headers(named), "12");
        assert_eq!(
            ExpectedVersion::of_request(&HeaderMap::new(), "12"),
            ExpectedVersion::Missing
        );
        assert_eq!(sent("*"), ExpectedVersion::Any);
        assert_eq!(sent(&etag("12", &json!(3))), ExpectedVersion::Read(json!(3)));
        for other in [&etag("13", &json!(3)), &format!("W/{}", etag("12", &json!(3))), "3"] {
            assert_eq!(sent(other), ExpectedVersion::Other, "{other}");
        }
        assert_eq!(sent(" "), ExpectedVersion::Missing);
    }

    #[test]
    fn a_write_runs_at_the_version_that_it_is_for() {
        let read = ExpectedVersion::of_program(Some(json!("3")));
        assert!(read.allows(&json!(3)));
        assert!(!read.allows(&json!(4)));
        assert!(ExpectedVersion::of_program(None).allows(&json!(4)));
        assert!(!ExpectedVersion::Other.allows(&json!(4)));
        assert!(!ExpectedVersion::Missing.allows(&json!(4)));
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
