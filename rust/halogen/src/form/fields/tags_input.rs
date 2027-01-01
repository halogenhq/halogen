use std::any::Any;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::ExactDuration;
use laravel::validation::{InvalidInput, Rule};
use serde_json::{Map, Value};

use crate::form::field::{FieldAbility, NewTags};
use crate::form::related::offer_options;
use crate::form::{
    DefaultWith, Field, FieldAccess, FormSpec, FormValue, MAX_ITEMS_FOR_PROCESSING, Operation, RelatedValue, RuleKind,
    field, fields_of_page, item_fields, item_fields_of_page, trimmed, with_attribute, word,
};
use crate::i18n::Label;
use crate::model_column::{ModelColumn, Text, TextList};
use crate::resource::engine::plugin_values::PluginValue;
use crate::schema::{self, Color, SplitKey};

/// An input that collects tags, each typed and added on its own, which the browser sends as a list
/// of strings. It writes a list column, a tag per item, or with [`separated`](Self::separated), a
/// text column, the tags joined by a separator. [`related`](Self::related) keeps them in rows of
/// their own instead. A write that sends more than
/// [`MAX_ITEMS_FOR_PROCESSING`] tags is a `422` before anything reads them (see
/// [`max_items_for_processing`](Self::max_items_for_processing)).
///
/// ```ignore
/// TagsInput::new(Meetup::topics).suggestions(["rust", "laravel"])
/// TagsInput::separated(Meetup::keywords, ",")
/// TagsInput::related("topics", Topics).without_new_tags()
/// ```
pub struct TagsInput<M> {
    spec: TagsInputSpec,
    model: PhantomData<fn() -> M>,
}

struct TagsInputSpec {
    field: Field,
    separator: Option<String>,
    search_debounce: Option<u32>,
    empty_message: Option<Label>,
    tag_prefix: Option<Label>,
    tag_suffix: Option<Label>,
    split_keys: Vec<SplitKey>,
    color: Option<Color>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    reorderable: bool,
    without_reordering_buttons: bool,
}

impl<M> std::fmt::Debug for TagsInput<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TagsInput")
            .field("separator", &self.spec.separator)
            .field("suggested_tags", &self.spec.field.suggested_tags())
            .field("tag_prefix", &self.spec.tag_prefix)
            .field("tag_suffix", &self.spec.tag_suffix)
            .field("min_items", &self.spec.min_items)
            .field("max_items", &self.spec.max_items)
            .field("reorderable", &self.spec.reorderable)
            .field("without_reordering_buttons", &self.spec.without_reordering_buttons)
            .finish_non_exhaustive()
    }
}

impl<M> TagsInput<M> {
    /// Writes a list column, such as `Json<Vec<String>>`, a tag per item. It starts without any tag.
    #[track_caller]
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

