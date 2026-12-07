use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::{InvalidInput, Rule, Rules, ValidationError};
use serde_json::{Map, Value};
use sqlx::types::Json;

use super::repeater_relationship::{HasMany, Relation};
use crate::action::Input;
use crate::form::expr::FieldStates;
use crate::form::{Field, FieldAccess, Form, FormValue, Operation, RuleKind, field};
use crate::model_column::ModelColumn;
use crate::resource::BoxFuture;
use crate::schema;

/// How many items a [`Repeater`] processes by default, as Filament's.
pub const MAX_ITEMS_FOR_PROCESSING: usize = 500;

/// A list of items that each fill a form of their own, bound to a `Json<Vec<T>>` column, or an
/// `Option` of one, of a struct `T` that derives [`halogen::Input`](crate::Input). The derive gives
/// `T` a typed key per field, which the item form's fields take as their column.
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Member {
///     pub name: String,
///     pub role: String,
/// }
///
/// Repeater::new(Team::members)
///     .schema(|item: Form<Member>| {
///         item.columns(2).components((
///             TextInput::new(Member::name).required(),
///             Select::new(Member::role).options([("member", "Member"), ("owner", "Owner")]),
///         ))
///     })
///     .item_label(Member::name)
///     .max_items(10)
/// ```
///
/// The browser sends the items as a JSON array of objects. The server validates each item with the
/// rules of its form's fields, whose conditions read the item's own values, and reports an item's
/// errors under its path, such as `members.0.name`, labelled as the item form labels the field.
/// Each item keeps only the values of its form's fields, which then decode into `T` with serde, so
/// a field of `T` that the form doesn't hold takes its `#[serde(default)]`.
///
/// A list of more than [`MAX_ITEMS_FOR_PROCESSING`] items fails with a `413` before any item is
/// validated, whether a save submits it or the edit page loads it: change the limit with
/// [`max_items_for_processing`](Self::max_items_for_processing). It is separate from
/// [`max_items`](Self::max_items), which validates the list.
///
/// A repeater of a model's related records is [`has_many`](Self::has_many).
pub struct Repeater<M, I> {
    field: Field,
    form: Arc<Form<I>>,
    max_items_for_processing: Option<usize>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    item_label: Option<&'static str>,
    add_action_label: Option<String>,
    addable: bool,
    deletable: bool,
    pub(super) reorderable: bool,
    cloneable: bool,
    collapsible: bool,
    collapsed: bool,
    /// The relation of a has-many repeater, whose items are related records.
    pub(super) relation: Option<Relation>,
    model: PhantomData<fn() -> M>,
}

impl<M, I: Input + FormValue<Input = I>> Repeater<M, I> {
    /// Repeats the item form of [`schema`](Self::schema) for each item of `column`, a `Json<Vec<I>>`
    /// column. It starts without any item.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: ItemList<Item = I>,
    {
        Self::with_field(Field::of(&column, <C::Value as ItemList>::NULLABLE))
    }
}

impl<M, I: 'static> Repeater<M, I> {
    /// A repeater of the field `name`, which starts without any item.
    pub(super) fn list(name: &'static str, nullable: bool) -> Self {
        Self::with_field(Field::new(name, nullable))
    }

    fn with_field(mut field: Field) -> Self {
        field.set_default(Value::Array(Vec::new()));
        field.rules_mut().add_custom(Rule::list());
        Self {
            field,
            form: Arc::new(Form::new().columns(1)),
            max_items_for_processing: Some(MAX_ITEMS_FOR_PROCESSING),
            min_items: None,
            max_items: None,
            item_label: None,
            add_action_label: None,
            addable: true,
            deletable: true,
            reorderable: true,
            cloneable: false,
            collapsible: false,
            collapsed: false,
            relation: None,
            model: PhantomData,
        }
        .with_items()
    }

    /// Sets the form that each item fills: `build` receives an empty form of one column, as in
    /// `schema(|item: Form<Member>| item.columns(2).components((..)))`.
    ///
    /// # Panics
    ///
    /// When a field of the item form is `unique`, chooses related records, takes its options from
    /// another field, has `visible_to` or `editable_by`, repeats related records itself or is live,
    /// which only a form's own fields can, or when its conditions read one another in a cycle, so
    /// that the panel fails to boot. A file upload is a field of a JSON list's items alone: the items
    /// of a has-many repeater, which are records of their own, upload nothing.
    #[track_caller]
    pub fn schema(mut self, build: impl FnOnce(Form<I>) -> Form<I>) -> Self {
        let form = build(Form::new().columns(1));
        check_item_form(&form, &format!("`{}` repeater's items", self.field.name()), true);
        self.form = Arc::new(form);
        self.with_items()
    }

    /// Requires at least `count` items, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self {
        self.min_items = Some(count);
        self.field
            .rules_mut()
            .add(RuleKind::MinItems, Rule::min_items(count as usize));
        self
    }

    /// Allows at most `count` items, with the `max_items` rule. The renderer stops offering to add
    /// one once there are `count`.
    pub fn max_items(mut self, count: u32) -> Self {
        self.max_items = Some(count);
        self.field
            .rules_mut()
            .add(RuleKind::MaxItems, Rule::max_items(count as usize));
        self
    }

    /// Sets how many items the field processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.max_items_for_processing = Some(items);
        self.with_items()
    }

    /// Processes every item, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.max_items_for_processing = None;
        self.with_items()
    }

    /// Labels each item with its value of `column`'s field, as in `item_label(Member::name)`.
    pub fn item_label<C: ModelColumn<I>>(mut self, column: C) -> Self {
        self.item_label = Some(column.name());
        self
    }

    /// Labels the button that adds an item with `label`, rather than "Add to" and the field's label.
    pub fn add_action_label(mut self, label: impl Into<String>) -> Self {
        self.add_action_label = Some(label.into());
        self
    }

    /// Keeps the user from adding items. `max_items` still validates what a save submits.
    pub fn without_adding(mut self) -> Self {
        self.addable = false;
        self
    }

    /// Keeps the user from deleting items. `min_items` still validates what a save submits, and a
    /// has-many repeater keeps the related records that a save leaves out.
    pub fn without_deleting(mut self) -> Self {
        self.deletable = false;
        self.with_items()
    }

    /// Keeps the user from moving items up and down, which they can by default.
    pub fn without_reordering(mut self) -> Self {
        self.reorderable = false;
        self
    }

    /// Lets the user add a copy of an item after it.
    pub fn cloneable(mut self) -> Self {
        self.cloneable = true;
        self
    }

    /// Lets the user collapse each item. Items start expanded.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Makes the items collapsible and starts them collapsed. An item expands when one of its
    /// fields has an error.
    pub fn collapsed(mut self) -> Self {
        self.collapsible = true;
        self.collapsed = true;
        self
    }

    /// Gives the field the items that the write path resolves and validates, and a has-many
    /// repeater's field what the resource writes them with.
    #[track_caller]
    pub(super) fn with_items(mut self) -> Self {
        if self.relation.is_some()
            && let Some(upload) = self.form.fields().find(|field| field.upload().is_some())
        {
            panic!(
                "the `{}` field of the `{}` repeater's items can't be a file upload: its items are related records",
                upload.name(),
                self.field.name(),
            );
        }
        let has_many = self.relation.map(|relation| HasMany {
            relation,
            fields: self.form.fields().map(Field::name).collect(),
            shown: self
                .form
                .fields()
                .filter(|field| !field.is_password())
                .map(Field::name)
                .chain(self.form.entry_names())
                .collect(),
            is_deletable: self.deletable,
            max_items_for_processing: self.max_items_for_processing,
        });
        self.field.set_items(Items {
            form: self.form.clone(),
            max_items_for_processing: self.max_items_for_processing,
            has_many,
        });
        self
    }

    fn to_builtin(&self) -> schema::Repeater {
        let form = self.form.to_schema();
        schema::Repeater {
            field: self.field.base(),
            columns: form.columns,
            min_items: self.min_items,
            max_items: self.max_items,
            item_label: self.item_label.map(Into::into),
            add_action_label: self.add_action_label.clone(),
            addable: self.addable,
            deletable: self.deletable,
            reorderable: self.reorderable,
            cloneable: self.cloneable,
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            children: form.components,
        }
    }
}

