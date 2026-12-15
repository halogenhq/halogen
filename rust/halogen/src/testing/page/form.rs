//! The assertions on a form page: its fields, their states and its errors, and the form's state as
//! the browser starts it.

use std::collections::HashSet;

use serde_json::{Map, Value};

use super::{AssertableHalogenPage, PageOf, field_names};
use crate::form::FormData;
use crate::schema::{Expr, Operation};
use crate::testing::IntoFieldPath;
use crate::{IntoModelColumns, ModelResource, Page};

impl<R: ModelResource> AssertableHalogenPage<R> {
    /// The resource's form field of `field`, with its props, such as `form_field(Post::title)["maxLength"]`.
    /// Fields inside layout components are found too.
    ///
    /// # Panics
    ///
    /// When the form has no such field.
    #[track_caller]
    pub fn form_field(&self, field: impl IntoFieldPath<R::Model>) -> &Value {
        self.field_named(field.into_field_path().as_str())
    }

    /// Assert that the resource's form has the field of `field`, inside a layout component or not.
    #[track_caller]
    pub fn assert_form_field_exists(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        self.field_named(field.into_field_path().as_str());
        self
    }

    /// Assert that the resource's form has no field of `field`, such as one that `visible_for` leaves
    /// out for the user.
    #[track_caller]
    pub fn assert_form_field_does_not_exist(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        let field = field.into_field_path();
        let name = field.as_str();
        let found = find_field(self.expect("resource.form.components"), name).is_some();
        self.check(!found, || {
            format!("expected the form not to have the field `{name}`, but it has")
        })
    }

