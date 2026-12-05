use std::collections::HashSet;
use std::fmt::Display;
use std::ops::Deref;

use laravel::inertia::AssertablePage;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::RecordAbility;
use crate::action::ActionName;
use crate::schema::{self, Expr, Operation, Status};

/// A page that Halogen rendered, such as a resource's list or edit page. Each assertion panics with
/// a descriptive message when it fails.
///
/// The page dereferences to the framework's `AssertablePage` for the other Inertia assertions, and
/// repeats the common ones so that they chain with Halogen's: `.resource("posts").equals(…)`.
#[derive(Clone, Debug)]
pub struct AssertableHalogenPage {
    page: AssertablePage,
}

impl AssertableHalogenPage {
    pub(super) fn new(page: AssertablePage) -> Self {
        Self { page }
    }

    /// Assert the page component, such as `Halogen/Resources/Index`. Unlike `AssertablePage`'s, it
    /// doesn't look for a page file in the host's `resources/js/pages`.
    #[track_caller]
    pub fn component(&self, expected: &str) -> &Self {
        let actual = &self.page.page().component;
        assert!(
            actual == expected,
            "expected the Halogen page `{expected}`, but it's `{actual}`\n\n{:#}",
            self.props()
        );
        self
    }

    /// Assert that the page belongs to the resource with the given slug, such as `posts`.
    #[track_caller]
    pub fn resource(&self, slug: &str) -> &Self {
        let actual = self.expect("resource.slug").as_str();
        assert!(
            actual == Some(slug),
            "expected the page of the `{slug}` resource, but it's of `{}`",
            actual.unwrap_or_default()
        );
        self
    }