field!(Repeater<I>);

/// Panics, naming the field, when a field of `form`, the form that the `items` of a list fill, such
/// as "`members` repeater's items", is one that only a form's own fields can be, a file upload among
/// them unless `uploads`, when it shows a form action, which runs on the form's own state, or when
/// its conditions read one another in a cycle, so that the panel fails to boot.
#[track_caller]
pub(super) fn check_item_form<I: 'static>(form: &Form<I>, items: &str, uploads: bool) {
    for item in form.fields() {
        let unsupported = if item.is_unique() {
            Some("`unique`")
        } else if item.upload().is_some() && !uploads {
            Some("a file upload")
        } else if item.relationship().is_some() {
            Some("a relationship")
        } else if item.options_from().is_some() {
            Some("`options_from`")
        } else if item.has_policy() {
            Some("`visible_to` or `editable_by`")
        } else if item.items().is_some_and(|items| items.has_many.is_some()) {
            Some("a has-many repeater")
        } else if item.state_hook().is_some() {
            Some("live, with `after_state_updated`")
        } else {
            None
        };
        if let Some(unsupported) = unsupported {
            panic!(
                "the `{}` field of the {items} can't be {unsupported}: only a form's own fields can",
                item.name()
            );
        }
    }
    if let Some(action) = form.actions().next() {
        panic!(
            "the {items} can't show the form action `{}`: only a form's own fields and components can",
            action.name()
        );
    }
    if let Err(error) = form.check(&[]) {
        panic!("the {items}: {error}");
    }
}

