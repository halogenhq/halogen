use std::marker::PhantomData;

use serde_json::Value;

use crate::form::{Field, FormValue, MAX_ITEMS_FOR_PROCESSING, field, trimmed};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, Text, TextList};
use laravel::validation::Rule;

use crate::form::RuleKind;
use crate::schema::{self, Color, SplitKey};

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
    spec: TagsInputSpec,
    model: PhantomData<fn() -> M>,
}

struct TagsInputSpec {
    field: Field,
    separator: Option<String>,
    suggestions: Vec<String>,
    tag_prefix: Option<Label>,
    tag_suffix: Option<Label>,
    split_keys: Vec<SplitKey>,
    color: Option<Color>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    reorderable: bool,
    reorderable_with_buttons: bool,
}

impl<M> std::fmt::Debug for TagsInput<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TagsInput")
            .field("separator", &self.spec.separator)
            .field("suggestions", &self.spec.suggestions)
            .field("tag_prefix", &self.spec.tag_prefix)
            .field("tag_suffix", &self.spec.tag_suffix)
            .field("min_items", &self.spec.min_items)
            .field("max_items", &self.spec.max_items)
            .field("reorderable", &self.spec.reorderable)
            .field("reorderable_with_buttons", &self.spec.reorderable_with_buttons)
            .finish_non_exhaustive()
    }
}

impl<M> TagsInput<M> {
    /// Writes a list column, such as `Json<Vec<String>>`, a tag per item. It starts without any tag.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: TextList,
    {
        let mut field = Field::of(&column, <C::Value as TextList>::NULLABLE);
        field.set_json_schema(<Vec<String> as FormValue>::json_schema);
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
        field.set_json_schema(<Vec<String> as FormValue>::json_schema);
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
            spec: TagsInputSpec {
                field,
                separator,
                suggestions: Vec::new(),
                tag_prefix: None,
                tag_suffix: None,
                split_keys: Vec::new(),
                color: None,
                min_items: None,
                max_items: None,
                reorderable: false,
                reorderable_with_buttons: false,
            },
            model: PhantomData,
        }
    }

    /// Offers `suggestions` as the user types, after those that the input offers. The user may still add other tags.
    pub fn suggestions<S: Into<String>>(mut self, suggestions: impl IntoIterator<Item = S>) -> Self {
        self.spec.suggestions.extend(suggestions.into_iter().map(Into::into));
        self
    }

    /// Shows `prefix` before each tag in its chip, such as `#`. The value doesn't hold it.
    pub fn tag_prefix(mut self, prefix: impl Into<Label>) -> Self {
        self.spec.tag_prefix = Some(prefix.into());
        self
    }

    /// Shows `suffix` after each tag in its chip, such as a unit. The value doesn't hold it.
    pub fn tag_suffix(mut self, suffix: impl Into<Label>) -> Self {
        self.spec.tag_suffix = Some(suffix.into());
        self
    }

    /// Adds the tag typed so far on each of `keys` too, besides Enter, such as
    /// `[SplitKey::Tab, SplitKey::Comma]`.
    pub fn split_keys(mut self, keys: impl IntoIterator<Item = SplitKey>) -> Self {
        self.spec.split_keys.extend(keys);
        self
    }

    /// Colors the tags' chips, such as `Color::Info`. They are neutral by default.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }

    /// Sets the tags the create page starts with. A create also writes them when the input leaves the
    /// field out, such as `["rust"]`.
    pub fn default<T: Into<String>>(mut self, tags: impl IntoIterator<Item = T>) -> Self {
        self.spec.field.set_default(tag_list(tags));
        self
    }

    /// Sets the tags the create page starts with for the user who opens it, which `default` gives, as
    /// in `default_with(|user: &User| [user.team.clone()])`. A create also writes them when the input
    /// leaves the field out, as with [`default`](Self::default).
    pub fn default_with<U, I, T>(mut self, default: impl Fn(&U) -> I + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.spec.field.set_default_with(default, |tags| Some(tag_list(tags)));
        self
    }

    /// Requires at least `count` tags, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self {
        self.spec.min_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MinItems,
            Rule::min_items(count as usize),
            "minItems",
            count.into(),
        );
        self
    }

    /// Allows at most `count` tags, with the `max_items` rule. The input stops taking more once it
    /// holds `count`.
    pub fn max_items(mut self, count: u32) -> Self {
        self.spec.max_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Requires each tag to pass `rules`, such as `[Rule::max_length(30), Rule::alpha_dash()]`. A tag
    /// that fails is an error on its place in the list, as `topics.2`.
    pub fn tag_rules(mut self, rules: impl IntoIterator<Item = Rule>) -> Self {
        // A tag is text, where the rules alone would take a number as its digits.
        self.spec.field.rules_mut().add_each(
            [(Some("validation.string"), Rule::string())]
                .into_iter()
                .chain(rules.into_iter().map(|rule| (None, rule))),
        );
        self
    }

    /// Sets how many tags the input may hold, rather than [`MAX_ITEMS_FOR_PROCESSING`]: a write that
    /// sends more is a `422` on the field before anything reads them.
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.spec.field.set_max_items_for_processing(Some(items));
        self
    }

    /// Processes every tag that the input holds, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.spec.field.set_max_items_for_processing(None);
        self
    }

    /// Lets the user reorder the tags, which the column then holds in their order: by dragging a
    /// chip by its handle, or from the keyboard, with Space on the handle, the arrow keys and Space
    /// again.
    pub fn reorderable(mut self) -> Self {
        self.spec.reorderable = true;
        self
    }

    /// Adds buttons that move each tag back and forth, beside its chip's handle.
    pub fn reorderable_with_buttons(mut self) -> Self {
        self.spec.reorderable_with_buttons = true;
        self.reorderable()
    }
}