    /// Assert that the page hides its form's field of `field`: `hidden_on` hides it, or a layout
    /// around it, on the page's operation, or its `visible_when` or `hidden_when` does over the values
    /// that the page starts the form with, the record's or the fields' defaults. The field must be in
    /// the form; one that `visible_for` leaves out isn't (see
    /// [`assert_form_field_does_not_exist`](Self::assert_form_field_does_not_exist)).
    #[track_caller]
    pub fn assert_form_field_hidden(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        let field = field.into_field_path();
        let name = field.as_str();
        self.field_named(name);
        let form = self.form_state();
        self.check(form.is_hidden(name), || {
            format!(
                "expected the form to hide the field `{name}` on the {} page, but it shows it",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page shows its form's field of `field`, as
    /// [`assert_form_field_hidden`](Self::assert_form_field_hidden) asserts the opposite.
    #[track_caller]
    pub fn assert_form_field_visible(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        let field = field.into_field_path();
        let name = field.as_str();
        self.field_named(name);
        let form = self.form_state();
        self.check(!form.is_hidden(name), || {
            format!(
                "expected the form to show the field `{name}` on the {} page, but it hides it",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page shows its form's field of `field` disabled: `disabled` or `disabled_on`
    /// disables it, or its `disabled_when` does over the values that the page starts the form with.
    #[track_caller]
    pub fn assert_form_field_disabled(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        let field = field.into_field_path();
        let name = field.as_str();
        self.field_named(name);
        let form = self.form_state();
        self.check(form.is_disabled(name), || {
            format!(
                "expected the form to disable the field `{name}` on the {} page, but it doesn't",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page doesn't disable its form's field of `field`, as
    /// [`assert_form_field_disabled`](Self::assert_form_field_disabled) asserts the opposite.
    #[track_caller]
    pub fn assert_form_field_enabled(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        let field = field.into_field_path();
        let name = field.as_str();
        self.field_named(name);
        let form = self.form_state();
        self.check(!form.is_disabled(name), || {
            format!(
                "expected the form to enable the field `{name}` on the {} page, but it disables it",
                form.operation.as_str()
            )
        })
    }

    /// Assert that the page shows its form's field of `field` read-only, as `read_only` does, or
    /// `editable_for` for a user whom the policy doesn't let change it.
    #[track_caller]
    pub fn assert_form_field_read_only(&self, field: impl IntoFieldPath<R::Model>) -> &Self {
        let field = field.into_field_path();
        let name = field.as_str();
        let read_only = self.field_named(name)["readOnly"] == true;
        self.check(read_only, || {
            format!("expected the form's field `{name}` to be read-only, but it isn't")
        })
    }

    /// Assert that the page shows validation errors on the form's fields of `columns`, columns of the
    /// resource's model, as `[Post::title]`, or a tuple to mix their types, as it does after a write
    /// that [`submitted_from`](crate::testing::SubmitsHalogenForms::submitted_from) a page redirects back to it.
    #[track_caller]
    pub fn assert_has_form_errors(&self, columns: impl IntoModelColumns<R::Model>) -> &Self {
        self.assert_errors_on(columns.into_names())
    }

    /// What the page's form submits as the page starts it, once its fields' expressions settle: the
    /// record's values that the edit page's fields write, with the record's version, or the create
    /// page's defaults. A test changes what it needs and sends the rest as the browser does:
    /// `update::<PostResource>(post.id, edit.submitted().set(Post::title, "Fresh"))`.
    #[track_caller]
    pub fn submitted(&self) -> FormData<R::Model> {
        FormData::from_values(self.submitted_values())
    }
}

impl<R> AssertableHalogenPage<R> {
    /// Assert that the page shows no validation error.
    #[track_caller]
    pub fn assert_has_no_form_errors(&self) -> &Self {
        let errors = self.form_errors();
        self.check(errors.is_empty(), || {
            format!("expected the form to have no errors, but it has errors on {errors:?}")
        })
    }

    /// The form's field `name`, or a failure that names the fields there are.
    #[track_caller]
    fn field_named(&self, name: &str) -> &Value {
        let components = self.expect("resource.form.components");
        match find_field(components, name) {
            Some(field) => field,
            None => {
                let mut names = Vec::new();
                field_names(components, &mut names);
                self.fail(format!(
                    "expected the form to have the field `{name}`, but it has {names:?}"
                ))
            }
        }
    }

    /// What the page's form submits as [`submitted`](AssertableHalogenPage::submitted) reads it.
    #[track_caller]
    pub(in crate::testing) fn submitted_values(&self) -> Map<String, Value> {
        let mut values = self.submitted_form(self.operation());
        if let Some(version) = self.form_record().and_then(|record| record.get("version")) {
            values.insert("version".to_owned(), version.clone());
        }
        values
    }
}

impl<P: Page> AssertableHalogenPage<PageOf<P>> {
    /// Assert that the page shows validation errors on the form's fields of `columns`, columns of the
    /// page's data, as `[Settings::site_name]`, or a tuple to mix their types, as it does after a
    /// submit that [`submitted_from`](crate::testing::SubmitsHalogenForms::submitted_from) the page
    /// redirects back to it.
    #[track_caller]
    pub fn assert_has_form_errors(&self, columns: impl IntoModelColumns<P::Data>) -> &Self {
        self.assert_errors_on(columns.into_names())
    }
}

impl<R> AssertableHalogenPage<R> {
    #[track_caller]
    fn assert_errors_on(&self, names: Vec<&'static str>) -> &Self {
        let errors = self.form_errors();
        for name in names {
            self.check(errors.contains(&name), || {
                format!("expected the form to have an error on `{name}`, but it has errors on {errors:?}")
            });
        }
        self
    }
}

/// A form as its page starts it: the components it shows on the page's operation, and the values
/// that its fields submit once their expressions settle, as the browser resolves them
/// (`packages/core/src/expr.ts`).
pub(super) struct FormState<'a> {
    operation: Operation,
    components: &'a Value,
    /// The fields that the page shows, inside layouts or not, whose values the form submits.
    pub(super) fields: Vec<&'a Value>,
    /// The shown fields that `disabled` or `disabled_on` disable on the page.
    disabled: HashSet<&'a str>,
    /// What the form submits once the fields' expressions settle.
    pub(super) submitted: Map<String, Value>,
    /// The fields whose expressions never settle, which the browser disables.
    pub(super) unsettled: HashSet<&'a str>,
}

impl<'a> FormState<'a> {
    pub(super) fn new(components: &'a Value, operation: Operation, record: Option<&Map<String, Value>>) -> Self {
        let mut fields = Vec::new();
        shown_fields(components, operation, &mut fields);
        let values = fields
            .iter()
            .filter_map(|field| {
                let name = field["name"].as_str()?;
                let value = match record {
                    Some(record) => record.get(name),
                    None => field.get("default"),
                };
                Some((name.to_owned(), initial_value(field, value)?))
            })
            .collect();
        let disabled = fields
            .iter()
            .filter(|field| is_disabled_on(field, operation))
            .filter_map(|field| field["name"].as_str())
            .collect();
        let mut form = Self {
            operation,
            components,
            fields,
            disabled,
            submitted: Map::new(),
            unsettled: HashSet::new(),
        };
        form.settle(&values);
        form
    }

    /// Evaluates the fields' expressions until no field's state changes: a hidden or disabled field
    /// submits nothing, nor does a read-only one, which can change the others' expressions. When a
    /// round per field, and one more, leave some field's state still changing, those fields are
    /// unsettled.
    fn settle(&mut self, values: &Map<String, Value>) {
        let read_only: HashSet<&str> = self
            .fields
            .iter()
            .filter(|field| field["readOnly"] == true)
            .filter_map(|field| field["name"].as_str())
            .collect();
        let mut excluded = HashSet::new();
        let mut changed = HashSet::new();
        for _ in 0..=self.fields.len() {
            let locked =
                |name: &str| self.disabled.contains(name) || read_only.contains(name) || excluded.contains(name);
            self.submitted = values
                .iter()
                .filter(|(name, _)| !locked(name))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            let next: HashSet<&'a str> = self
                .fields
                .iter()
                .filter(|field| {
                    let (hidden, disabled) = expressions(field, &self.submitted);
                    hidden || disabled
                })
                .filter_map(|field| field["name"].as_str())
                .collect();
            if next == excluded {
                return;
            }
            changed = next.symmetric_difference(&excluded).copied().collect();
            excluded = next;
        }
        self.unsettled = changed;
    }

    /// Whether the page hides the component `name`.
    pub(super) fn is_hidden(&self, name: &str) -> bool {
        let mut shown = Vec::new();
        shown_components(self.components, self.operation, &mut shown);
        match shown.into_iter().find(|component| component["name"] == name) {
            Some(component) => expressions(component, &self.submitted).0,
            None => true,
        }
    }

    /// Whether the page shows the field `name` disabled.
    pub(super) fn is_disabled(&self, name: &str) -> bool {
        find_field(self.components, name)
            .is_some_and(|field| is_disabled_on(field, self.operation) || expressions(field, &self.submitted).1)
            || self.unsettled.contains(name)
    }
}

/// Whether `component`'s expressions hide it, and whether they disable it, over `values`.
fn expressions(component: &Value, values: &Map<String, Value>) -> (bool, bool) {
    let holds = |prop: &str| {
        component
            .get(prop)
            .map(|expr| match serde_json::from_value::<Expr>(expr.clone()) {
                Ok(expr) => expr.evaluate(values),
                Err(error) => panic!("the `{prop}` of `{}` isn't an expression: {error}", component["name"]),
            })
    };
    (
        holds("visibleWhen") == Some(false) || holds("hiddenWhen") == Some(true),
        holds("disabledWhen") == Some(true),
    )
}

/// Whether `disabled` or `disabled_on` disables `field` on `operation`'s page.
fn is_disabled_on(field: &Value, operation: Operation) -> bool {
    field["disabled"] == true || includes(&field["disabledOn"], operation)
}

/// Whether `operations`, a `hiddenOn` or `disabledOn` prop, includes `operation`.
fn includes(operations: &Value, operation: Operation) -> bool {
    operations
        .as_array()
        .is_some_and(|operations| operations.iter().any(|item| item == operation.as_str()))
}

/// The components that `operation`'s page shows, inside the layouts it shows or not.
pub(super) fn shown_components<'a>(components: &'a Value, operation: Operation, shown: &mut Vec<&'a Value>) {
    for component in components.as_array().into_iter().flatten() {
        if includes(&component["hiddenOn"], operation) {
            continue;
        }
        shown.push(component);
        shown_components(&component["children"], operation, shown);
    }
}

/// The fields that `operation`'s page shows: the components with a name, other than layouts and
/// entries, which submit nothing.
fn shown_fields<'a>(components: &'a Value, operation: Operation, fields: &mut Vec<&'a Value>) {
    let mut shown = Vec::new();
    shown_components(components, operation, &mut shown);
    fields.extend(shown.into_iter().filter(|component| {
        component["name"].is_string()
            && component.get("children").is_none()
            && !component["component"]
                .as_str()
                .is_some_and(|name| name.ends_with("Entry"))
    }));
}

/// The value a field starts with, as the browser's form store gives it (`initialValue` in
/// `packages/core/src/form-values.ts`): a switch is a boolean, a number input a number, a list a
/// list, a text a string, and no value `null`. A `Hidden` field without a value has none, as it
/// submits nothing.
fn initial_value(field: &Value, value: Option<&Value>) -> Option<Value> {
    let json = value.cloned().unwrap_or_default();
    let text = || match &json {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    let list = || {
        if json.is_array() {
            json.clone()
        } else {
            Value::Array(Vec::new())
        }
    };
    let choice = || if json == "" { Value::Null } else { json.clone() };
    let multiple = field["multiple"] == true;
    Some(match field["component"].as_str() {
        Some("TextInput") if field["type"] == "number" => match &json {
            Value::Number(_) => json.clone(),
            Value::String(text) => number_value(text),
            _ => Value::Null,
        },
        Some("TextInput") if field["type"] == "password" => text_value(field, String::new()),
        Some("TextInput" | "Textarea" | "ColorPicker") => text_value(field, text()),
        Some("Select" | "ToggleButtons") if multiple => list(),
        Some("Select" | "Radio" | "ToggleButtons") => choice(),
        Some("Toggle" | "Checkbox") => Value::Bool(json == true),
        Some("DateTimePicker" | "TimePicker") => match &json {
            Value::String(text) if !text.is_empty() => json.clone(),
            _ => Value::Null,
        },
        Some("TagsInput" | "CheckboxList") => list(),
        Some("FileUpload") if multiple => list(),
        Some("FileUpload") => match &json {
            Value::String(text) if !text.is_empty() => json.clone(),
            _ => Value::Null,
        },
        Some("KeyValue") if json.is_object() => json,
        Some("KeyValue") => Value::Object(Map::new()),
        Some("Hidden") => value?.clone(),
        _ => json,
    })
}

/// A text's value: `null` for an empty text of a nullable column, so that clearing it stores no value.
fn text_value(field: &Value, text: String) -> Value {
    if field["nullable"] == true && text.is_empty() {
        Value::Null
    } else {
        Value::String(text)
    }
}

/// A number input's value from its text: a number, or `null` when it is empty. Text that isn't a
/// number, or an integer that a double can't hold exactly, stays as typed.
pub(super) fn number_value(text: &str) -> Value {
    const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Value::Null;
    }
    match trimmed.parse::<f64>() {
        Ok(number) if number.is_finite() && number.fract() == 0.0 && number.abs() <= MAX_SAFE_INTEGER => {
            Value::from(number as i64)
        }
        Ok(number) if number.is_finite() && number.fract() != 0.0 => Value::from(number),
        _ => Value::String(text.to_owned()),
    }
}

/// A route key as the URL spells it.
pub(super) fn key_string(value: &Value) -> Option<String> {
    match value {
        Value::String(key) => Some(key.clone()),
        Value::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

/// The field `name` among `components`, or among the children of a layout component.
pub(super) fn find_field<'a>(components: &'a Value, name: &str) -> Option<&'a Value> {
    components.as_array()?.iter().find_map(|component| {
        if component["name"] == name {
            Some(component)
        } else {
            find_field(&component["children"], name)
        }
    })
}
