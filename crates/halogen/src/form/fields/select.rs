use std::marker::PhantomData;

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::form::{Field, FormValue, field};
use crate::model_column::ModelColumn;
use crate::schema;

/// A choice among options, bound to any column that a form can write (see [`FormValue`]) and whose
/// type serializes. On a list column, such as `Vec<String>` stored as JSON, it chooses several.
///
/// ```ignore
/// Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]).required()
/// ```
pub struct Select<M> {
    pub(super) field: Field,
    pub(super) relationship: Option<&'static str>,
    options: Vec<(String, String)>,
    searchable: bool,
    /// Whether the column's type decodes from the input, for checking the options.
    accepts: fn(Value) -> bool,
    list: bool,
    pub(super) model: PhantomData<fn() -> M>,
}

impl<M> Select<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue + Serialize + DeserializeOwned,
    {
        Self::for_column::<C::Value>(column.name(), None)
    }

    /// A select that writes the column `name`, of type `V`, and chooses a record of a related model
    /// when `relationship` names the column that labels it.
    pub(super) fn for_column<V: FormValue>(name: &'static str, relationship: Option<&'static str>) -> Self {
        let accepts = |value| V::decode(value).is_some();
        let list = accepts(Value::Array(Vec::new()));
        let mut field = Field::new(name, V::NULLABLE);
        if list {
            field.set_default(Value::Array(Vec::new()));
        }
        Self {
            field,
            relationship,
            options: Vec::new(),
            searchable: false,
            accepts,
            list,
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order, and allows only their values.
    /// A value serializes to a string or a number of the column's type, or of its items' type on a
    /// list column, as in `[(Status::Draft, "Draft")]` or `[(1, "Low"), (2, "High")]`.
    ///
    /// # Panics
    ///
    /// When the options are already set, or when a value isn't one the column takes or repeats
    /// another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<V: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (V, L)>) -> Self {
        let name = self.field.name();
        assert!(
            self.options.is_empty(),
            "the options of the `{name}` select are already set"
        );
        for (value, label) in options {
            let key = match serde_json::to_value(value) {
                Ok(Value::String(text)) => text,
                Ok(Value::Number(number)) => number.to_string(),
                _ => panic!("an option of the `{name}` select must serialize to a string or a number"),
            };
            // The browser sends the option's key, so that is what the column must decode.
            let input = Value::String(key.clone());
            let input = if self.list { Value::Array(vec![input]) } else { input };
            assert!(
                (self.accepts)(input),
                "the option `{key}` of the `{name}` select isn't a value of its column"
            );
            assert!(
                self.options.iter().all(|(other, _)| *other != key),
                "the `{name}` select has two options with the value `{key}`"
            );
            self.options.push((key, label.into()));
        }
        let rule = OneOfOptions {
            values: self.options.iter().map(|(value, _)| value.clone()).collect(),
            list: self.list,
        };
        self.field.rules_mut().add(Rule::custom(rule));
        self
    }

    /// Lets the user filter the options by typing.
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    /// Lets the user choose several options. The column must be a list, such as `Vec<String>`
    /// stored as JSON, and a select on a list column chooses several even without it.
    ///
    /// # Panics
    ///
    /// When the column isn't a list, so that the panel fails to boot.
    #[track_caller]
    pub fn multiple(self) -> Self {
        assert!(
            self.list,
            "the `{}` select can't be multiple: its column isn't a list, such as `Vec<String>`",
            self.field.name()
        );
        self
    }

    pub fn is_searchable(&self) -> bool {
        self.searchable
    }

    pub fn is_multiple(&self) -> bool {
        self.list
    }

    /// The typed `schema::Select`, plus the props it has no key for: the options in their declared
    /// order rather than sorted, `searchable` and `multiple`.
    fn to_builtin(&self) -> schema::Component {
        let mut component = schema::Component::from(schema::Select {
            field: self.field.base(),
            options: Default::default(),
            relationship: self.relationship.map(|title| schema::Relationship {
                title_attribute: title.into(),
            }),
        });
        let props = &mut component.props;
        if !self.options.is_empty() {
            // An object keeps its keys in insertion order, as Inertia needs serde_json to.
            let options = self
                .options
                .iter()
                .map(|(value, label)| (value.clone(), Value::String(label.clone())))
                .collect();
            props.insert("options".into(), Value::Object(options));
        }
        if self.searchable {
            props.insert("searchable".into(), Value::Bool(true));
        }
        if self.list {
            props.insert("multiple".into(), Value::Bool(true));
        }
        component
    }
}

