use std::borrow::Cow;

use laravel::validation::{self, InputValue, Message, RuleError, ValidationRule};
use laravel::view::Html;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::form::word;

/// What a merge tag of rich content reads, which
/// [`merge_tags_with`](super::RichContentRenderer::merge_tags_with) takes: text, which the content
/// escapes, or [`Html`] of the application's own, which goes in as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MergeTagValue {
    /// Text.
    Text(String),
    /// HTML, which the application trusts: escape what it holds, as a view does.
    Html(Html),
}

impl From<String> for MergeTagValue {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<&String> for MergeTagValue {
    fn from(text: &String) -> Self {
        Self::Text(text.clone())
    }
}

impl From<&str> for MergeTagValue {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<Cow<'_, str>> for MergeTagValue {
    fn from(text: Cow<'_, str>) -> Self {
        Self::Text(text.into_owned())
    }
}

impl From<Html> for MergeTagValue {
    fn from(html: Html) -> Self {
        Self::Html(html)
    }
}

/// Fills the merge tags of plain text, as a [`TextInput`](crate::form::TextInput) with
/// [`merge_tags`](crate::form::TextInput::merge_tags) writes it, such as the subject of an email:
///
/// ```ignore
/// let subject = rich_content::fill_merge_tags(&issue.subject, |tag: SubscriberTag| subscriber.value_of(tag));
/// ```
///
/// Each `{{ name }}` whose name decodes into a `T` reads what `value` returns for it, as it is:
/// nothing is escaped. Any other stays as it was written.
pub fn fill_merge_tags<T, S, F>(text: &str, value: F) -> String
where
    T: DeserializeOwned,
    S: Into<String>,
    F: Fn(T) -> S,
{
    fill(text, |name| tag_of(name).map(|tag| value(tag).into()))
}

fn fill(text: &str, value: impl Fn(&str) -> Option<String>) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut written = 0;
    for tag in tags(text) {
        if let Some(value) = value(tag.name) {
            filled.push_str(&text[written..tag.start]);
            filled.push_str(&value);
            written = tag.end;
        }
    }
    filled.push_str(&text[written..]);
    filled
}

pub(super) fn tag_of<T: DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_value(Value::String(name.to_owned())).ok()
}

struct TextTag<'a> {
    name: &'a str,
    start: usize,
    end: usize,
}

// `{{`, a name without braces between optional spaces, and `}}`, as `conformance/vectors/merge-tags.json` has it.
fn tags(text: &str) -> impl Iterator<Item = TextTag<'_>> {
    let mut from = 0;
    std::iter::from_fn(move || {
        loop {
            let opening = from + text[from..].find("{{")?;
            let inner = opening + 2;
            let length = text[inner..].find(['{', '}'])?;
            let closing = inner + length;
            let name = text[inner..closing].trim_matches(' ');
            if text[closing..].starts_with("}}") && !name.is_empty() {
                from = closing + 2;
                return Some(TextTag {
                    name,
                    start: opening,
                    end: from,
                });
            }
            from = opening + 1;
        }
    })
}

/// The rule that plain text holds no merge tag but those named.
#[derive(Debug, Clone)]
pub(crate) struct KnownMergeTags(pub(crate) Vec<String>);

impl ValidationRule for KnownMergeTags {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let text = field.value.and_then(InputValue::as_str).unwrap_or_default();
        let unknown = tags(text)
            .map(|tag| tag.name)
            .find(|name| !self.0.iter().any(|known| known == name));
        match unknown {
            Some(name) => {
                let message = Message::new(word("validation.merge_tag").await);
                Err(field.reject(message.with("tag", format!("{{{{ {name} }}}}"))))
            }
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize)]
    struct Vector {
        values: BTreeMap<String, String>,
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        text: String,
        filled: String,
        unknown: Option<String>,
    }

    #[test]
    fn plain_text_fills_as_every_implementation_fills_it() {
        let vector: Vector =
            serde_json::from_str(include_str!("../../../../conformance/vectors/merge-tags.json")).unwrap();
        for case in vector.cases {
            let filled = fill(&case.text, |name| vector.values.get(name).cloned());
            assert_eq!(filled, case.filled, "{}", case.text);
            let unknown = tags(&case.text)
                .map(|tag| tag.name)
                .find(|name| !vector.values.contains_key(*name));
            assert_eq!(unknown, case.unknown.as_deref(), "{}", case.text);
        }
    }

    #[test]
    fn an_enum_names_the_tags_that_text_fills() {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Tag {
            FirstName,
        }
        let filled = fill_merge_tags("Hi {{first_name}}, {{ last_name }}", |tag: Tag| match tag {
            Tag::FirstName => "Bao & co",
        });
        assert_eq!(filled, "Hi Bao & co, {{ last_name }}");
    }
}