    /// Assert that the table shows the records whose route keys are `keys`: ids, or slugs when the
    /// model's route key is a slug.
    #[track_caller]
    pub fn assert_can_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            assert!(
                shown.contains(&key),
                "expected the table to show the record `{key}`, but it shows {shown:?}"
            );
        }
        self
    }

    /// Assert that the table doesn't show the records whose route keys are `keys`.
    #[track_caller]
    pub fn assert_can_not_see_table_records(&self, keys: impl IntoIterator<Item = impl Display>) -> &Self {
        let shown = self.table_record_keys();
        for key in keys.into_iter().map(|key| key.to_string()) {
            assert!(
                !shown.contains(&key),
                "expected the table not to show the record `{key}`, but it shows {shown:?}"
            );
        }
        self
    }

    /// Assert the number of records that the table matches, which is the paginator's `total`.
    /// Simple and cursor pagination don't count the records, so on those tables it's the number of
    /// rows on the page.
    #[track_caller]
    pub fn assert_count_table_records(&self, count: usize) -> &Self {
        let actual = match self.page.prop("records.total").and_then(Value::as_u64) {
            Some(total) => total as usize,
            None => self.table_records().len(),
        };
        assert!(
            actual == count,
            "expected the table to have {count} records, but it has {actual}"
        );
        self
    }

    /// Assert that the resource's table has the column `name`.
    #[track_caller]
    pub fn assert_table_column_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.columns"));
        assert!(
            names.contains(&name),
            "expected the table to have the column `{name}`, but it has {names:?}"
        );
        self
    }

    /// Assert that the resource's table has the filter `name`, which reads `filter[name]`.
    #[track_caller]
    pub fn assert_table_filter_exists(&self, name: &str) -> &Self {
        let names = component_names(self.expect("resource.table.filters"));
        assert!(
            names.contains(&name),
            "expected the table to have the filter `{name}`, but it has {names:?}"
        );
        self
    }

    /// Assert that the resource's form has the field `name`, inside a layout component or not.
    #[track_caller]
    pub fn assert_form_field_exists(&self, name: &str) -> &Self {
        self.form_field(name);
        self
    }

    /// Assert that the resource's form has no field `name`, such as one that `visible_to` leaves out
    /// for the user.
    #[track_caller]
    pub fn assert_form_field_does_not_exist(&self, name: &str) -> &Self {
        assert!(
            find_field(self.expect("resource.form.components"), name).is_none(),
            "expected the form not to have the field `{name}`, but it has"
        );
        self
    }

    /// Assert that the page hides its form's field `name`: `hidden_on` hides it, or a layout around
    /// it, on the page's operation, or its `visible_when` or `hidden_when` does over the values that
    /// the page starts the form with, the record's or the fields' defaults. The field must be in the
    /// form; one that `visible_to` leaves out isn't (see
    /// [`assert_form_field_does_not_exist`](Self::assert_form_field_does_not_exist)).
    #[track_caller]
    pub fn assert_form_field_hidden(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        assert!(
            form.is_hidden(name),
            "expected the form to hide the field `{name}` on the {} page, but it shows it",
            form.operation.as_str()
        );
        self
    }

    /// Assert that the page shows its form's field `name`, as
    /// [`assert_form_field_hidden`](Self::assert_form_field_hidden) asserts the opposite.
    #[track_caller]
    pub fn assert_form_field_visible(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        assert!(
            !form.is_hidden(name),
            "expected the form to show the field `{name}` on the {} page, but it hides it",
            form.operation.as_str()
        );
        self
    }

    /// Assert that the page shows its form's field `name` disabled: `disabled` or `disabled_on`
    /// disables it, or its `disabled_when` does over the values that the page starts the form with.
    #[track_caller]
    pub fn assert_form_field_disabled(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        assert!(
            form.is_disabled(name),
            "expected the form to disable the field `{name}` on the {} page, but it doesn't",
            form.operation.as_str()
        );
        self
    }

    /// Assert that the page doesn't disable its form's field `name`, as
    /// [`assert_form_field_disabled`](Self::assert_form_field_disabled) asserts the opposite.
    #[track_caller]
    pub fn assert_form_field_enabled(&self, name: &str) -> &Self {
        self.form_field(name);
        let form = self.form_state();
        assert!(
            !form.is_disabled(name),
            "expected the form to enable the field `{name}` on the {} page, but it disables it",
            form.operation.as_str()
        );
        self
    }

    /// Assert that the page shows its form's field `name` read-only, as `read_only` does, or
    /// `editable_by` for a user whom the policy doesn't let change it.
    #[track_caller]
    pub fn assert_form_field_read_only(&self, name: &str) -> &Self {
        assert!(
            self.form_field(name)["readOnly"] == true,
            "expected the form's field `{name}` to be read-only, but it isn't"
        );
        self
    }

    /// Assert that the page shows validation errors on the form's fields `names`, as it does after a
    /// write that [`submitted_from`](super::SubmitsHalogenForms::submitted_from) a page redirects
    /// back to it.
    #[track_caller]
    pub fn assert_has_form_errors<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> &Self {
        let errors = self.form_errors();
        for name in names {
            assert!(
                errors.contains(&name),
                "expected the form to have an error on `{name}`, but it has errors on {errors:?}"
            );
        }
        self
    }

    /// Assert that the page shows no validation error.
    #[track_caller]
    pub fn assert_has_no_form_errors(&self) -> &Self {
        let errors = self.form_errors();
        assert!(
            errors.is_empty(),
            "expected the form to have no errors, but it has errors on {errors:?}"
        );
        self
    }

    /// Assert that the list lets the user `ability` the record whose route key is `key`, as its
    /// `can` prop tells the table: the policy allows it.
    #[track_caller]
    pub fn assert_record_allowed(&self, ability: RecordAbility, key: impl Display) -> &Self {
        let (key, ability, abilities) = self.record_abilities(ability, key);
        assert!(
            abilities.contains(&ability),
            "expected the user to be allowed to {ability} the record `{key}`, but they may {abilities:?}"
        );
        self
    }

    /// Assert that the list doesn't let the user `ability` the record whose route key is `key`: the
    /// policy forbids it, so the request would be denied.
    #[track_caller]
    pub fn assert_record_forbidden(&self, ability: RecordAbility, key: impl Display) -> &Self {
        let (key, ability, abilities) = self.record_abilities(ability, key);
        assert!(
            !abilities.contains(&ability),
            "expected the user to be forbidden to {ability} the record `{key}`, but they may {abilities:?}"
        );
        self
    }

    /// Assert that the record whose route key is `key` shows the action `A`, enabled or not: a row
    /// of the list, or the record of an edit or View page, whose header shows its actions.
    #[track_caller]
    pub fn assert_record_action_visible<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        assert!(
            actions.contains_key(A::NAME),
            "expected the record `{key}` to show the action `{}`, but it shows {:?}",
            A::NAME,
            actions.keys().collect::<Vec<_>>()
        );
        self
    }

    /// Assert that the record whose route key is `key` hides the action `A`: its `visible` closure,
    /// its policy or the user's authorization hides it.
    #[track_caller]
    pub fn assert_record_action_hidden<A: ActionName>(&self, key: impl Display) -> &Self {
        let key = key.to_string();
        let actions = self.record_actions(&key);
        assert!(
            !actions.contains_key(A::NAME),
            "expected the record `{key}` to hide the action `{}`, but it shows it",
            A::NAME
        );
        self
    }

    /// The form field `name`, with its props, such as `field["maxLength"]`. Fields inside layout
    /// components are found too.
    ///
    /// # Panics
    ///
    /// Panics when the form has no such field.
    #[track_caller]
    pub fn form_field(&self, name: &str) -> &Value {
        let components = self.expect("resource.form.components");
        match find_field(components, name) {
            Some(field) => field,
            None => {
                let mut names = Vec::new();
                field_names(components, &mut names);
                panic!("expected the form to have the field `{name}`, but it has {names:?}")
            }
        }
    }

    /// Assert the notification that the page shows as a toast, such as
    /// `assert_notified(Status::Success, "Saved.")`, without a body. A write flashes its
    /// notification for the page it redirects to.
    #[track_caller]
    pub fn assert_notified(&self, status: Status, title: &str) -> &Self {
        let toast = schema::Notification {
            title: title.into(),
            body: None,
            status,
            icon: None,
            icon_color: None,
            duration: None,
            actions: Vec::new(),
        };
        self.page.flash("toast", toast);
        self
    }

    /// Assert that the prop exists.
    #[track_caller]
    pub fn has(&self, path: &str) -> &Self {
        self.page.has(path);
        self
    }

    /// Assert the number of items in the prop, such as `has_count("records.data", 2)`.
    #[track_caller]
    pub fn has_count(&self, path: &str, count: usize) -> &Self {
        self.page.has_count(path, count);
        self
    }

    /// Assert that the prop doesn't exist.
    #[track_caller]
    pub fn missing(&self, path: &str) -> &Self {
        self.page.missing(path);
        self
    }

    /// Assert the prop's value.
    #[track_caller]
    pub fn equals(&self, path: &str, expected: impl Serialize) -> &Self {
        self.page.equals(path, expected);
        self
    }

    /// The names of the fields that the page's `errors` prop has a validation error on.
    #[track_caller]
    fn form_errors(&self) -> Vec<&str> {
        match self.page.prop("errors").and_then(Value::as_object) {
            Some(errors) => errors.keys().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    /// The record's route key, the ability's name and what the user may do to the record, from
    /// the list's `can` prop.
    #[track_caller]
    fn record_abilities(&self, ability: RecordAbility, key: impl Display) -> (String, &'static str, Vec<&str>) {
        let key = key.to_string();
        let ability = match ability {
            RecordAbility::View => "view",
            RecordAbility::Update => "update",
            RecordAbility::Delete => "delete",
        };
        let can = match self.page.prop("can").and_then(Value::as_object) {
            Some(can) => can,
            None => panic!("expected a list page, with the prop `can`\n\n{:#}", self.props()),
        };
        let abilities = match can.get(&key).and_then(Value::as_array) {
            Some(abilities) => abilities.iter().filter_map(Value::as_str).collect(),
            None => panic!(
                "expected the table to show the record `{key}`, but it shows {:?}",
                self.table_record_keys()
            ),
        };
        (key, ability, abilities)
    }

    /// The states of the actions that the record whose route key is `key` shows, by name: a row's
    /// on a list page, or the record's on an edit or View page.
    #[track_caller]
    fn record_actions(&self, key: &str) -> &Map<String, Value> {
        if let Some(rows) = self.page.prop("recordActions").and_then(Value::as_object) {
            return match rows.get(key).and_then(Value::as_object) {
                Some(actions) => actions,
                None => panic!(
                    "expected the table to show the record `{key}`, but it shows {:?}",
                    self.table_record_keys()
                ),
            };
        }
        let Some(actions) = self.page.prop("actionStates").and_then(Value::as_object) else {
            panic!(
                "expected a list, edit or View page, with the prop `recordActions` or `actionStates`\n\n{:#}",
                self.props()
            );
        };
        let key_name = self.expect("resource.recordRouteKeyName").as_str().unwrap_or("id");
        let shown = self.expect("record").get(key_name).and_then(key_string);
        assert!(
            shown.as_deref() == Some(key),
            "expected the page of the record `{key}`, but it's of `{}`",
            shown.unwrap_or_default()
        );
        actions
    }

    /// What the page's form would submit on `operation`'s page started with the page's record, once
    /// its fields' conditions settle: the record's values that the fields of that page write.
    #[track_caller]
    pub(super) fn submitted_form(&self, operation: Operation) -> Map<String, Value> {
        let record = self.page.prop("record").and_then(Value::as_object);
        FormState::new(self.expect("resource.form.components"), operation, record).submitted
    }

    /// The page's form as the page starts it, for the assertions on its fields' states.
    #[track_caller]
    fn form_state(&self) -> FormState<'_> {
        let operation = match self.page.page().component.as_str() {
            "Halogen/Resources/Edit" => Operation::Edit,
            "Halogen/Resources/View" => Operation::View,
            // The list carries the form as the create page shows it.
            "Halogen/Resources/Create" | "Halogen/Resources/Index" => Operation::Create,
            component => panic!("expected a page with the resource's form, but it's `{component}`"),
        };
        let record = self.page.prop("record").and_then(Value::as_object);
        FormState::new(self.expect("resource.form.components"), operation, record)
    }

    /// The route keys of the records the table shows.
    #[track_caller]
    fn table_record_keys(&self) -> Vec<String> {
        let key_name = self.expect("resource.recordRouteKeyName").as_str().unwrap_or("id");
        self.table_records()
            .iter()
            .filter_map(|record| record.get(key_name).and_then(key_string))
            .collect()
    }

    #[track_caller]
    fn table_records(&self) -> &Vec<Value> {
        match self.page.prop("records.data").and_then(Value::as_array) {
            Some(records) => records,
            None => panic!(
                "expected a list page, with the prop `records.data`\n\n{:#}",
                self.props()
            ),
        }
    }

    #[track_caller]
    fn expect(&self, path: &str) -> &Value {
        match self.page.prop(path) {
            Some(value) => value,
            None => panic!(
                "expected a resource's page, with the prop `{path}`, but it's `{}`\n\n{:#}",
                self.page.page().component,
                self.props()
            ),
        }
    }

    fn props(&self) -> Value {
        Value::Object(self.page.page().props.clone())
    }
}

