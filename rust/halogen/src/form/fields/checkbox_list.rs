use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::select::{as_text, labelled, options_problem};
use crate::form::{Field, FormValue, List, MAX_ITEMS_FOR_PROCESSING, field};
use crate::i18n::{CatalogLabels, Label};
use crate::model_column::ModelColumn;
use crate::options::{EnumColumn, enum_options};
use crate::resource::RecordOptions;
use laravel::validation::Rule;

use crate::form::RuleKind;
use crate::schema::{self, GridDirection, Relationship, Responsive, SelectOption};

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
    spec: CheckboxListSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct CheckboxListSpec {
    field: Field,
    options: Vec<SelectOption>,
    option_labels: CatalogLabels<String>,
    // Whether `options` or `enum_options` gave the options, which a query may leave empty.
    fixed: bool,
    columns: Responsive<u8>,
    bulk_toggleable: bool,
    grid_direction: Option<GridDirection>,
    searchable: bool,
    descriptions: BTreeMap<String, Label>,
    disabled: Option<Arc<DisabledFn>>,
    min_items: Option<u32>,
    max_items: Option<u32>,
}

impl<M, V> std::fmt::Debug for CheckboxList<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CheckboxList")
            .field("bulk_toggleable", &self.spec.bulk_toggleable)
            .field("searchable", &self.spec.searchable)
            .field("min_items", &self.spec.min_items)
            .field("max_items", &self.spec.max_items)
            .finish_non_exhaustive()
    }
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

    pub(super) fn for_relation(name: &'static str, options: RecordOptions) -> Self {
        let mut list = Self::with_field(Field::new(name, V::NULLABLE));
        list.spec.field.set_relationship(options);
        list.spec.settle_details();
        list
    }

    fn with_field(mut field: Field) -> Self {
        field.set_json_schema(V::json_schema);
        field.set_default(Value::Array(Vec::new()));
        field.set_max_items_for_processing(Some(MAX_ITEMS_FOR_PROCESSING));
        let mut spec = CheckboxListSpec {
            field,
            options: Vec::new(),
            fixed: false,
            option_labels: CatalogLabels::default(),
            columns: Responsive::default(),
            bulk_toggleable: false,
            grid_direction: None,
            searchable: false,
            descriptions: BTreeMap::new(),
            disabled: None,
            min_items: None,
            max_items: None,
        };
        spec.settle_details();
        Self {
            spec,
            model: PhantomData,
        }
    }

    /// Adds options as `(value, label)` pairs after the ones the list has, shown in this order, and
    /// allows only their values. A value serializes to a string or a number of the type of the
    /// column's items, as in `[("rust", "Rust")]` or `[(1, "Low"), (2, "High")]`.
    /// A label is words or a catalog's key, which reads in the request's locale.
    ///
    /// # Panics
    ///
    /// When the list is a relationship's, or when a value isn't one the column takes or repeats
    /// another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<Label>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.spec.field.name();
        assert!(
            self.spec.field.relationship().is_none(),
            "the `{name}` checkbox list gets its options from its relationship"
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
                self.spec.options.iter().all(|option| option.value != value),
                "the `{name}` checkbox list has two options with the value `{value}`"
            );
            let label = self.spec.option_labels.add(value.clone(), label.into());
            self.spec.options.push(SelectOption::new(value, label));
        }
        self.spec.fixed = true;
        self.spec.allow_options();
        self
    }

    /// Adds the options of a list of a type that implements [`HasOptions`](crate::HasOptions), such
    /// as `Json<Vec<Audience>>` for an enum `Audience`: each of its values, labelled by its
    /// [`HasLabel`](crate::HasLabel), in their order.
    ///
    /// # Panics
    ///
    /// As [`options`](Self::options) does.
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
        let name = self.spec.field.name();
        let value = list_value::<V, O>(values)
            .unwrap_or_else(|| panic!("the default of the `{name}` checkbox list isn't a value of its column"));
        self.spec.field.set_default(value);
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
        self.spec
            .field
            .set_default_with(default, |values| list_value::<V, O>(values));
        self
    }
}

impl<M, V> CheckboxList<M, V> {
    /// Lays the checkboxes out in columns: a number, of which the container shows as many as keep 14rem each, or
    /// [`Responsive`] of them. Each is at least one, and the list has one column below the first.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// Offers to check or uncheck every option at once.
    pub fn bulk_toggleable(mut self) -> Self {
        self.spec.bulk_toggleable = true;
        self
    }