/// A column type that holds a list of items that a form fills, which a [`Repeater`] writes: a
/// `Json<Vec<T>>` of a struct `T` that derives [`halogen::Input`](crate::Input), or an `Option` of
/// one.
#[diagnostic::on_unimplemented(
    message = "a repeater can't write a column of type `{Self}`",
    label = "this column isn't a JSON list of items",
    note = "`Repeater::new` takes a `Json<Vec<T>>` column, or an `Option` of one, of a struct `T` that derives `halogen::Input`"
)]
pub trait ItemList {
    /// The type of an item, which its form fills.
    type Item;

    /// Whether the column takes `null`.
    const NULLABLE: bool;
}

impl<T: Input + FormValue<Input = T>> ItemList for Json<Vec<T>> {
    type Item = T;

    const NULLABLE: bool = false;
}

impl<T: Input + FormValue<Input = T>> ItemList for Option<Json<Vec<T>>> {
    type Item = T;

    const NULLABLE: bool = true;
}

/// What the field of a list of items, such as a repeater's or a builder's, holds of them: the form
/// that each item fills, and how many items it processes. The write path resolves and validates each
/// item with its form, and the edit page formats it.
#[derive(Clone)]
pub(crate) struct Items {
    form: Arc<dyn ItemForm>,
    max_items_for_processing: Option<usize>,
    has_many: Option<HasMany>,
}

impl Items {
    pub(super) fn new(form: Arc<dyn ItemForm>, max_items_for_processing: Option<usize>) -> Self {
        Self {
            form,
            max_items_for_processing,
            has_many: None,
        }
    }

    /// The file fields of each item.
    pub(crate) fn upload_fields(&self) -> Vec<&Field> {
        self.form.upload_fields()
    }

    /// A has-many repeater's relation, whose related records the items are.
    pub(crate) fn has_many(&self) -> Option<&HasMany> {
        self.has_many.as_ref()
    }

    /// Fails with a `413` when `value`, the field `field`'s, holds more items than the field
    /// processes, before anything reads them.
    fn check_count(&self, field: &str, value: Option<&Value>) -> laravel::Result<()> {
        match (self.max_items_for_processing, value) {
            (Some(max), Some(Value::Array(items))) if items.len() > max => Err(laravel::abort_with(
                413,
                format!("The `{field}` field processes at most {max} items."),
            )),
            _ => Ok(()),
        }
    }

