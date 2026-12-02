use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::time::{Timestamp, civil};
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::BoxFuture;
use crate::form::{Field, Form, FormValue, List, Operation, field};
use crate::model_column::ModelColumn;
use crate::schema::{self, SelectOption};
use crate::table::option_text;

/// A choice among options, bound to a column of type `V` that a form can write (see [`FormValue`])
/// and that serializes. On a list column, such as `Json<Vec<String>>`, it chooses several.
///
/// ```ignore
/// Select::new(Post::status).options([("draft", "Draft"), ("published", "Published")]).required()
/// Select::new(Post::tags).options([("rust", "Rust"), ("php", "PHP")]).multiple().searchable()
/// Select::new(Post::city_id).options_from(Post::country_id, |country: i64| async move {
///     let cities = City::query().filter(City::country_id.eq(country)).get().await?;
///     Ok(cities.into_iter().map(|city| (city.id, city.name)))
/// })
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
            self.options.is_empty() && self.field.options_from().is_none(),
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
        let values = self.options.iter().map(|option| option.value.clone()).collect();
        self.field.rules_mut().one_of_options(values, self.multiple);
        self
    }

    /// Gets the options from the value of another field of the form, `parent`, such as the cities of
    /// the chosen country: `options` returns them as `(value, label)` pairs for the parent's value,
    /// as [`options`](Self::options) takes them. It runs on the server, so it may query the database.
    ///
    /// The page loads the options from the panel's field-options endpoint, and again a moment after
    /// the parent's value changes, which drops a choice that the new options don't include. A parent
    /// without a value, such as `null` or empty text, has no options, and `options` isn't called.
    ///
    /// A write may only choose among the options of the parent's value that it writes, or on an edit
    /// that leaves the parent out, of the record's: any other value is a field error, and nothing is
    /// written. An edit may keep the choice and the parent that the record holds.
    ///
    /// # Panics
    ///
    /// When the options are already set, when the select is a relationship's, or when `parent` is
    /// the select's own column, so that the panel fails to boot.
    #[track_caller]
    pub fn options_from<C, F, Fut, I, O, L>(mut self, parent: C, options: F) -> Self
    where
        C: ModelColumn<M>,
        C::Value: ParentValue,
        F: Fn(<C::Value as ParentValue>::Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<I>> + Send + 'static,
        I: IntoIterator<Item = (O, L)>,
        O: Serialize,
        L: Into<String>,
    {
        let name = self.field.name();
        assert!(
            self.relationship.is_none(),
            "the `{name}` select gets its options from its relationship"
        );
        assert!(
            self.options.is_empty() && self.field.options_from().is_none(),
            "the options of the `{name}` select are already set"
        );
        assert_ne!(
            parent.name(),
            name,
            "the options of the `{name}` select can't depend on the select itself"
        );
        let load = move |parent: Value| -> BoxFuture<'static, Vec<SelectOption>> {
            let Some(parent) = parent_value::<C::Value>(parent) else {
                return Box::pin(async { Ok(Vec::new()) });
            };
            let options = options(parent);
            Box::pin(async move {
                options
                    .await?
                    .into_iter()
                    .map(|(value, label)| {
                        let value = serde_json::to_value(value).ok().and_then(as_text).ok_or_else(|| {
                            laravel::abort_with(
                                500,
                                format!("an option of the `{name}` select must serialize to a string or a number"),
                            )
                        })?;
                        Ok(SelectOption {
                            value,
                            label: label.into(),
                        })
                    })
                    .collect()
            })
        };
        self.field.set_options_from(OptionsFrom {
            parent: parent.name(),
            load: Arc::new(load),
        });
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
            options_from: self.field.options_from().map(|options| options.parent.into()),
        }
    }
}

field!(Select<V>);

/// A column type that a select's options can depend on (see [`Select::options_from`]), and the
/// type of the value that the options are loaded for: a nullable column's is the type inside the
/// `Option`, since a parent without a value has no options.
#[diagnostic::on_unimplemented(
    message = "a select's options can't depend on a column of type `{Self}`",
    label = "this column can't be the parent of a select's options",
    note = "`Select::options_from` takes a column of text, a number, a boolean, a date or a timestamp, or an `Option` of one"
)]
pub trait ParentValue: FormValue {
    type Value;