impl Deref for AssertableHalogenPage {
    type Target = AssertablePage;

    fn deref(&self) -> &AssertablePage {
        &self.page
    }
}

/// A form as its page starts it: the components it shows on the page's operation, and the values
/// that its fields submit once their conditions settle, as the browser resolves them
/// (`packages/react/src/lib/expr.ts`).
struct FormState<'a> {
    operation: Operation,
    components: &'a Value,
    /// The fields that the page shows, inside layouts or not, whose values the form submits.
    fields: Vec<&'a Value>,
    /// The shown fields that `disabled` or `disabled_on` disable on the page.
    disabled: HashSet<&'a str>,
    /// What the form submits once the fields' conditions settle.
    submitted: Map<String, Value>,
    /// The fields whose conditions never settle, which the browser disables.
    unsettled: HashSet<&'a str>,
}

impl<'a> FormState<'a> {
    fn new(components: &'a Value, operation: Operation, record: Option<&Map<String, Value>>) -> Self {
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

    /// Evaluates the fields' conditions until no field's state changes: a hidden or disabled field
    /// submits nothing, nor does a read-only one, which can change the others' conditions. When a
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
                    let (hidden, disabled) = conditions(field, &self.submitted);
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
    fn is_hidden(&self, name: &str) -> bool {
        let mut shown = Vec::new();
        shown_components(self.components, self.operation, &mut shown);
        match shown.into_iter().find(|component| component["name"] == name) {
            Some(component) => conditions(component, &self.submitted).0,
            None => true,
        }
    }

    /// Whether the page shows the field `name` disabled.
    fn is_disabled(&self, name: &str) -> bool {
        find_field(self.components, name)
            .is_some_and(|field| is_disabled_on(field, self.operation) || conditions(field, &self.submitted).1)
            || self.unsettled.contains(name)
    }
}

/// Whether `component`'s conditions hide it, and whether they disable it, over `values`.
fn conditions(component: &Value, values: &Map<String, Value>) -> (bool, bool) {
    let holds = |prop: &str| {
        component
            .get(prop)
            .map(|expr| match serde_json::from_value::<Expr>(expr.clone()) {
                Ok(expr) => expr.evaluate(values),
                Err(error) => panic!("the `{prop}` of `{}` isn't a condition: {error}", component["name"]),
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
fn shown_components<'a>(components: &'a Value, operation: Operation, shown: &mut Vec<&'a Value>) {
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
/// `packages/react/src/lib/form-store.ts`): a switch is a boolean, a number input a number, a list a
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
fn number_value(text: &str) -> Value {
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
fn key_string(value: &Value) -> Option<String> {
    match value {
        Value::String(key) => Some(key.clone()),
        Value::Number(key) => Some(key.to_string()),
        _ => None,
    }
}

/// The field `name` among `components`, or among the children of a layout component.
fn find_field<'a>(components: &'a Value, name: &str) -> Option<&'a Value> {
    components.as_array()?.iter().find_map(|component| {
        if component["name"] == name {
            Some(component)
        } else {
            find_field(&component["children"], name)
        }
    })
}

/// The names of a table's columns or filters.
fn component_names(components: &Value) -> Vec<&str> {
    components
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|component| component["name"].as_str())
        .collect()
}

fn field_names<'a>(components: &'a Value, names: &mut Vec<&'a str>) {
    for component in components.as_array().into_iter().flatten() {
        names.extend(component["name"].as_str());
        field_names(&component["children"], names);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn page(props: Value) -> AssertableHalogenPage {
        let body =
            json!({ "component": "Halogen/Resources/Index", "props": props, "url": "/admin/posts", "version": "1" });
        AssertableHalogenPage::new(AssertablePage::from_body(&body.to_string()))
    }

    fn resource(key: &str) -> Value {
        json!({
            "slug": "categories",
            "recordRouteKeyName": key,
            "form": { "components": [
                { "component": "TextInput", "name": "name" },
                { "component": "Section", "children": [{ "component": "TextInput", "name": "slug" }] },
            ] },
            "table": {
                "columns": [{ "component": "TextColumn", "name": "name" }],
                "filters": [{ "component": "TernaryFilter", "name": "verified" }],
            },
        })
    }

    #[test]
    fn table_records_are_found_by_their_route_key() {
        page(json!({ "resource": resource("slug"), "records": { "data": [{ "id": 1, "slug": "news" }, { "id": 2, "slug": "tips" }] } }))
            .component("Halogen/Resources/Index")
            .resource("categories")
            .assert_can_see_table_records(["news", "tips"])
            .assert_can_not_see_table_records([1, 2]);
    }

    #[test]
    fn table_records_are_counted_by_the_total_or_else_on_the_page() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "total": 3 } }))
            .assert_count_table_records(3);
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }], "next_cursor": null } }))
            .assert_count_table_records(1);
    }

    #[test]
    fn columns_filters_and_fields_are_found_by_name() {
        let page = page(json!({ "resource": resource("id") }));
        page.assert_form_field_exists("name")
            .assert_form_field_exists("slug")
            .assert_table_column_exists("name")
            .assert_table_filter_exists("verified");
        assert_eq!(page.form_field("slug")["component"], "TextInput");
    }

    #[test]
    #[should_panic(expected = "expected the form to have the field `title`, but it has [\"name\", \"slug\"]")]
    fn a_missing_field_names_the_fields_there_are() {
        page(json!({ "resource": resource("id") })).assert_form_field_exists("title");
    }

    #[test]
    #[should_panic(expected = "expected the table to have the filter `published`, but it has [\"verified\"]")]
    fn a_missing_filter_names_the_filters_there_are() {
        page(json!({ "resource": resource("id") })).assert_table_filter_exists("published");
    }

    #[test]
    #[should_panic(expected = "expected the table to show the record `2`, but it shows [\"1\"]")]
    fn a_missing_record_names_the_records_there_are() {
        page(json!({ "resource": resource("id"), "records": { "data": [{ "id": 1 }] } }))
            .assert_can_see_table_records([1, 2]);
    }

    #[test]
    #[should_panic(expected = "expected the table to have 2 records, but it has 3")]
    fn a_wrong_count_names_the_total() {
        page(json!({ "resource": resource("id"), "records": { "data": [], "total": 3 } }))
            .assert_count_table_records(2);
    }

    #[test]
    #[should_panic(expected = "expected the Halogen page `Halogen/Resources/Edit`")]
    fn the_component_is_compared_without_a_page_file() {
        page(json!({})).component("Halogen/Resources/Edit");
    }

    fn page_of(component: &str, props: Value) -> AssertableHalogenPage {
        let body = json!({ "component": component, "props": props, "url": "/admin/posts/1/edit", "version": "1" });
        AssertableHalogenPage::new(AssertablePage::from_body(&body.to_string()))
    }

    fn form(components: Value) -> Value {
        json!({ "slug": "posts", "recordRouteKeyName": "id", "form": { "components": components } })
    }

    fn post_form() -> Value {
        form(json!([
            { "component": "TextInput", "name": "title" },
            { "component": "Select", "name": "user_id", "hiddenOn": ["edit"] },
            { "component": "Section", "hiddenOn": ["create"], "children": [
                { "component": "TextInput", "name": "canonical_url", "disabled": true },
                { "component": "TextEntry", "name": "created_at" },
            ] },
            { "component": "Toggle", "name": "published", "default": false, "disabledOn": ["edit"] },
            { "component": "DateTimePicker", "name": "published_at", "visibleWhen": { "op": "isTrue", "field": "published" } },
            { "component": "Radio", "name": "audience", "default": "everyone" },
            { "component": "TextInput", "name": "team", "disabledWhen": { "op": "eq", "field": "audience", "value": "everyone" } },
            { "component": "Select", "name": "reviewer_id", "readOnly": true },
        ]))
    }

    #[test]
    fn fields_are_hidden_by_operation_and_by_conditions_over_the_defaults() {
        let create = page_of("Halogen/Resources/Create", json!({ "resource": post_form() }));
        create
            .assert_form_field_hidden("canonical_url")
            .assert_form_field_hidden("created_at")
            .assert_form_field_hidden("published_at")
            .assert_form_field_disabled("team")
            .assert_form_field_disabled("canonical_url")
            .assert_form_field_read_only("reviewer_id")
            .assert_form_field_does_not_exist("featured")
            .assert_form_field_visible("title")
            .assert_form_field_visible("user_id")
            .assert_form_field_visible("team")
            .assert_form_field_enabled("published")
            .assert_form_field_enabled("reviewer_id");
    }

    #[test]
    fn an_edit_page_starts_from_the_record() {
        let record = json!({ "id": 1, "published": true, "audience": "team", "canonical_url": "https://a.test" });
        let edit = page_of(
            "Halogen/Resources/Edit",
            json!({ "resource": post_form(), "record": record }),
        );
        edit.assert_form_field_hidden("user_id")
            .assert_form_field_disabled("published")
            .assert_form_field_disabled("canonical_url")
            .assert_form_field_visible("created_at")
            .assert_form_field_visible("canonical_url")
            .assert_form_field_enabled("team")
            // A disabled switch submits nothing, so the picker it shows is hidden.
            .assert_form_field_hidden("published_at");
    }

    #[test]
    fn values_start_as_the_browsers_form_store_gives_them() {
        let form = form(json!([
            { "component": "TextInput", "name": "title" },
            { "component": "TextInput", "name": "subtitle", "nullable": true },
            { "component": "TextInput", "name": "views", "type": "number" },
            { "component": "TagsInput", "name": "tags" },
            { "component": "TextInput", "name": "slug", "hiddenWhen": { "op": "eq", "field": "title", "value": "" } },
            { "component": "TextInput", "name": "lede", "hiddenWhen": { "op": "eq", "field": "subtitle", "value": "" } },
            { "component": "TextInput", "name": "rank", "visibleWhen": { "op": "eq", "field": "views", "value": 3 } },
            { "component": "TextInput", "name": "topic", "hiddenWhen": { "op": "filled", "field": "tags" } },
        ]));
        page_of("Halogen/Resources/Create", json!({ "resource": form }))
            .assert_form_field_hidden("slug")
            .assert_form_field_visible("lede")
            .assert_form_field_hidden("rank")
            .assert_form_field_visible("topic");
        let record = json!({ "id": 1, "title": "Hi", "subtitle": "", "views": "3", "tags": null });
        page_of("Halogen/Resources/Edit", json!({ "resource": form, "record": record }))
            .assert_form_field_visible("slug")
            .assert_form_field_visible("lede")
            .assert_form_field_visible("rank");
    }

    #[test]
    fn a_number_inputs_text_reads_as_the_browser_reads_it() {
        assert_eq!(number_value(" 42 "), json!(42));
        assert_eq!(number_value("1.5"), json!(1.5));
        assert_eq!(number_value(""), Value::Null);
        assert_eq!(number_value("abc"), json!("abc"));
        assert_eq!(number_value("9007199254740993"), json!("9007199254740993"));
    }

    #[test]
    #[should_panic(expected = "expected the form to hide the field `title` on the create page, but it shows it")]
    fn a_shown_field_is_not_hidden() {
        page_of("Halogen/Resources/Create", json!({ "resource": post_form() })).assert_form_field_hidden("title");
    }

    #[test]
    #[should_panic(expected = "expected the form to have the field `featured`")]
    fn a_hidden_field_must_be_in_the_form() {
        page_of("Halogen/Resources/Create", json!({ "resource": post_form() })).assert_form_field_hidden("featured");
    }

    /// The cases that every resolver of the conditions shares (`FieldStates::resolve` and `resolveFields`).
    #[test]
    fn conditions_settle_as_the_shared_cases_do() {
        #[derive(serde::Deserialize)]
        struct Case {
            name: String,
            fields: Vec<Value>,
            values: Map<String, Value>,
            excluded: Option<Vec<String>>,
            unsettled: Option<Vec<String>>,
        }
        #[derive(serde::Deserialize)]
        struct Fixture {
            cases: Vec<Case>,
        }
        let fixture: Fixture =
            serde_json::from_str(include_str!("../../../halogen-schema/fixtures/field-state-cases.json")).unwrap();
        for case in fixture.cases {
            let components = Value::Array(case.fields);
            let form = FormState::new(&components, Operation::Create, Some(&case.values));
            let names = |filter: &dyn Fn(&str) -> bool| -> Vec<String> {
                form.fields
                    .iter()
                    .filter_map(|field| field["name"].as_str())
                    .filter(|name| filter(name))
                    .map(str::to_owned)
                    .collect()
            };
            match case.unsettled {
                Some(unsettled) => assert_eq!(names(&|name| form.unsettled.contains(name)), unsettled, "{}", case.name),
                None => {
                    assert!(form.unsettled.is_empty(), "{}", case.name);
                    let excluded = names(&|name| form.is_hidden(name) || form.is_disabled(name));
                    assert_eq!(Some(excluded), case.excluded, "{}", case.name);
                }
            }
        }
    }

    #[test]
    fn form_errors_are_read_from_the_errors_prop() {
        page(json!({ "errors": { "title": "The title field is required." } })).assert_has_form_errors(["title"]);
        page(json!({ "errors": {} })).assert_has_no_form_errors();
    }

    #[test]
    #[should_panic(expected = "expected the form to have an error on `body`, but it has errors on [\"title\"]")]
    fn a_missing_error_names_the_errors_there_are() {
        page(json!({ "errors": { "title": "Required." } })).assert_has_form_errors(["title", "body"]);
    }

    #[test]
    #[should_panic(expected = "expected the form to have no errors, but it has errors on [\"title\"]")]
    fn an_error_fails_the_assertion_of_none() {
        page(json!({ "errors": { "title": "Required." } })).assert_has_no_form_errors();
    }

    #[test]
    fn record_abilities_come_from_the_list() {
        page(json!({ "can": { "1": ["view", "update"], "2": [] } }))
            .assert_record_allowed(RecordAbility::Update, 1)
            .assert_record_forbidden(RecordAbility::Delete, 1)
            .assert_record_forbidden(RecordAbility::View, 2);
    }

    #[test]
    #[should_panic(
        expected = "expected the user to be forbidden to update the record `1`, but they may [\"view\", \"update\"]"
    )]
    fn an_allowed_ability_is_not_forbidden() {
        page(json!({ "can": { "1": ["view", "update"] } })).assert_record_forbidden(RecordAbility::Update, 1);
    }

    struct Publish;

    impl ActionName for Publish {
        const NAME: &'static str = "publish";
    }

    struct Archive;

    impl ActionName for Archive {
        const NAME: &'static str = "archive";
    }

    #[test]
    fn record_actions_are_found_on_the_list_and_on_the_record_page() {
        page(json!({ "recordActions": { "1": { "publish": { "disabled": true } }, "2": {} } }))
            .assert_record_action_visible::<Publish>(1)
            .assert_record_action_hidden::<Archive>(1)
            .assert_record_action_hidden::<Publish>(2);
        page_of(
            "Halogen/Resources/Edit",
            json!({ "resource": form(json!([])), "record": { "id": 1 }, "actionStates": { "archive": {} } }),
        )
        .assert_record_action_visible::<Archive>(1)
        .assert_record_action_hidden::<Publish>(1);
    }

    #[test]
    #[should_panic(expected = "expected the page of the record `2`, but it's of `1`")]
    fn a_record_page_shows_the_actions_of_its_record_only() {
        page_of(
            "Halogen/Resources/Edit",
            json!({ "resource": form(json!([])), "record": { "id": 1 }, "actionStates": {} }),
        )
        .assert_record_action_hidden::<Publish>(2);
    }

    #[test]
    #[should_panic(expected = "expected the record `1` to show the action `archive`, but it shows [\"publish\"]")]
    fn a_hidden_action_names_the_shown_ones() {
        page(json!({ "recordActions": { "1": { "publish": {} } } })).assert_record_action_visible::<Archive>(1);
    }
}