    /// Writes the tags that `value`, a [`RelatedValue`], keeps in rows of its own under `name`, as a
    /// plugin's table of tags: `value` loads, checks and saves them, in the save's transaction. A value
    /// whose `SEARCHES` is true also suggests tags as the user types. The value of each option that it
    /// finds is a tag, and its label isn't shown.
    #[track_caller]
    pub fn related<R>(name: &'static str, value: R) -> Self
    where
        M: Any + Send + Sync,
        R: RelatedValue<M, Value = Vec<String>>,
    {
        let value = Arc::new(value);
        let mut field = Field::new(name, false);
        field.set_json_schema(<Vec<String> as FormValue>::json_schema);
        field.set_trims();
        field.set_default(Value::Array(Vec::new()));
        offer_options(&mut field, &value);
        field.set_related(Arc::new(PluginValue::new(name, value)));
        Self::with_field(field, None)
    }

    fn with_field(mut field: Field, separator: Option<String>) -> Self {
        field.set_max_items_for_processing(MAX_ITEMS_FOR_PROCESSING);
        field.suggested_tags_mut();
        Self {
            spec: TagsInputSpec {
                field,
                separator,
                search_debounce: None,
                empty_message: None,
                tag_prefix: None,
                tag_suffix: None,
                split_keys: Vec::new(),
                color: None,
                min_items: None,
                max_items: None,
                reorderable: false,
                without_reordering_buttons: false,
            },
            model: PhantomData,
        }
    }

    /// Offers `suggestions` as the user types, after those that the input offers. The user may still
    /// add other tags, unless [`without_new_tags`](Self::without_new_tags).
    pub fn suggestions<S: Into<String>>(mut self, suggestions: impl IntoIterator<Item = S>) -> Self {
        self.spec
            .field
            .suggested_tags_mut()
            .tags
            .extend(suggestions.into_iter().map(Into::into));
        self
    }

    /// Takes only the tags that the input suggests, and those that the record holds already. The input
    /// says so while the user types, and the server refuses any other tag. The panel fails to boot when
    /// the input suggests none.
    pub fn without_new_tags(mut self) -> Self {
        self.spec.field.suggested_tags_mut().new_tags = NewTags::Refused;
        self
    }

    /// Lets only the users that `ability` allows, a `#[policy]` method without a record such as
    /// `TopicPolicy::create`, add a tag that the input doesn't suggest. For any other user, the input
    /// is one [`without_new_tags`](Self::without_new_tags).
    pub fn new_tags_for<U, Mk>(mut self, ability: impl crate::IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
    {
        self.spec.field.suggested_tags_mut().new_tags = NewTags::AddedBy(FieldAbility::new(ability));
        self
    }

    /// Shows `message` when no suggested tag matches what the user typed and they may add no other, in
    /// place of the panel's.
    pub fn empty_message(mut self, message: impl Into<Label>) -> Self {
        self.spec.empty_message = Some(message.into());
        self
    }

    /// Waits until the user's typing pauses for `debounce` before a search goes to the server, rather
    /// than the renderer's own pause, as in `search_debounce(Duration::from_millis(500))`.
    pub fn search_debounce(mut self, debounce: impl Into<ExactDuration>) -> Self {
        let debounce = debounce.into();
        self.spec.search_debounce = Some(u32::try_from(debounce.as_millis()).unwrap_or(u32::MAX));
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

    /// Sets the tags the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok([user.team.clone()]))`. A create also writes them
    /// when the input leaves the field out, as with [`default`](Self::default).
    pub fn default_with<U, I, T>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = I> + Send + Sync + 'static,
    ) -> Self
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
        self.spec.field.set_max_items_for_processing(items);
        self
    }

    /// Lets the user reorder the tags, which the column then holds in their order: by dragging a
    /// chip by its handle, from the keyboard, with Space on the handle, the arrow keys and Space
    /// again, or with the buttons that move it back and forth.
    pub fn reorderable(mut self) -> Self {
        self.spec.reorderable = true;
        self
    }

    /// Leaves out the buttons that move each tag of a [`reorderable`](Self::reorderable) field back and
    /// forth, so that its chip's handle alone moves it.
    pub fn without_reordering_buttons(mut self) -> Self {
        self.spec.without_reordering_buttons = true;
        self
    }
}

impl TagsInputSpec {
    fn to_builtin(&self) -> schema::TagsInput {
        let suggested = self.field.suggested_tags();
        schema::TagsInput {
            field: self.field.base(),
            separator: self.separator.clone(),
            suggestions: suggested.map(|suggested| suggested.tags.clone()).unwrap_or_default(),
            search_results: self.field.search_options().is_some(),
            search_debounce: self.search_debounce,
            without_new_tags: suggested.is_some_and(|suggested| matches!(suggested.new_tags, NewTags::Refused)),
            empty_message: self.empty_message.as_ref().map(Label::text),
            tag_prefix: self.tag_prefix.as_ref().map(Label::text),
            tag_suffix: self.tag_suffix.as_ref().map(Label::text),
            split_keys: self.split_keys.clone(),
            color: self.color,
            min_items: self.min_items,
            max_items: self.max_items,
            reorderable: self.reorderable,
            without_reordering_buttons: self.without_reordering_buttons,
        }
    }
}

field!(TagsInput, TagsInputSpec);
trimmed!(TagsInput);

impl FormSpec {
    // Each tag of the input is one that its field suggests or one that the record holds, unless the user may add others.
    pub(crate) async fn check_new_tags(
        &self,
        operation: Operation,
        input: &Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
    ) -> laravel::Result<()> {
        let record = record.filter(|_| operation != Operation::Create);
        let mut errors = InvalidInput::new();
        for field in fields_of_page(self.fields(), operation) {
            let Some(value) = input.get(field.name()) else {
                continue;
            };
            if access.refuses_new_tags(field.name()) {
                let held = record.and_then(|record| record.get(field.name()));
                refuse_new_tags(field, field.name(), value, held, &mut errors).await?;
            }
        }
        let held = record
            .map(|record| item_fields(self.fields(), record))
            .unwrap_or_default();
        for item in item_fields_of_page(self.fields(), input, operation) {
            let Some(value) = item.values.get(item.field.name()) else {
                continue;
            };
            if access.refuses_new_tags(&item.path) {
                // An item may move, so a tag is held when any item of the list holds it.
                let held = held
                    .iter()
                    .filter(|stored| stored.path == item.path)
                    .filter_map(|stored| stored.values.get(item.field.name()));
                let key = format!("{}.{}", item.item, item.field.name());
                refuse_new_tags(item.field, &key, value, held, &mut errors).await?;
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

// An error names a tag by its place, as `topics.2`.
async fn refuse_new_tags<'a>(
    field: &Field,
    key: &str,
    value: &Value,
    held: impl IntoIterator<Item = &'a Value>,
    errors: &mut InvalidInput,
) -> laravel::Result<()> {
    let suggested = field
        .suggested_tags()
        .map(|tags| tags.tags.as_slice())
        .unwrap_or_default();
    let mut known: Vec<String> = held.into_iter().flat_map(|held| tags_of(field, held)).collect();
    known.extend_from_slice(suggested);
    let sent = tags_of(field, value);
    let asked: Vec<String> = sent.iter().filter(|tag| !known.contains(tag)).cloned().collect();
    if asked.is_empty() {
        return Ok(());
    }
    if let Some(options) = field.search_options() {
        known.extend(options.labelled(asked).await?.into_iter().map(|option| option.value));
    }
    let mut message = None;
    for (at, _) in sent.iter().enumerate().filter(|(_, tag)| !known.contains(tag)) {
        if message.is_none() {
            let label = field.field_rules().attribute(&field.label());
            message = Some(with_attribute(&word("validation.in").await, &label));
        }
        errors.add(format!("{key}.{at}"), message.clone().unwrap_or_default());
    }
    Ok(())
}

fn tags_of(field: &Field, value: &Value) -> Vec<String> {
    match field.format_state(value.clone()) {
        Value::Array(tags) => tags.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

fn tag_list<T: Into<String>>(tags: impl IntoIterator<Item = T>) -> Value {
    Value::Array(tags.into_iter().map(|tag| Value::String(tag.into())).collect())
}

fn tags<'a>(text: &'a str, separator: &'a str) -> impl Iterator<Item = &'a str> {
    text.split(separator).map(str::trim).filter(|tag| !tag.is_empty())
}

#[cfg(test)]
mod tests {
    use laravel::db::Json;
    use serde_json::{Map, json};

    use super::*;
    use crate::action::{Input, InputField};
    use crate::form::{Form, FormComponentSpec, Operation, Repeater, SchemaError};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Pick {
        tags: Vec<String>,
    }

    impl Pick {
        const TAGS: InputField<Self, Vec<String>> = InputField::new("tags");
    }

    impl Input for Pick {}

    impl FormValue for Pick {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    struct Picks;

    impl ModelColumn<Post> for Picks {
        type Value = Json<Vec<Pick>>;

        fn name(&self) -> &'static str {
            "picks"
        }
    }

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
    fn an_input_without_new_tags_takes_its_suggestions_and_what_the_record_holds() {
        let refused = |input: Value, record: Option<Value>| -> Vec<String> {
            let form = Form::<Post>::new().components((
                TagsInput::new(Post::TAGS).suggestions(["rust"]).without_new_tags(),
                TagsInput::separated(Post::BODY, ",")
                    .suggestions(["go"])
                    .without_new_tags(),
                Repeater::new(Picks).schema(|pick| {
                    pick.components((TagsInput::new(Pick::TAGS).suggestions(["rust"]).without_new_tags(),))
                }),
            ));
            let record = record.map(object);
            let access = ready(form.spec.guest_access()).unwrap();
            ready(
                form.spec
                    .check_new_tags(Operation::Edit, &object(input), record.as_ref(), &access),
            )
            .err()
            .map(|error| {
                let invalid = error.downcast_ref::<InvalidInput>().expect("the tags are invalid");
                invalid.errors().keys().cloned().collect()
            })
            .unwrap_or_default()
        };
        assert!(refused(json!({ "tags": ["rust"], "body": ["go"] }), None).is_empty());
        assert_eq!(
            refused(json!({ "tags": ["rust", "Rust", "zig"] }), None),
            ["tags.1", "tags.2"]
        );
        let held = json!({ "tags": ["zig"], "body": "php,go", "picks": [{ "tags": ["zig"] }, { "tags": [] }] });
        assert!(refused(json!({ "tags": ["zig"], "body": ["php"] }), Some(held.clone())).is_empty());
        assert_eq!(refused(json!({ "body": ["zig"] }), Some(held.clone())), ["body.0"]);
        assert_eq!(
            refused(
                json!({ "picks": [{ "tags": ["php"] }, { "tags": ["zig"] }] }),
                Some(held)
            ),
            ["picks.0.tags.0"],
            "an item that moved keeps its tags"
        );
    }

    #[test]
    fn an_input_without_new_tags_that_suggests_none_fails_the_boot() {
        let form = Form::<Post>::new().components((TagsInput::new(Post::TAGS).without_new_tags(),));
        assert!(matches!(
            form.spec.check(&[]),
            Err(SchemaError::NoOptions { field: ["tags"], .. })
        ));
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
        assert!(plain.get("reorderable").is_none() && plain.get("withoutReorderingButtons").is_none());
        assert_eq!(
            schema(TagsInput::new(Post::TAGS).reorderable())["reorderable"],
            json!(true)
        );
        let handles = schema(TagsInput::new(Post::TAGS).without_reordering_buttons());
        assert_eq!(handles["withoutReorderingButtons"], json!(true));
        assert!(handles.get("reorderable").is_none());
    }

    #[test]
    #[should_panic(expected = "the separator of the `title` tags input must hold more than whitespace")]
    fn a_separator_holds_more_than_whitespace() {
        let _ = TagsInput::<Post>::separated(Post::TITLE, " ");
    }
}