    /// Fills the columns in `direction`: across, row by row, by default, or down with
    /// `GridDirection::Column`.
    pub fn grid_direction(mut self, direction: GridDirection) -> Self {
        self.spec.grid_direction = Some(direction);
        self
    }

    /// Adds a search box above the options, which shows only those whose label holds what is typed.
    pub fn searchable(mut self) -> Self {
        self.spec.searchable = true;
        self
    }

    /// Shows text under the labels of some options, as `(value, text)` pairs, such as
    /// `Audience::descriptions()` from `#[derive(HasDescription)]`, before or after the options. The
    /// panel fails to boot when a value isn't one of the options.
    ///
    /// # Panics
    ///
    /// When a value doesn't serialize to a string or a number.
    #[track_caller]
    pub fn descriptions<O: Serialize, D: Into<Label>>(
        mut self,
        descriptions: impl IntoIterator<Item = (O, D)>,
    ) -> Self {
        let name = self.spec.field.name();
        for (value, text) in descriptions {
            let value = serde_json::to_value(value).ok().and_then(as_text).unwrap_or_else(|| {
                panic!("a description of the `{name}` checkbox list is for a value that isn't a string or a number")
            });
            self.spec.descriptions.insert(value, text.into());
        }
        self.spec.settle_details();
        self
    }

    /// Shows the options whose value `disabled` holds for, given as text, but lets no one check them,
    /// which the server refuses too, as in `disabled_options_with(|value| value == "students")`.
    ///
    /// # Panics
    ///
    /// When the list is a relationship's, whose options load as the user asks for them, so that the
    /// panel fails to boot.
    #[track_caller]
    pub fn disabled_options_with(mut self, disabled: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        let name = self.spec.field.name();
        assert!(
            self.spec.field.relationship().is_none(),
            "the `{name}` checkbox list gets its options from its relationship, which it can't disable"
        );
        self.spec.disabled = Some(Arc::new(disabled));
        self.spec.allow_options();
        self
    }

    /// Requires at least `count` checked options when any is, with the `min_items` rule.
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

    /// Allows at most `count` checked options, with the `max_items` rule. The renderer stops offering
    /// more once `count` are checked.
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

    /// Sets how many values the input may hold, rather than [`MAX_ITEMS_FOR_PROCESSING`]: a write
    /// that sends more is a `422` on the field before anything reads them.
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.spec.field.set_max_items_for_processing(Some(items));
        self
    }

    /// Processes every value that the input holds, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.spec.field.set_max_items_for_processing(None);
        self
    }
}

impl CheckboxListSpec {
    fn disabled_values(&self) -> Vec<String> {
        match &self.disabled {
            Some(disabled) => self
                .options
                .iter()
                .map(|option| option.value.clone())
                .filter(|value| disabled(value))
                .collect(),
            None => Vec::new(),
        }
    }

    fn allow_options(&mut self) {
        let disabled = self.disabled_values();
        let values = self
            .options
            .iter()
            .map(|option| option.value.clone())
            .filter(|value| !disabled.contains(value));
        let allowed = labelled(values, &self.options, &self.option_labels);
        self.field.rules_mut().one_of_options(allowed, true);
        self.settle_details();
    }

    fn settle_details(&mut self) {
        let values: Vec<String> = self.options.iter().map(|option| option.value.clone()).collect();
        let details = [("a description", self.descriptions.keys().collect())];
        let given = self.fixed || self.field.relationship().is_some();
        let problem = options_problem(&self.field, given, "`options` or `enum_options`", &values, details);
        self.field.set_option_problem(problem);
    }

    fn to_builtin(&self) -> schema::CheckboxList {
        let mut options = self.options.clone();
        self.option_labels.relabel_options(&mut options);
        schema::CheckboxList {
            field: self.field.base(),
            options,
            columns: self.columns,
            bulk_toggleable: self.bulk_toggleable,
            grid_direction: self.grid_direction,
            searchable: self.searchable,
            descriptions: self
                .descriptions
                .iter()
                .map(|(value, text)| (value.clone(), text.text()))
                .collect(),
            disabled_options: self.disabled_values(),
            min_items: self.min_items,
            max_items: self.max_items,
            relationship: self.field.relationship().map(|options| Relationship {
                title_attribute: options.title().into(),
                ..Relationship::default()
            }),
        }
    }
}

