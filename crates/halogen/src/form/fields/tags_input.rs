use std::marker::PhantomData;

use serde_json::Value;

use crate::form::{Field, MAX_ITEMS_FOR_PROCESSING, field, trimmed};
use crate::model_column::{ModelColumn, Text, TextList};
use crate::schema;

/// An input that collects tags, each typed and added on its own, which the browser sends as a list
/// of strings. It writes a list column, a tag per item, or with [`separated`](Self::separated), a
/// text column, the tags joined by a separator. A write that sends more than
/// [`MAX_ITEMS_FOR_PROCESSING`] tags is a `422` before anything reads them (see
/// [`max_items_for_processing`](Self::max_items_for_processing)).
///
/// ```ignore
/// TagsInput::new(Meetup::topics).suggestions(["rust", "laravel"])
/// TagsInput::separated(Meetup::keywords, ",")
/// ```
pub struct TagsInput<M> {
    field: Field,
    separator: Option<String>,
    suggestions: Vec<String>,
    model: PhantomData<fn() -> M>,
}

impl<M> TagsInput<M> {
    /// Writes a list column, such as `Json<Vec<String>>`, a tag per item. It starts without any tag.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: TextList,
    {
        let mut field = Field::of(&column, false);
        field.set_trims();
        field.set_default(Value::Array(Vec::new()));
        Self::with_field(field, None)
    }

    /// Writes a text column, the tags joined by `separator`, such as `","`. The edit page splits the
    /// column's text at it, and typing it in the input adds the tag typed so far. No tag on a
    /// nullable column writes `null`.
    ///
    /// # Panics
    ///
    /// When `separator` is empty or only whitespace, so that the panel fails to boot.
    #[track_caller]
    pub fn separated<C>(column: C, separator: &str) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let name = column.name();
        assert!(
            !separator.trim().is_empty(),
            "the separator of the `{name}` tags input must hold more than whitespace"
        );
        let nullable = <C::Value as Text>::NULLABLE;
        let mut field = Field::of(&column, nullable);
        field.set_trims();
        let split = separator.to_owned();
        field.add_format(move |value| match value {
            Value::String(text) => Value::Array(tags(&text, &split).map(Value::from).collect()),
            Value::Null => Value::Array(Vec::new()),
            value => value,
        });
        let join = separator.to_owned();
        field.add_dehydrate(move |value| match value {
            Value::Array(items) if items.is_empty() && nullable => Value::Null,
            Value::Array(items) => match items.iter().map(Value::as_str).collect::<Option<Vec<_>>>() {
                Some(texts) => Value::String(texts.join(&join)),
                None => Value::Array(items),
            },
            value => value,
        });
        Self::with_field(field, Some(separator.to_owned()))
    }

    fn with_field(mut field: Field, separator: Option<String>) -> Self {
        field.set_max_items_for_processing(Some(MAX_ITEMS_FOR_PROCESSING));
        Self {
            field,
            separator,
            suggestions: Vec::new(),
            model: PhantomData,
        }
    }

    /// Offers `suggestions` as the user types. The user may still add other tags.
    pub fn suggestions<S: Into<String>>(mut self, suggestions: impl IntoIterator<Item = S>) -> Self {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// Sets how many tags the input may hold, rather than [`MAX_ITEMS_FOR_PROCESSING`]: a write that
    /// sends more is a `422` on the field before anything reads them.
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.field.set_max_items_for_processing(Some(items));
        self
    }

    /// Processes every tag that the input holds, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.field.set_max_items_for_processing(None);
        self
    }

    fn to_builtin(&self) -> schema::TagsInput {
        schema::TagsInput {
            field: self.field.base(),
            separator: self.separator.clone(),
            suggestions: self.suggestions.clone(),
        }
    }
}

field!(TagsInput);
trimmed!(TagsInput);

/// The tags in `text`, split at `separator`, without the whitespace around each and without empty
/// ones.
fn tags<'a>(text: &'a str, separator: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(separator).map(str::trim).filter(|tag| !tag.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    #[test]
    fn a_list_column_takes_the_tags_as_they_are() {
        let topics = TagsInput::new(Post::TAGS).suggestions(["rust", "laravel"]);
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&topics)).unwrap(),
            json!({
                "component": "TagsInput",
                "name": "tags",
                "label": "Tags",
                "required": false,
                "default": [],
                "suggestions": ["rust", "laravel"],
            })
        );
        let form = Form::<Post>::new().components((topics,));
        assert_eq!(
            form.format_states(json!({ "tags": ["rust"] })).unwrap(),
            json!({ "tags": ["rust"] })
        );
        assert_eq!(
            Value::Object(
                form.dehydrate(Operation::Edit, object(json!({ "tags": ["a", "b"] })), None)
                    .unwrap()
            ),
            json!({ "tags": ["a", "b"] })
        );
    }

    #[test]
    fn a_text_column_joins_the_tags_with_the_separator() {
        let form = Form::<Post>::new().components((
            TagsInput::separated(Post::BODY, ","),
            TagsInput::separated(Post::TITLE, " | "),
        ));
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(schema["components"][0]["separator"], json!(","));
        assert!(schema["components"][0].get("default").is_none());
        assert_eq!(
            form.format_states(json!({ "body": "rust, laravel,, tokio ", "title": null }))
                .unwrap(),
            json!({ "body": ["rust", "laravel", "tokio"], "title": [] })
        );
        let written = |input| Value::Object(form.dehydrate(Operation::Edit, object(input), None).unwrap());
        assert_eq!(
            written(json!({ "body": ["rust", "tokio"], "title": ["a", "b"] })),
            json!({ "body": "rust,tokio", "title": "a | b" })
        );
        assert_eq!(
            written(json!({ "body": [], "title": [] })),
            json!({ "body": null, "title": "" }),
            "no tag clears a nullable column"
        );
        assert_eq!(
            written(json!({ "body": [1], "title": "a" })),
            json!({ "body": [1], "title": "a" }),
            "anything else is left for the column to reject"
        );
    }

    #[test]
    fn more_tags_than_the_input_processes_are_a_422() {
        let write = |tags: TagsInput<Post>, count: usize| {
            let form = Form::<Post>::new().components((tags,));
            form.dehydrate(Operation::Edit, object(json!({ "body": vec!["rust"; count] })), None)
        };
        assert!(write(TagsInput::separated(Post::BODY, ","), MAX_ITEMS_FOR_PROCESSING).is_ok());
        let error = write(TagsInput::separated(Post::BODY, ","), MAX_ITEMS_FOR_PROCESSING + 1).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        assert!(write(TagsInput::separated(Post::BODY, ",").max_items_for_processing(1), 2).is_err());
        assert!(
            write(
                TagsInput::separated(Post::BODY, ",").without_max_items_for_processing(),
                MAX_ITEMS_FOR_PROCESSING + 1
            )
            .is_ok()
        );
    }

    #[test]
    #[should_panic(expected = "the separator of the `title` tags input must hold more than whitespace")]
    fn a_separator_holds_more_than_whitespace() {
        let _ = TagsInput::<Post>::separated(Post::TITLE, " ");
    }
}
