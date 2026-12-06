use std::marker::PhantomData;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::select::as_text;
use crate::form::layouts::at_least_one;
use crate::form::{Field, FormValue, List, MAX_ITEMS_FOR_PROCESSING, field};
use crate::model_column::ModelColumn;
use crate::options::{EnumColumn, enum_options};
use crate::resource::RecordOptions;
use crate::schema::{self, Breakpoints, Relationship, SelectOption};

/// A choice of several options shown as checkboxes, bound to a list column of type `V`, such as
/// `Json<Vec<String>>`, that a form can write (see [`FormValue`]) and that serializes. It writes the
/// checked options' values as the list. Unlike a multiple [`Select`](super::select::Select), it
/// shows every option at once, so it suits a few of them. [`belongs_to_many`](Self::belongs_to_many)
/// checks the records of a related model instead. A write that sends more than
/// [`MAX_ITEMS_FOR_PROCESSING`] values is a `422` before anything reads them (see
/// [`max_items_for_processing`](Self::max_items_for_processing)).
///
/// ```ignore
/// CheckboxList::new(Meetup::audiences)
///     .options([("beginners", "Beginners"), ("experts", "Experts")])
///     .columns(2)
///     .bulk_toggleable()
/// CheckboxList::belongs_to_many(Post::tags, Tag::name)
/// ```
pub struct CheckboxList<M, V> {
    field: Field,
    options: Vec<SelectOption>,
    columns: Breakpoints<u8>,
    bulk_toggleable: bool,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V: FormValue> CheckboxList<M, V> {
    /// A list of checkboxes that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: List + Serialize + DeserializeOwned,
    {
        Self::with_field(Field::of(&column, V::NULLABLE))
    }

    /// The checkbox list of the field `name`, whose options are the records of a related model that
    /// `options` reads.
    pub(super) fn for_relation(name: &'static str, options: RecordOptions) -> Self {
        let mut list = Self::with_field(Field::new(name, V::NULLABLE));
        list.field.set_relationship(options);
        list
    }

    fn with_field(mut field: Field) -> Self {
        field.set_default(Value::Array(Vec::new()));
        field.set_max_items_for_processing(Some(MAX_ITEMS_FOR_PROCESSING));
        Self {
            field,
            options: Vec::new(),
            columns: Breakpoints::default(),
            bulk_toggleable: false,
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order, and allows only their values.
    /// A value serializes to a string or a number of the type of the column's items, as in
    /// `[("rust", "Rust")]` or `[(1, "Low"), (2, "High")]`.
    ///
    /// # Panics
    ///
    /// When the options are already set, when the list is a relationship's, or when a value isn't
    /// one the column takes or repeats another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.field.name();
        assert!(
            self.field.relationship().is_none(),
            "the `{name}` checkbox list gets its options from its relationship"
        );
        assert!(
            self.options.is_empty(),
            "the options of the `{name}` checkbox list are already set"
        );
        for (value, label) in options {
            let value = serde_json::to_value(value).ok().and_then(as_text).unwrap_or_else(|| {
                panic!("an option of the `{name}` checkbox list must serialize to a string or a number")
            });
            // The browser sends the checked options' values as text, in a list.
            assert!(
                V::decode(Value::Array(vec![Value::String(value.clone())])).is_some(),
                "the option `{value}` of the `{name}` checkbox list isn't a value of its column"
            );
            assert!(
                self.options.iter().all(|option| option.value != value),
                "the `{name}` checkbox list has two options with the value `{value}`"
            );
            self.options.push(SelectOption {
                value,
                label: label.into(),
            });
        }
        let values = self.options.iter().map(|option| option.value.clone()).collect();
        self.field.rules_mut().one_of_options(values, true);
        self
    }

    /// Sets the options of a list of a type that implements [`HasOptions`](crate::HasOptions), such
    /// as `Json<Vec<Audience>>` for an enum `Audience`: each of its values, labelled by its
    /// [`HasLabel`](crate::HasLabel), in their order.
    ///
    /// # Panics
    ///
    /// When the options are already set, so that the panel fails to boot.
    #[track_caller]
    pub fn enum_options(self) -> Self
    where
        V: EnumColumn,
    {
        self.options(enum_options::<V>())
    }

    /// Sets the options that the create page starts with checked, which a create also writes when
    /// the input leaves the field out, such as `["rust"]`.
    ///
    /// # Panics
    ///
    /// When the value isn't a list that the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, values: impl IntoIterator<Item = O>) -> Self {
        let name = self.field.name();
        let value = list_value::<V, O>(values)
            .unwrap_or_else(|| panic!("the default of the `{name}` checkbox list isn't a value of its column"));
        self.field.set_default(value);
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(|user: &User| user.topics.clone())`. A create also writes it when the input leaves
    /// the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens.
    pub fn default_with<U, I, O>(mut self, default: impl Fn(&U) -> I + Send + Sync + 'static) -> Self
    where
        U: Send + Sync + 'static,
        I: IntoIterator<Item = O>,
        O: Serialize,
    {
        self.field
            .set_default_with(default, |values| list_value::<V, O>(values));
        self
    }
}

impl<M, V> CheckboxList<M, V> {
    /// Lays the checkboxes out in columns: a number from the `sm` breakpoint up, or [`Breakpoints`]
    /// of them. Each is at least one, and the list has one column below its first breakpoint.
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.columns = at_least_one(columns.into());
        self
    }

    /// Offers to check or uncheck every option at once.
    pub fn bulk_toggleable(mut self) -> Self {
        self.bulk_toggleable = true;
        self
    }

    /// Sets how many values the input may hold, rather than [`MAX_ITEMS_FOR_PROCESSING`]: a write
    /// that sends more is a `422` on the field before anything reads them.
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.field.set_max_items_for_processing(Some(items));
        self
    }

    /// Processes every value that the input holds, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.field.set_max_items_for_processing(None);
        self
    }

    fn to_builtin(&self) -> schema::CheckboxList {
        schema::CheckboxList {
            field: self.field.base(),
            options: self.options.clone(),
            columns: self.columns,
            bulk_toggleable: self.bulk_toggleable,
            relationship: self.field.relationship().map(|options| Relationship {
                title_attribute: options.title().into(),
                ..Relationship::default()
            }),
        }
    }
}

field!(CheckboxList<V>);

/// `values` as the JSON list that a checkbox list sends for them, or `None` when it isn't a value of
/// the column `V`.
fn list_value<V: FormValue, O: Serialize>(values: impl IntoIterator<Item = O>) -> Option<Value> {
    values
        .into_iter()
        .map(|value| serde_json::to_value(value).ok().and_then(as_text).map(Value::String))
        .collect::<Option<Vec<_>>>()
        .map(Value::Array)
        .filter(|value| V::decode(value.clone()).is_some())
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rule, ValidationError};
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

    const IDS: Column<Vec<i64>> = Column("ids", PhantomData);

    fn tags() -> CheckboxList<Post, Json<Vec<String>>> {
        CheckboxList::new(Post::TAGS).options([("rust", "Rust"), ("php", "PHP"), ("go", "Go")])
    }

    fn schema<V: 'static>(list: CheckboxList<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&list)).unwrap()
    }

    #[test]
    fn options_keep_their_order_in_columns() {
        let schema = schema(tags().columns(Breakpoints {
            md: Some(3),
            ..Breakpoints::default()
        }));
        assert_eq!(schema["component"], "CheckboxList");
        assert_eq!(schema["options"][0], json!({ "value": "rust", "label": "Rust" }));
        assert_eq!(schema["columns"], json!({ "md": 3 }));
        assert_eq!(schema["default"], json!([]));
        for absent in ["bulkToggleable", "relationship", "nullable"] {
            assert!(schema.get(absent).is_none(), "{absent}");
        }
        let bulk = self::schema(tags().columns(0).bulk_toggleable().default(["go"]));
        assert_eq!(bulk["columns"], json!({ "sm": 1 }));
        assert_eq!(bulk["bulkToggleable"], true);
        assert_eq!(bulk["default"], json!(["go"]));
    }

    #[test]
    #[should_panic(expected = "the option `x` of the `ids` checkbox list isn't a value of its column")]
    fn an_option_must_be_a_value_of_the_columns_items() {
        let _ = CheckboxList::<Post, _>::new(IDS).options([("x", "X")]);
    }

    #[test]
    #[should_panic(expected = "the `tags` checkbox list has two options with the value `rust`")]
    fn options_are_unique() {
        let _ = CheckboxList::<Post, _>::new(Post::TAGS).options([("rust", "Rust"), ("rust", "Again")]);
    }

    #[test]
    #[should_panic(expected = "the default of the `ids` checkbox list isn't a value of its column")]
    fn a_default_is_a_list_of_values() {
        let _ = CheckboxList::<Post, _>::new(IDS).default(["x"]);
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn errors<V: 'static>(list: CheckboxList<Post, V>, value: Value) -> Vec<String> {
        let form = Form::<Post>::new().components((list,));
        let input = Map::from_iter([("tags".to_owned(), value)]);
        let no_unique = |_| -> Rule { unreachable!("no field is unique") };
        match ready(form.rules(Operation::Edit, no_unique).validate(&input)) {
            Ok(_) => Vec::new(),
            Err(ValidationError::Invalid(invalid)) => invalid.errors().values().flatten().cloned().collect(),
            Err(error) => panic!("validation failed to run: {error:?}"),
        }
    }

    #[test]
    fn only_a_list_of_options_is_valid() {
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
    fn more_values_than_the_list_processes_are_a_422_before_any_is_read() {
        let write = |list: CheckboxList<Post, Json<Vec<String>>>, count: usize| {
            let form = Form::<Post>::new().components((list,));
            let values = vec![json!("rust"); count];
            form.dehydrate(
                Operation::Edit,
                Map::from_iter([("tags".to_owned(), json!(values))]),
                None,
            )
        };
        assert!(write(tags(), MAX_ITEMS_FOR_PROCESSING).is_ok());
        let error = write(tags(), MAX_ITEMS_FOR_PROCESSING + 1).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        assert_eq!(error.to_string(), "The tags field has more than 500 items.");
        assert!(write(tags().max_items_for_processing(2), 3).is_err());
        assert!(
            write(
                tags().max_items_for_processing(2).without_max_items_for_processing(),
                600
            )
            .is_ok()
        );
    }
}