field!(CheckboxList<V>, CheckboxListSpec);

type DisabledFn = dyn Fn(&str) -> bool + Send + Sync;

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

    use laravel::db::Json;
    use laravel::validation::{Rule, ValidationError};
    use serde_json::{Map, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation, SchemaError};
    use crate::model_column::fixtures::Post;
    use crate::schema::ContainerSize;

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
        serde_json::to_value(list.spec.to_schema()).unwrap()
    }

    #[test]
    fn options_keep_their_order_in_columns() {
        let schema = schema(tags().columns(Responsive::default().from(ContainerSize::Md, 3)));
        assert_eq!(schema["component"], "CheckboxList");
        assert_eq!(schema["options"][0], json!({ "value": "rust", "label": "Rust" }));
        assert_eq!(schema["columns"], json!({ "md": 3 }));
        assert_eq!(schema["default"], json!([]));
        for absent in ["bulkToggleable", "relationship", "nullable"] {
            assert!(schema.get(absent).is_none(), "{absent}");
        }
        let bulk = self::schema(tags().columns(0).bulk_toggleable().default(["go"]));
        assert_eq!(bulk["columns"], json!({ "default": 1 }));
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
    fn options_add_up() {
        let list = CheckboxList::<Post, _>::new(Post::TAGS)
            .options([("rust", "Rust")])
            .options([("go", "Go")]);
        assert_eq!(
            schema(list)["options"],
            json!([{ "value": "rust", "label": "Rust" }, { "value": "go", "label": "Go" }])
        );
    }

    #[test]
    #[should_panic(expected = "the `tags` checkbox list has two options with the value `rust`")]
    fn a_value_is_one_option_across_calls() {
        let _ = tags().options([("rust", "Again")]);
    }

    #[test]
    fn a_list_without_options_fails_the_boot() {
        let form = Form::<Post>::new().components((CheckboxList::<Post, _>::new(Post::TAGS),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::NoOptions {
                field: ["tags"],
                sources: "`options` or `enum_options`",
            })
        );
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
        match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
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
    fn a_disabled_option_shows_but_is_refused() {
        let list = || tags().disabled_options_with(|value| value == "php");
        assert_eq!(schema(list())["disabledOptions"], json!(["php"]));
        assert!(errors(list(), json!(["rust", "go"])).is_empty());
        assert_eq!(
            errors(list(), json!(["rust", "php"])),
            ["The selected tags is invalid."]
        );
    }

    #[test]
    fn counts_bound_the_checked_options() {
        let list = || tags().min_items(2).max_items(2);
        assert_eq!(
            (schema(list())["minItems"].clone(), schema(list())["maxItems"].clone()),
            (json!(2), json!(2))
        );
        assert!(errors(list(), json!(["rust", "go"])).is_empty());
        assert_eq!(errors(list(), json!(["rust"])).len(), 1);
        assert_eq!(errors(list(), json!(["rust", "go", "php"])).len(), 1);
    }

    #[test]
    fn options_are_searched_described_and_laid_out() {
        let list = schema(
            tags()
                .searchable()
                .descriptions([("rust", "Systems, safely.")])
                .grid_direction(GridDirection::Column),
        );
        assert_eq!(
            (&list["searchable"], &list["descriptions"], &list["gridDirection"]),
            (&json!(true), &json!({ "rust": "Systems, safely." }), &json!("column"))
        );
    }

    #[test]
    fn a_description_is_for_an_option_whichever_comes_first() {
        let before = CheckboxList::<Post, _>::new(Post::TAGS)
            .descriptions([("rust", "Systems, safely.")])
            .options([("rust", "Rust"), ("go", "Go")]);
        assert_eq!(schema(before)["descriptions"], json!({ "rust": "Systems, safely." }));

        let form = Form::<Post>::new().components((tags().descriptions([("java", "Not offered.")]),));
        assert_eq!(
            form.spec.check(&[]),
            Err(SchemaError::UnmatchedOption {
                field: ["tags"],
                detail: "a description",
                value: "java".into(),
            })
        );
    }

    #[test]
    fn more_values_than_the_list_processes_are_a_422_before_any_is_read() {
        let write = |list: CheckboxList<Post, Json<Vec<String>>>, count: usize| {
            let form = Form::<Post>::new().components((list,));
            let values = vec![json!("rust"); count];
            form.spec.dehydrate(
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