field!(Select);

/// A list, which a multiple select writes into a JSON column: each item decodes as `T`.
impl<T: FormValue> FormValue for Vec<T> {
    type Input = Vec<T::Input>;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Array(items) => items.into_iter().map(T::decode).collect(),
            _ => None,
        }
    }
}

/// Allows only the options' values, or on a list column, only lists of them. The input compares as
/// text, as the browser sends it, so `1` and `"1"` both choose the option `1`.
#[derive(Debug, Clone)]
struct OneOfOptions {
    values: Vec<String>,
    list: bool,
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
    const TAGS: Column<Vec<String>> = Column("tags", PhantomData);

    fn status() -> Select<Post> {
        Select::new(STATUS).options([(Status::Published, "Published"), (Status::Draft, "Draft")])
    }

    fn tags() -> Select<Post> {
        Select::new(TAGS)
            .options([("rust", "Rust"), ("php", "PHP"), ("go", "Go")])
            .multiple()
            .searchable()
    }

    fn schema(select: Select<Post>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&select)).unwrap()
    }

    #[test]
    fn options_keep_their_order() {
        let schema = schema(status().required());
        assert_eq!(schema["component"], "Select");
        assert_eq!(schema["required"], true);
        assert_eq!(
            serde_json::to_string(&schema["options"]).unwrap(),
            r#"{"published":"Published","draft":"Draft"}"#
        );
        assert!(schema.get("multiple").is_none());
        assert!(schema.get("searchable").is_none());
        assert!(schema.get("relationship").is_none());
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
        assert!(!Select::<Post>::new(PRIORITY).is_multiple());
        assert!(Select::<Post>::new(Column::<Option<Vec<i64>>>("ids", PhantomData)).is_multiple());
    }

    #[test]
    fn number_options_are_keyed_by_their_text() {
        let select = Select::new(PRIORITY).options([(1, "Low"), (2, "High")]);
        assert_eq!(schema(select)["options"], json!({ "1": "Low", "2": "High" }));
    }

    #[test]
    #[should_panic(expected = "the option `archived` of the `status` select isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_column() {
        let _ = Select::<Post>::new(STATUS).options([("draft", "Draft"), ("archived", "Archived")]);
    }

    #[test]
    #[should_panic(expected = "the option `x` of the `priority` select isn't a value of its column")]
    fn a_number_column_takes_number_options() {
        let _ = Select::<Post>::new(PRIORITY).options([("x", "X")]);
    }

    #[test]
    #[should_panic(expected = "the `status` select has two options with the value `draft`")]
    fn options_are_unique() {
        let _ = Select::<Post>::new(STATUS).options([("draft", "Draft"), ("draft", "Again")]);
    }

    #[test]
    #[should_panic(expected = "the options of the `status` select are already set")]
    fn options_are_set_once() {
        let _ = status().options([("draft", "Draft")]);
    }

    #[test]
    #[should_panic(expected = "the `status` select can't be multiple: its column isn't a list")]
    fn only_a_list_column_is_multiple() {
        let _ = status().multiple();
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors(select: Select<Post>, value: Value) -> Vec<String> {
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

    #[test]
    fn lists_decode_item_by_item() {
        assert_eq!(<Vec<i64>>::decode(json!(["1", 2])), Some(vec![1, 2]));
        assert_eq!(<Vec<String>>::decode(json!([])), Some(vec![]));
        assert_eq!(<Vec<i64>>::decode(json!(["x"])), None);
        assert_eq!(<Vec<String>>::decode(json!("a")), None);
        assert_eq!(<Option<Vec<String>>>::decode(json!(null)), Some(None));
        assert_eq!(<Status>::decode(json!("draft")), Some(Status::Draft));
    }
}