    /// The value that the options are loaded for, or `None` when the input has no value, such as
    /// empty text.
    fn filled(input: Self::Input) -> Option<Self::Value>;
}

impl ParentValue for String {
    type Value = String;

    fn filled(input: String) -> Option<String> {
        (!input.is_empty()).then_some(input)
    }
}

macro_rules! parent_values {
    ($($ty:ty),* $(,)?) => {
        $(impl ParentValue for $ty {
            type Value = $ty;

            fn filled(input: $ty) -> Option<$ty> {
                Some(input)
            }
        })*
    };
}

parent_values!(bool, i16, i32, i64, f32, f64, Timestamp, civil::Date);

impl<T: ParentValue> ParentValue for Option<T> {
    type Value = T::Value;

    fn filled(input: Option<T::Input>) -> Option<T::Value> {
        input.and_then(T::filled)
    }
}

/// The value of a parent's input that the options are loaded for. The field-options endpoint gets
/// it as text from the query string, which may be the JSON of a boolean or a number that the column
/// doesn't take as text.
fn parent_value<T: ParentValue>(value: Value) -> Option<T::Value> {
    let input = match value {
        Value::String(text) => {
            T::decode(Value::String(text.clone())).or_else(|| T::decode(serde_json::from_str(&text).ok()?))
        }
        value => T::decode(value),
    };
    T::filled(input?)
}

type LoadFn = dyn Fn(Value) -> BoxFuture<'static, Vec<SelectOption>> + Send + Sync;

/// The options of a select that depend on the value of another field, its parent.
#[derive(Clone)]
pub(crate) struct OptionsFrom {
    parent: &'static str,
    load: Arc<LoadFn>,
}

