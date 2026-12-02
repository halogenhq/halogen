use std::marker::PhantomData;

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::form::{Field, FormValue, List, field};
use crate::model_column::ModelColumn;
use crate::schema::{self, SelectOption};

/// A choice among options, bound to a column of type `V` that a form can write (see [`FormValue`])
/// and that serializes. On a list column, such as `Json<Vec<String>>`, it chooses several.
///
/// ```ignore
/// Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]).required()
/// Select::new(Post::tags).options([("rust", "Rust"), ("php", "PHP")]).multiple().searchable()
/// ```
pub struct Select<M, V> {
    pub(super) field: Field,
    pub(super) relationship: Option<&'static str>,
    options: Vec<SelectOption>,
    searchable: bool,
    multiple: bool,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V: FormValue> Select<M, V> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize + DeserializeOwned,
    {
        Self::for_column(column.name(), None)
    }

    /// A select that writes the column `name`, and chooses a record of a related model when
    /// `relationship` names the column that labels it.
    pub(super) fn for_column(name: &'static str, relationship: Option<&'static str>) -> Self {
        let mut field = Field::new(name, V::NULLABLE);
        if V::LIST {
            field.set_default(Value::Array(Vec::new()));
        }
        Self {
            field,
            relationship,
            options: Vec::new(),
            searchable: false,
            multiple: V::LIST,
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order, and allows only their values.
    /// A value serializes to a string or a number of the column's type, or of its items' type on a
    /// list column, as in `[(Status::Draft, "Draft")]` or `[(1, "Low"), (2, "High")]`.
    ///
    /// # Panics
    ///
    /// When the options are already set, when the select is a relationship's, or when a value isn't
    /// one the column takes or repeats another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.field.name();
        assert!(
            self.relationship.is_none(),
            "the `{name}` select gets its options from its relationship"
        );
        assert!(
            self.options.is_empty(),
            "the options of the `{name}` select are already set"
        );
        for (value, label) in options {
            let value = serde_json::to_value(value)
                .ok()
                .and_then(as_text)
                .unwrap_or_else(|| panic!("an option of the `{name}` select must serialize to a string or a number"));
            // The browser sends the option's value as text, so that is what the column must decode.
            let input = Value::String(value.clone());
            let input = if self.multiple {
                Value::Array(vec![input])
            } else {
                input
            };
            assert!(
                V::decode(input).is_some(),
                "the option `{value}` of the `{name}` select isn't a value of its column"
            );
            assert!(
                self.options.iter().all(|option| option.value != value),
                "the `{name}` select has two options with the value `{value}`"
            );
            self.options.push(SelectOption {
                value,
                label: label.into(),
            });
        }
        let rule = OneOfOptions {
            values: self.options.iter().map(|option| option.value.clone()).collect(),
            list: self.multiple,
        };
        self.field.rules_mut().add(Rule::custom(rule));
        self
    }

    /// Sets the option the create page starts with, which a create also writes when the input leaves
    /// the field out, such as `"draft"`; on a list column, the options, such as `["rust"]`. A
    /// required column needs one, unless the field is required on create.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.field.name();
        let value = match serde_json::to_value(value) {
            Ok(Value::Array(items)) if self.multiple => items
                .into_iter()
                .map(|item| as_text(item).map(Value::String))
                .collect::<Option<_>>()
                .map(Value::Array),
            Ok(value) if !self.multiple => as_text(value).map(Value::String),
            _ => None,
        }
        .filter(|value| V::decode(value.clone()).is_some())
        .unwrap_or_else(|| panic!("the default of the `{name}` select isn't a value of its column"));
        self.field.set_default(value);
        self
    }

    /// Lets the user choose several options. The column must be a list, such as `Json<Vec<String>>`,
    /// which a select on such a column always writes, so this states it where the form is read.
    pub fn multiple(self) -> Self
    where
        V: List,
    {
        self
    }
}

impl<M, V> Select<M, V> {
    /// Lets the user filter the options by typing.
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    pub fn is_searchable(&self) -> bool {
        self.searchable
    }

    /// Whether the user chooses several options: the column is a list.
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    fn to_builtin(&self) -> schema::Select {
        schema::Select {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            options: self.options.clone(),
            searchable: self.searchable,
            multiple: self.multiple,
            relationship: self.relationship.map(|title| schema::Relationship {
                title_attribute: title.into(),
            }),
        }
    }
}

field!(Select<V>);