impl TagsInputSpec {
    fn to_builtin(&self) -> schema::TagsInput {
        schema::TagsInput {
            field: self.field.base(),
            separator: self.separator.clone(),
            suggestions: self.suggestions.clone(),
            tag_prefix: self.tag_prefix.as_ref().map(Label::text),
            tag_suffix: self.tag_suffix.as_ref().map(Label::text),
            split_keys: self.split_keys.clone(),
            color: self.color,
            min_items: self.min_items,
            max_items: self.max_items,
            reorderable: self.reorderable,
            reorderable_with_buttons: self.reorderable_with_buttons,
        }
    }
}

field!(TagsInput, TagsInputSpec);
trimmed!(TagsInput);

fn tag_list<T: Into<String>>(tags: impl IntoIterator<Item = T>) -> Value {
    Value::Array(tags.into_iter().map(|tag| Value::String(tag.into())).collect())
}

fn tags<'a>(text: &'a str, separator: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(separator).map(str::trim).filter(|tag| !tag.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    fn object(value: Value) -> Map<String, Value> {
        let Value::Object(map) = value else { unreachable!() };
        map
    }

    #[test]
    fn an_optional_list_takes_null() {
        assert!(TagsInput::new(Post::LABELS).spec.field.is_nullable());
        assert!(!TagsInput::new(Post::TAGS).spec.field.is_nullable());
    }

    #[test]
    fn a_list_column_takes_the_tags_as_they_are() {
        let topics = TagsInput::new(Post::TAGS).suggestions(["rust", "laravel"]);
        assert_eq!(
            serde_json::to_value(topics.spec.to_schema()).unwrap(),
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
            form.spec.format_states(json!({ "tags": ["rust"] })).unwrap(),
            json!({ "tags": ["rust"] })
        );
        assert_eq!(
            Value::Object(
                form.spec
                    .dehydrate(Operation::Edit, object(json!({ "tags": ["a", "b"] })), None)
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
            form.spec
                .format_states(json!({ "body": "rust, laravel,, tokio ", "title": null }))
                .unwrap(),
            json!({ "body": ["rust", "laravel", "tokio"], "title": [] })
        );
        let written = |input| Value::Object(form.spec.dehydrate(Operation::Edit, object(input), None).unwrap());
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
            form.spec
                .dehydrate(Operation::Edit, object(json!({ "body": vec!["rust"; count] })), None)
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
    fn each_tag_passes_the_tag_rules_and_the_count_is_bounded() {
        let errors = |value: Value| -> Vec<String> {
            let topics = TagsInput::new(Post::TAGS)
                .tag_rules([Rule::max_length(5)])
                .min_items(1)
                .max_items(2);
            let form = Form::<Post>::new().components((topics,));
            let input = object(json!({ "tags": value }));
            let no_unique = |_| -> Rule { unreachable!("no field is unique") };
            let rules = form.spec.rules(Operation::Edit, no_unique);
            let mut future = std::pin::pin!(rules.validate(&input));
            let waker = std::task::Waker::noop();
            match future.as_mut().poll(&mut std::task::Context::from_waker(waker)) {
                std::task::Poll::Ready(Ok(_)) => Vec::new(),
                std::task::Poll::Ready(Err(laravel::validation::ValidationError::Invalid(invalid))) => {
                    invalid.errors().keys().cloned().collect()
                }
                other => panic!("validation failed to run: {other:?}"),
            }
        };
        assert!(errors(json!(["rust", "php"])).is_empty());
        assert_eq!(errors(json!(["rust", "laravel"])), ["tags.1"]);
        assert_eq!(errors(json!(["rust", "php", "go"])), ["tags"]);
    }

    #[test]
    fn tags_show_their_affixes_split_keys_and_color() {
        let topics = TagsInput::new(Post::TAGS)
            .tag_prefix("#")
            .tag_suffix("!")
            .split_keys([SplitKey::Tab, SplitKey::Comma])
            .color(Color::Info);
        let schema = serde_json::to_value(topics.spec.to_schema()).unwrap();
        assert_eq!(
            (
                &schema["tagPrefix"],
                &schema["tagSuffix"],
                &schema["splitKeys"],
                &schema["color"]
            ),
            (&json!("#"), &json!("!"), &json!(["Tab", ","]), &json!("info"))
        );
    }

    #[test]
    fn reorderable_tags_reach_the_schema() {
        let schema = |input: TagsInput<Post>| serde_json::to_value(input.spec.to_schema()).unwrap();
        let plain = schema(TagsInput::new(Post::TAGS));
        assert!(plain.get("reorderable").is_none() && plain.get("reorderableWithButtons").is_none());
        assert_eq!(
            schema(TagsInput::new(Post::TAGS).reorderable())["reorderable"],
            json!(true)
        );
        let buttons = schema(TagsInput::new(Post::TAGS).reorderable_with_buttons());
        assert_eq!(
            (&buttons["reorderable"], &buttons["reorderableWithButtons"]),
            (&json!(true), &json!(true))
        );
    }

    #[test]
    #[should_panic(expected = "the separator of the `title` tags input must hold more than whitespace")]
    fn a_separator_holds_more_than_whitespace() {
        let _ = TagsInput::<Post>::separated(Post::TITLE, " ");
    }
}