    /// Resolves and validates each item of `value`, the field `field`'s input, with the item form,
    /// over its own values, and puts in its place the values that it writes. Each item's errors are
    /// added to `errors` under its path, such as `members.0.name`. A value that isn't a list is
    /// left to the field's `list` rule.
    async fn resolve(
        &self,
        field: &Field,
        operation: Operation,
        value: &mut Value,
        errors: &mut InvalidInput,
    ) -> laravel::Result<()> {
        let Value::Array(items) = value else {
            return Ok(());
        };
        for (index, item) in items.iter_mut().enumerate() {
            let path = format!("{}.{index}", field.name());
            let values = match item.take() {
                Value::Object(values) => self.form.validate(operation, values, &path, errors).await?,
                _ => None,
            };
            match values {
                Some(values) => *item = Value::Object(values),
                None => {
                    let attribute = field.field_rules().attribute(&field.label());
                    errors.add(path, format!("Item {} of the {attribute} field is invalid.", index + 1));
                }
            }
        }
        Ok(())
    }

    /// The items of `value`, the record's value of the field `field`, as the edit and View pages
    /// show them: each item after its form's `format_state` hooks. Fails with a `413` when there are
    /// more than the field processes.
    fn format(&self, field: &str, value: Value) -> laravel::Result<Value> {
        self.check_count(field, Some(&value))?;
        match value {
            Value::Array(items) => Ok(Value::Array(
                items
                    .into_iter()
                    .map(|item| self.form.format(item))
                    .collect::<laravel::Result<_>>()?,
            )),
            value => Ok(value),
        }
    }
}

impl fmt::Debug for Items {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Items")
            .field("max_items_for_processing", &self.max_items_for_processing)
            .finish_non_exhaustive()
    }
}

/// The form that each item fills, whatever the type of its items.
pub(super) trait ItemForm: Send + Sync {
    /// Resolves `item`, the item at `path`, as the form resolves a page's input, validates what it
    /// writes with its fields' rules, and returns it. Its errors are added to `errors` under `path`.
    /// `None` when the item isn't one that the form fills, such as a block of no known type.
    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>>;

    /// `item` as the edit and View pages show it.
    fn format(&self, item: Value) -> laravel::Result<Value>;

    /// The fields of the form that upload files, which a save stores.
    fn upload_fields(&self) -> Vec<&Field>;
}

impl<I: 'static> ItemForm for Form<I> {
    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>> {
        Box::pin(async move {
            let mut item_errors = InvalidInput::new();
            let item = match self.resolve(operation, item, None, &FieldAccess::default(), &[]) {
                Ok((states, mut item)) => {
                    if let Err(invalid) = item_rules(self, operation, &states).validate(&item).await {
                        match invalid {
                            ValidationError::Invalid(invalid) => item_errors = invalid,
                            ValidationError::Failed(error) => return Err(error),
                        }
                    }
                    self.resolve_items(operation, &mut item, &mut item_errors).await?;
                    item
                }
                Err(error) => {
                    item_errors = error.downcast_ref::<InvalidInput>().cloned().ok_or(error)?;
                    Map::new()
                }
            };
            for (key, messages) in item_errors.errors() {
                for message in messages {
                    errors.add(format!("{path}.{key}"), message);
                }
            }
            Ok(Some(item))
        })
    }

    fn format(&self, item: Value) -> laravel::Result<Value> {
        self.format_states(item)
    }

    fn upload_fields(&self) -> Vec<&Field> {
        self.fields().filter(|field| field.upload().is_some()).collect()
    }
}

/// The rules of an item's fields over their `states`. `Repeater::schema` rejects a `unique` field,
/// whose rule only a model's column has.
fn item_rules<I: 'static>(form: &Form<I>, operation: Operation, states: &FieldStates) -> Rules {
    form.extend_rules(Rules::new(), operation, states, |name| -> Rule {
        unreachable!("the item field `{name}` can't be unique")
    })
}