/// A value as the browser sends it: a string, or a number as text.
pub(super) fn as_text(value: Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Allows only the options' values, or on a list column, only lists of them. The input compares as
/// text, as the browser sends it, so `1` and `"1"` both choose the option `1`.
#[derive(Debug, Clone)]
pub(super) struct OneOfOptions {
    pub(super) values: Vec<String>,
    pub(super) list: bool,
}

impl OneOfOptions {
    fn is_option(&self, value: &InputValue) -> bool {
        let text = match value {
            InputValue::String(text) => text.clone(),
            InputValue::Number(number) => number.to_string(),
            _ => return false,
        };
        self.values.contains(&text)
    }
}

impl ValidationRule for OneOfOptions {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None | Some(InputValue::Null) => true,
            Some(InputValue::Array(items)) if self.list => items.iter().all(|item| self.is_option(item)),
            Some(value) => !self.list && self.is_option(value),
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject(Message::new("The selected :attribute is invalid.")))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::ValidationError;
    use serde::Deserialize;
    use serde_json::{Map, json};
    use sqlx::types::Json;

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    struct Column<T>(&'static str, PhantomData<T>);

    impl<T> ModelColumn<Post> for Column<T> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Status {
        Draft,
        Published,
    }

    impl FormValue for Status {
        type Input = Status;

        fn decode(value: Value) -> Option<Status> {
            serde_json::from_value(value).ok()
        }
    }

    const STATUS: Column<Status> = Column("status", PhantomData);
    const PRIORITY: Column<Option<i64>> = Column("priority", PhantomData);

    fn status() -> Select<Post, Status> {
        Select::new(STATUS).options([(Status::Published, "Published"), (Status::Draft, "Draft")])
    }

    fn tags() -> Select<Post, Json<Vec<String>>> {
        Select::new(Post::TAGS)
            .options([("rust", "Rust"), ("php", "PHP"), ("go", "Go")])
            .multiple()
            .searchable()
    }

    fn schema<V: 'static>(select: Select<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&select)).unwrap()
    }

    #[test]
    fn options_keep_their_order() {
        let schema = schema(status().required());
        assert_eq!(schema["component"], "Select");
        assert_eq!(schema["required"], true);
        assert_eq!(
            schema["options"],
            json!([{ "value": "published", "label": "Published" }, { "value": "draft", "label": "Draft" }])
        );
        assert!(schema.get("multiple").is_none());
        assert!(schema.get("searchable").is_none());
        assert!(schema.get("relationship").is_none());
    }

    #[test]
    fn number_options_keep_their_order_too() {
        let select = Select::new(PRIORITY).options([(3, "Urgent"), (2, "High"), (1, "Low")]);
        assert_eq!(
            schema(select)["options"],
            json!([
                { "value": "3", "label": "Urgent" },
                { "value": "2", "label": "High" },
                { "value": "1", "label": "Low" },
            ])
        );
    }

    #[test]
    fn a_list_column_is_multiple() {
        let select = tags();
        assert!(select.is_multiple() && select.is_searchable());
        assert_eq!(select.field.default_value(), Some(&json!([])));
        let schema = schema(select);
        assert_eq!(schema["multiple"], true);
        assert_eq!(schema["searchable"], true);
        assert_eq!(schema["default"], json!([]));
        assert!(!Select::<Post, _>::new(PRIORITY).is_multiple());
        assert!(Select::<Post, _>::new(Column::<Option<Json<Vec<i64>>>>("ids", PhantomData)).is_multiple());
        assert!(Select::<Post, _>::new(Column::<Vec<i64>>("ids", PhantomData)).is_multiple());
    }

    #[test]
    #[should_panic(expected = "the option `archived` of the `status` select isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_column() {
        let _ = Select::<Post, _>::new(STATUS).options([("draft", "Draft"), ("archived", "Archived")]);
    }

    #[test]
    #[should_panic(expected = "the option `x` of the `priority` select isn't a value of its column")]
    fn a_number_column_takes_number_options() {
        let _ = Select::<Post, _>::new(PRIORITY).options([("x", "X")]);
    }

    #[test]
    #[should_panic(expected = "the `status` select has two options with the value `draft`")]
    fn options_are_unique() {
        let _ = Select::<Post, _>::new(STATUS).options([("draft", "Draft"), ("draft", "Again")]);
    }

    #[test]
    #[should_panic(expected = "the options of the `status` select are already set")]
    fn options_are_set_once() {
        let _ = status().options([("draft", "Draft")]);
    }

    #[test]
    fn a_default_is_a_value_of_the_column() {
        assert_eq!(schema(status().default(Status::Draft))["default"], json!("draft"));
        assert_eq!(schema(Select::new(PRIORITY).default(2))["default"], json!("2"));
        assert_eq!(schema(tags().default(["rust"]))["default"], json!(["rust"]));
        assert_eq!(schema(Select::new(PRIORITY))["nullable"], json!(true));
        assert!(schema(status()).get("nullable").is_none());
    }

    #[test]
    #[should_panic(expected = "the default of the `tags` select isn't a value of its column")]
    fn a_list_default_is_a_list() {
        let _ = tags().default("rust");
    }

    #[test]
    #[should_panic(expected = "the `id` select gets its options from its relationship")]
    fn a_relationship_has_no_static_options() {
        let _ = Select::<Post, _>::relationship(Post::ID, Post::TITLE).options([(1, "One")]);
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors<V: 'static>(select: Select<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().schema((select,));
        let mut input = Map::new();
        input.insert(form.fields().next().unwrap().name().into(), value);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn only_options_are_valid() {
        assert!(errors(status(), json!("draft")).is_empty());
        assert_eq!(errors(status(), json!("archived")), ["The selected status is invalid."]);
        assert_eq!(errors(status(), json!(["draft"])), ["The selected status is invalid."]);
        assert_eq!(
            errors(status().required(), json!(null)),
            ["The status field is required."]
        );

        let priority = || Select::new(PRIORITY).options([(1, "Low"), (2, "High")]);
        assert!(errors(priority(), json!("2")).is_empty());
        assert!(errors(priority(), json!(1)).is_empty());
        assert!(errors(priority(), json!(null)).is_empty());
        assert_eq!(errors(priority(), json!(3)).len(), 1);
    }

    #[test]
    fn a_multiple_select_takes_a_list_of_options() {
        assert!(errors(tags(), json!(["rust", "go"])).is_empty());
        assert!(errors(tags(), json!([])).is_empty());
        assert_eq!(
            errors(tags(), json!(["rust", "java"])),
            ["The selected tags is invalid."]
        );
        assert_eq!(errors(tags(), json!("rust")).len(), 1);
        assert_eq!(errors(tags().required(), json!([])), ["The tags field is required."]);
    }
}