impl fmt::Debug for OptionsFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OptionsFrom")
            .field("parent", &self.parent)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> Form<M> {
    /// The options of the select on `field` for the value `parent` of the field they depend on (see
    /// [`Select::options_from`]), which the field-options endpoint serves. `None` when `field` isn't
    /// such a select.
    pub async fn dependent_options(&self, field: &str, parent: Value) -> laravel::Result<Option<Vec<SelectOption>>> {
        let options = self
            .fields()
            .find(|candidate| candidate.name() == field)
            .and_then(Field::options_from);
        match options {
            Some(options) => Ok(Some((options.load)(parent).await?)),
            None => Ok(None),
        }
    }

    /// Checks that each select whose options depend on another field chooses among the options of
    /// that field's value: its value in `input`, the values that `operation` writes, or else on an
    /// edit, in `record`, the record being edited. On an edit, a select that the input doesn't write
    /// keeps the choice that `record` holds, which is checked too when the input changes the parent,
    /// so that a category can't change under a subcategory of another. A select without a value
    /// isn't checked, and neither is an edit that keeps both the choice and the parent that `record`
    /// holds.
    ///
    /// The errors are the usual `422`, with the `exists` rule's message, labelled as the form labels
    /// the field.
    pub(crate) async fn check_dependent_options(
        &self,
        operation: Operation,
        input: &Map<String, Value>,
        record: Option<&Map<String, Value>>,
    ) -> laravel::Result<()> {
        let stored = |name: &str| match operation {
            Operation::Create => None,
            Operation::Edit | Operation::View => record.and_then(|record| record.get(name)),
        };
        let kept = |name: &str, value: &Value| stored(name).is_some_and(|stored| texts(stored) == texts(value));
        let mut errors = InvalidInput::new();
        for field in self.fields() {
            let Some(options) = field.options_from() else {
                continue;
            };
            let Some(value) = input.get(field.name()).or_else(|| stored(field.name())) else {
                continue;
            };
            let chosen = texts(value);
            if chosen.is_empty() {
                continue;
            }
            let parent = input
                .get(options.parent)
                .or_else(|| stored(options.parent))
                .cloned()
                .unwrap_or(Value::Null);
            if kept(field.name(), value) && kept(options.parent, &parent) {
                continue;
            }
            let offered = (options.load)(parent).await?;
            if chosen
                .iter()
                .any(|value| offered.iter().all(|option| option.value != *value))
            {
                let label = field.field_rules().attribute(&field.label());
                errors.add(field.name(), format!("The selected {label} is invalid."));
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

/// The options that a select's value chooses, as text: one, none for `null`, or a list's.
fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.iter().filter_map(option_text).collect(),
        value => option_text(value).into_iter().collect(),
    }
}

/// A value as the browser sends it: a string, or a number as text.
pub(super) fn as_text(value: Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rule, ValidationError};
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
        assert_eq!(select.field.default_value(), Some(&json!([])));
        let schema = schema(select);
        assert_eq!(schema["multiple"], true);
        assert_eq!(schema["searchable"], true);
        assert_eq!(schema["default"], json!([]));
        assert!(!Select::<Post, _>::new(PRIORITY).multiple);
        assert!(Select::<Post, _>::new(Column::<Option<Json<Vec<i64>>>>("ids", PhantomData)).multiple);
        assert!(Select::<Post, _>::new(Column::<Vec<i64>>("ids", PhantomData)).multiple);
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
        let form = Form::<Post>::new().components((select,));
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

    const COUNTRY: Column<Option<i64>> = Column("country_id", PhantomData);
    const CITY: Column<Option<i64>> = Column("city_id", PhantomData);

    fn city() -> Select<Post, Option<i64>> {
        Select::new(CITY).options_from(COUNTRY, |country: i64| async move {
            let cities = match country {
                1 => vec![(10, "Paris"), (11, "Lyon")],
                2 => vec![(20, "Berlin")],
                _ => Vec::new(),
            };
            Ok(cities)
        })
    }

    fn options(form: &Form<Post>, field: &str, parent: Value) -> Option<Vec<(String, String)>> {
        let options = ready(form.dependent_options(field, parent)).unwrap()?;
        Some(options.into_iter().map(|option| (option.value, option.label)).collect())
    }

    #[test]
    fn dependent_options_are_those_of_the_parents_value() {
        let form = Form::<Post>::new().components((city(),));
        let berlin = Some(vec![("20".into(), "Berlin".into())]);
        assert_eq!(options(&form, "city_id", json!(2)), berlin);
        // The endpoint passes the value as the query string's text.
        assert_eq!(options(&form, "city_id", json!("2")), berlin);
        assert_eq!(options(&form, "city_id", json!(1)).unwrap().len(), 2);
        assert_eq!(options(&form, "city_id", Value::Null), Some(Vec::new()));
        assert_eq!(options(&form, "city_id", json!("x")), Some(Vec::new()));
        assert_eq!(options(&form, "country_id", json!(1)), None);

        let schema = schema(city());
        assert_eq!(schema["optionsFrom"], "country_id");
        assert!(schema.get("options").is_none());
        assert!(self::schema(status()).get("optionsFrom").is_none());
    }

    #[test]
    fn a_parent_decodes_as_its_column() {
        assert_eq!(parent_value::<bool>(json!("true")), Some(true));
        assert_eq!(parent_value::<Option<i32>>(json!("7")), Some(7));
        assert_eq!(parent_value::<String>(json!("42")), Some("42".to_owned()));
        assert_eq!(parent_value::<Option<String>>(json!("")), None);
        assert_eq!(parent_value::<Option<String>>(Value::Null), None);
    }

    /// The errors of a write of `input` with the form of `city`, on `record` when an edit.
    fn dependent_errors(input: Value, record: Option<Value>) -> Vec<String> {
        let form = Form::<Post>::new().components((city(),));
        let (Value::Object(input), record) = (
            input,
            record.map(|record| match record {
                Value::Object(record) => record,
                _ => unreachable!(),
            }),
        ) else {
            unreachable!()
        };
        let operation = if record.is_some() {
            Operation::Edit
        } else {
            Operation::Create
        };
        match ready(form.check_dependent_options(operation, &input, record.as_ref())) {
            Ok(()) => Vec::new(),
            Err(error) => error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .values()
                .flatten()
                .cloned()
                .collect(),
        }
    }

    #[test]
    fn a_dependent_choice_must_be_an_option_of_the_parent() {
        assert!(dependent_errors(json!({ "country_id": 1, "city_id": "11" }), None).is_empty());
        assert!(dependent_errors(json!({ "country_id": "2", "city_id": 20 }), None).is_empty());
        assert!(dependent_errors(json!({ "country_id": 1, "city_id": null }), None).is_empty());
        assert_eq!(
            dependent_errors(json!({ "country_id": 1, "city_id": "20" }), None),
            ["The selected city id is invalid."]
        );
        assert_eq!(
            dependent_errors(json!({ "city_id": "20" }), None),
            ["The selected city id is invalid."]
        );

        // An edit reads the parent from the record when the input leaves it out.
        let record = || Some(json!({ "country_id": 2, "city_id": 20 }));
        assert!(dependent_errors(json!({ "city_id": "20" }), record()).is_empty());
        assert_eq!(dependent_errors(json!({ "city_id": "10" }), record()).len(), 1);
        assert_eq!(
            dependent_errors(json!({ "country_id": 1, "city_id": "20" }), record()).len(),
            1
        );
        // It may keep a choice that the parent no longer offers, as long as it keeps the parent too.
        let moved = || Some(json!({ "country_id": 3, "city_id": 20 }));
        assert!(dependent_errors(json!({ "country_id": 3, "city_id": "20" }), moved()).is_empty());
        assert_eq!(
            dependent_errors(json!({ "country_id": 2, "city_id": "21" }), moved()).len(),
            1
        );
        // A choice that the input leaves out is kept, so it must fit a parent that the input changes.
        assert!(dependent_errors(json!({ "country_id": 2 }), record()).is_empty());
        assert!(dependent_errors(json!({ "country_id": 3 }), moved()).is_empty());
        assert_eq!(
            dependent_errors(json!({ "country_id": 1 }), record()),
            ["The selected city id is invalid."]
        );
        assert!(
            dependent_errors(
                json!({ "country_id": 1 }),
                Some(json!({ "country_id": 2, "city_id": null }))
            )
            .is_empty()
        );
    }

    #[test]
    fn a_multiple_dependent_select_chooses_among_the_options() {
        let list = Column::<Json<Vec<String>>>("cities", PhantomData);
        let form = Form::<Post>::new().components((Select::new(list)
            .options_from(Post::TITLE, |title: String| async move {
                Ok([("a", "A"), ("b", "B")].into_iter().filter(move |_| title == "ab"))
            }),));
        let check = |input: Value| {
            let Value::Object(input) = input else { unreachable!() };
            ready(form.check_dependent_options(Operation::Create, &input, None)).is_ok()
        };
        assert!(check(json!({ "title": "ab", "cities": ["a", "b"] })));
        assert!(check(json!({ "title": "cd", "cities": [] })));
        assert!(!check(json!({ "title": "ab", "cities": ["a", "c"] })));
        assert!(!check(json!({ "title": "cd", "cities": ["a"] })));
    }

    #[test]
    #[should_panic(expected = "the `id` select gets its options from its relationship")]
    fn a_relationship_has_no_dependent_options() {
        let _ = Select::<Post, _>::relationship(Post::ID, Post::TITLE)
            .options_from(Post::VIEWS, |_| async { Ok([(1, "One")]) });
    }

    #[test]
    #[should_panic(expected = "the options of the `city_id` select are already set")]
    fn dependent_options_replace_no_options() {
        let _ = city().options([(10, "Paris")]);
    }

    #[test]
    #[should_panic(expected = "the options of the `city_id` select can't depend on the select itself")]
    fn dependent_options_depend_on_another_field() {
        let _ = Select::<Post, _>::new(CITY).options_from(CITY, |_| async { Ok([(1, "One")]) });
    }
}