impl<M: 'static> Form<M> {
    /// Fails with a `413` when the input of one of the form's lists of items holds more items than
    /// it processes.
    pub(crate) fn check_items_for_processing(&self, input: &Map<String, Value>) -> laravel::Result<()> {
        for field in self.fields() {
            if let Some(items) = field.items() {
                items.check_count(field.name(), input.get(field.name()))?;
            }
        }
        Ok(())
    }

    /// Resolves and validates the items of each list of items that `input`, a resolved input, writes,
    /// in place, and adds their errors to `errors` (see [`Repeater`]).
    pub(crate) async fn resolve_items(
        &self,
        operation: Operation,
        input: &mut Map<String, Value>,
        errors: &mut InvalidInput,
    ) -> laravel::Result<()> {
        for field in self.fields() {
            if let (Some(items), Some(value)) = (field.items(), input.get_mut(field.name())) {
                items.resolve(field, operation, value, errors).await?;
            }
        }
        Ok(())
    }
}

/// `value`, the record's value of `field`, with its items as the edit and View pages show them, when
/// it is a list of items.
pub(crate) fn format_items(field: &Field, value: Value) -> laravel::Result<Value> {
    match field.items() {
        Some(items) => items.format(field.name(), value),
        None => Ok(value),
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::action::InputField;
    use crate::action::input::decode_input;
    use crate::form::{FormComponent, Select, TextInput, field};
    use crate::model_column::fixtures::Post;

    /// Runs a future that never waits, as validation without database rules doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    /// A team member, as `#[derive(halogen::Input)]` would make it an item.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Member {
        name: String,
        role: String,
        #[serde(default)]
        email: Option<String>,
    }

    impl Member {
        const NAME: InputField<Self, String> = InputField::new("name");
        const ROLE: InputField<Self, String> = InputField::new("role");
        const EMAIL: InputField<Self, Option<String>> = InputField::new("email");
    }

    impl Input for Member {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl FormValue for Member {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    /// `Post::members`, a JSON list of members.
    struct Members;

    impl ModelColumn<Post> for Members {
        type Value = Json<Vec<Member>>;

        fn name(&self) -> &'static str {
            "members"
        }
    }

    fn members() -> Repeater<Post, Member> {
        Repeater::new(Members).schema(|item| {
            item.columns(2).components((
                TextInput::new(Member::NAME).required().max_length(5),
                Select::new(Member::ROLE).options([("member", "Member"), ("owner", "Owner")]),
                TextInput::new(Member::EMAIL)
                    .email()
                    .required_when(field(Member::ROLE).eq("owner")),
            ))
        })
    }

    fn input(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    fn validate(form: &Form<Post>, value: Value) -> laravel::Result<Map<String, Value>> {
        ready(form.validate(Operation::Create, input(value), None, |_| -> Rule {
            unreachable!("no field is unique")
        }))
    }

    fn errors(result: laravel::Result<Map<String, Value>>) -> Vec<(String, Vec<String>)> {
        let error = result.expect_err("the input is invalid");
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        invalid.errors().clone().into_iter().collect()
    }

    fn member(name: &str) -> Value {
        json!({ "name": name, "role": "member" })
    }

    #[test]
    fn the_item_form_and_the_list_options_reach_the_schema() {
        let repeater = members()
            .min_items(1)
            .max_items(3)
            .item_label(Member::NAME)
            .add_action_label("Add member")
            .without_reordering()
            .cloneable()
            .collapsed();
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&repeater)).unwrap();
        assert_eq!(
            (&schema["component"], &schema["name"], &schema["default"]),
            (&json!("Repeater"), &json!("members"), &json!([]))
        );
        assert_eq!(schema["columns"], json!({ "sm": 2 }));
        assert_eq!(
            (&schema["minItems"], &schema["maxItems"], &schema["itemLabel"]),
            (&json!(1), &json!(3), &json!("name"))
        );
        assert_eq!(schema["addActionLabel"], json!("Add member"));
        assert_eq!(
            (
                &schema["reorderable"],
                &schema["cloneable"],
                &schema["collapsible"],
                &schema["collapsed"]
            ),
            (&json!(false), &json!(true), &json!(true), &json!(true))
        );
        assert!(schema.get("addable").is_none() && schema.get("deletable").is_none());
        let children = schema["children"].as_array().unwrap();
        assert_eq!(children.len(), 3);
        assert_eq!(
            (&children[0]["name"], &children[0]["required"]),
            (&json!("name"), &json!(true))
        );
        assert_eq!(
            children[2]["requiredWhen"],
            json!({ "op": "eq", "field": "role", "value": "owner" })
        );
    }

    #[test]
    fn each_item_is_validated_with_its_own_values_and_reported_under_its_path() {
        let form = Form::<Post>::new().components((members(),));
        let result = validate(
            &form,
            json!({ "members": [member("Ann"), { "name": "", "role": "owner" }, member("Bartholomew")] }),
        );
        assert_eq!(
            errors(result),
            [
                (
                    "members.1.name".to_owned(),
                    vec!["The name field is required.".to_owned()]
                ),
                (
                    "members.1.email".to_owned(),
                    vec!["The email field is required.".to_owned()]
                ),
                (
                    "members.2.name".to_owned(),
                    vec!["The name field must not be greater than 5 characters.".to_owned()]
                ),
            ]
        );
    }

    #[test]
    fn an_item_keeps_only_the_values_of_its_fields() {
        let form = Form::<Post>::new().components((members(),));
        let written = validate(
            &form,
            json!({ "members": [{ "name": "Ann", "role": "owner", "email": "ann@example.com", "admin": true }] }),
        )
        .unwrap();
        assert_eq!(
            Value::Object(written),
            json!({ "members": [{ "name": "Ann", "role": "owner", "email": "ann@example.com" }] })
        );
    }

    #[test]
    fn the_list_is_validated_as_a_whole_too() {
        let form = Form::<Post>::new().components((members().required().min_items(2),));
        assert_eq!(
            errors(validate(&form, json!({ "members": [member("Ann"), "Bob"] }))),
            [(
                "members.1".to_owned(),
                vec!["Item 2 of the members field is invalid.".to_owned()]
            )]
        );
        assert_eq!(
            errors(validate(&form, json!({ "members": [member("Ann")] })))[0].0,
            "members"
        );
        assert_eq!(errors(validate(&form, json!({ "members": "Ann" })))[0].0, "members");
    }

    #[test]
    fn more_items_than_the_field_processes_are_a_413_before_any_is_read() {
        let form = Form::<Post>::new().components((members(),));
        let items = |count: usize| json!({ "members": vec![json!("not an item"); count] });
        let error = validate(&form, items(MAX_ITEMS_FOR_PROCESSING + 1)).unwrap_err();
        assert_eq!(error.status().as_u16(), 413);
        assert_eq!(
            errors(validate(&form, items(MAX_ITEMS_FOR_PROCESSING))).len(),
            MAX_ITEMS_FOR_PROCESSING
        );

        let form = Form::<Post>::new().components((members().max_items_for_processing(2),));
        assert_eq!(validate(&form, items(3)).unwrap_err().status().as_u16(), 413);
        let error = form.format_states(json!({ "members": [member("A"), member("B"), member("C")] }));
        assert_eq!(
            error.unwrap_err().status().as_u16(),
            413,
            "nor does the edit page load them"
        );

        let form = Form::<Post>::new().components((members().without_max_items_for_processing(),));
        assert!(validate(&form, json!({ "members": vec![member("Ann"); 600] })).is_ok());
    }

    #[test]
    fn items_decode_into_the_column_type() {
        let decoded = <Json<Vec<Member>> as FormValue>::decode(json!([member("Ann")])).unwrap();
        assert_eq!(
            decoded.0,
            [Member {
                name: "Ann".into(),
                role: "member".into(),
                email: None
            }]
        );
        assert!(<Json<Vec<Member>> as FormValue>::decode(json!([{ "name": "Ann" }])).is_none());
    }

    #[test]
    #[should_panic(expected = "the `name` field of the `members` repeater's items can't be `unique`")]
    fn an_item_field_can_not_be_unique() {
        let _ = Repeater::<Post, Member>::new(Members)
            .schema(|item| item.components((TextInput::new(Member::NAME).unique(),)));
    }

    #[test]
    #[should_panic(expected = "the `members` repeater's items can't show the form action `copy`")]
    fn an_item_shows_no_form_action() {
        let _ = Repeater::<Post, Member>::new(Members).schema(|item| {
            item.components((TextInput::new(Member::NAME)
                .suffix_client_action(crate::action::ClientAction::copy("Copy", Member::NAME)),))
        });
    }
}
