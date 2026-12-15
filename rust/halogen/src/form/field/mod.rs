//! [`Field`]: what every form field shares, the column it writes, its label, visibility, expressions
//! and rules, with the closures it keeps for them.

mod macros;

use std::any::{Any, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use laravel::validation::Rule;
use schemars::Schema;
use serde_json::{Map, Value};

pub(crate) use self::macros::{derived, field, trimmed};
use super::defaults::FormDefaults;
use super::expr::{FieldState, any_of, fields_read};
use super::fields::file_upload::Upload;
use super::fields::repeater::Items;
use super::fields::select::{OptionsFrom, SearchOptions};
use super::input::FormValue;
use super::json_schema::{any, nullable};
use super::layouts::hide_within;
use super::rules::FieldRules;
use super::state::StateHook;
use super::text::{Slot, Text};
use super::{FieldAccess, Operation};
use crate::action::form_action::FormActionEntry;
use crate::i18n::Label;
use crate::model_column::{HasUniqueInRule, ModelColumn, label_for};
use crate::resource::{BoxFuture, RecordOptions};
use crate::schema::{Color, ColumnSpan, Derive, DeriveFrom, Expr, FieldBase, Icon, LiveField, Responsive, Visibility};

/// The pages a field can be on.
pub(crate) const OPERATIONS: [Operation; 3] = [Operation::Create, Operation::Edit, Operation::View];

/// What every form field shares: the column it writes, its label, visibility and expressions, and
/// the rules that validate its input. The write path reads it to know which columns a form may write.
#[derive(Debug, Clone)]
pub struct Field {
    name: &'static str,
    label: Option<Label>,
    hidden_on: Vec<Operation>,
    visible_on: Vec<Operation>,
    disabled_on: Vec<Operation>,
    read_only: bool,
    placeholder: Option<Label>,
    helper_text: Option<Text>,
    hint: Option<Text>,
    hint_color: Option<Color>,
    hint_icon: Option<Icon>,
    hint_icon_tooltip: Option<Label>,
    hidden_label: bool,
    inline_label: bool,
    without_required_mark: bool,
    after_label: Vec<Slot>,
    below_content: Vec<Slot>,
    autofocus: bool,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    nullable: bool,
    needs_value: bool,
    default: Option<Value>,
    default_with: Option<UserDefault>,
    fill_on_create: Option<UserDefault>,
    rules: FieldRules,
    password: bool,
    current_password: bool,
    format: Vec<StateFn>,
    dehydrate: Vec<StateFn>,
    hydrated: Vec<TypedStateFn>,
    mutate_dehydrated: Vec<TypedStateFn>,
    trims: bool,
    trim: Option<bool>,
    strip_characters: Vec<String>,
    dehydrated_when_hidden: bool,
    visible_when: Option<Expr>,
    hidden_when: Option<Expr>,
    required_when: Option<Expr>,
    disabled_when: Option<Expr>,
    derive_from: Option<DeriveFrom>,
    visible_for: Option<FieldAbility>,
    editable_for: Option<FieldAbility>,
    options_from: Option<OptionsFrom>,
    search_options: Option<SearchOptions>,
    relationship: Option<RecordOptions>,
    upload: Option<Upload>,
    items: Option<Items>,
    max_items_for_processing: Option<usize>,
    extra_input: bool,
    value_type: Option<&'static str>,
    value_json_schema: Option<fn() -> Schema>,
    unique_where: Option<UniqueWhere>,
    unique_in: Option<UniqueIn>,
    live: Option<LiveField>,
    live_validation: Option<bool>,
    after_state_updated: Option<StateHook>,
    actions: FieldActions,
}

/// Where a field shows an action: beside its hint, or before or after its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionPlace {
    Hint,
    Prefix,
    Suffix,
}

/// The actions a field shows, by place.
#[derive(Debug, Clone, Default)]
struct FieldActions {
    hint: Vec<FormActionEntry>,
    prefix: Vec<FormActionEntry>,
    suffix: Vec<FormActionEntry>,
}

impl Field {
    /// A field for the column `name`, which takes `null` when it is `nullable`.
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            label: None,
            hidden_on: Vec::new(),
            visible_on: Vec::new(),
            disabled_on: Vec::new(),
            read_only: false,
            placeholder: None,
            helper_text: None,
            hint: None,
            hint_color: None,
            hint_icon: None,
            hint_icon_tooltip: None,
            hidden_label: false,
            inline_label: false,
            without_required_mark: false,
            after_label: Vec::new(),
            below_content: Vec::new(),
            autofocus: false,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            nullable,
            needs_value: false,
            default: None,
            default_with: None,
            fill_on_create: None,
            rules: FieldRules::default(),
            password: false,
            current_password: false,
            format: Vec::new(),
            dehydrate: Vec::new(),
            hydrated: Vec::new(),
            mutate_dehydrated: Vec::new(),
            trims: false,
            trim: None,
            strip_characters: Vec::new(),
            dehydrated_when_hidden: false,
            visible_when: None,
            hidden_when: None,
            required_when: None,
            disabled_when: None,
            derive_from: None,
            visible_for: None,
            editable_for: None,
            options_from: None,
            search_options: None,
            relationship: None,
            upload: None,
            items: None,
            max_items_for_processing: None,
            extra_input: false,
            value_type: None,
            value_json_schema: None,
            unique_where: None,
            unique_in: None,
            live: None,
            live_validation: None,
            after_state_updated: None,
            actions: FieldActions::default(),
        }
    }

    /// A field for `column`, which takes `null` when it is `nullable`. A resource's extra input,
    /// which no column of the model holds, is left out of the View page, which shows the record.
    pub(crate) fn of<M, C: ModelColumn<M>>(column: &C, nullable: bool) -> Self {
        let mut field = Self::new(column.name(), nullable);
        field.value_type = Some(type_name::<C::Value>());
        if column.is_extra_input() {
            field.extra_input = true;
            field.hide_on(Operation::View);
        }
        field
    }

    /// The column's name, which is also the input's key.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The label, which defaults to the column's name in sentence case.
    pub fn label(&self) -> String {
        self.label.as_ref().map_or_else(|| label_for(self.name), Label::text)
    }

    /// Whether both the create and the edit page require a value.
    pub fn is_required(&self) -> bool {
        self.is_required_on(Operation::Create) && self.is_required_on(Operation::Edit)
    }

    /// Whether `operation`'s page requires a value: the field says so, or its column takes no empty
    /// value, as a number that isn't an `Option`, and the page writes it without a `default`.
    pub fn is_required_on(&self, operation: Operation) -> bool {
        self.rules.is_required_on(operation)
            || (self.needs_value && self.is_writable_on(operation) && !self.has_default())
    }

    /// Whether the column takes `null`: it is an `Option`.
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }

    /// Whether no two records may have the same value in the column.
    pub fn is_unique(&self) -> bool {
        self.rules.is_unique()
    }

    /// Whether no two items of the repeater or builder that holds the field may have the same value
    /// in it.
    pub fn is_distinct(&self) -> bool {
        self.rules.is_distinct()
    }

    /// Whether the column is unique among the records that a `unique_where` selects, as a partial
    /// or a composite unique index enforces it, rather than a unique index on the column alone.
    pub(crate) fn is_unique_where(&self) -> bool {
        self.unique_where.is_some()
    }

    /// Whether the field's `unique` rule checks a column that `unique_in` names, rather than the
    /// form's own model's column of the field's name.
    pub fn has_unique_in(&self) -> bool {
        self.unique_in.is_some()
    }

    /// The `unique` rule of the column that the field's `unique_in` names, as its `unique_in_where`
    /// changes it, which ignores `record`, the record that the form edits, when it is a record of the
    /// column's model. None for a field without `unique_in`.
    pub fn unique_in_rule(&self, record: Option<&(dyn Any + Send + Sync)>) -> Option<Rule> {
        self.unique_in.as_ref().map(|rule| (rule.0)(record))
    }

    /// Whether the field writes one of the resource's extra inputs rather than a column, which the
    /// form validates and hands to the resource's hooks, and never writes.
    pub fn is_extra_input(&self) -> bool {
        self.extra_input
    }

    /// The column's `unique` rule as the field's `unique_where` changes it, or else `rule` as it is.
    /// `U` is laravel-rust's `Unique` builder, which `#[halogen::resource]` builds for the column.
    pub fn modify_unique<U: 'static>(&self, rule: U) -> U {
        match self
            .unique_where
            .as_ref()
            .and_then(|modify| modify.0.downcast_ref::<ModifyUnique<U>>())
        {
            Some(modify) => modify(rule),
            None => rule,
        }
    }

    /// Whether `operation`'s page leaves the field out, through `hidden_on` or `visible_on`.
    pub fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation) || (!self.visible_on.is_empty() && !self.visible_on.contains(&operation))
    }

    /// Whether `operation`'s page shows the field disabled, through `disabled` or `disabled_on`.
    pub fn is_disabled_on(&self, operation: Operation) -> bool {
        self.disabled_on.contains(&operation)
    }

    /// Whether the field shows its value and writes none.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Whether `operation` may write the field: its page shows it, and neither disabled nor
    /// read-only. A field that the user may not change, or that an expression hides or disables, is
    /// still left out on the request (see [`Form::access`](super::Form::access)).
    pub fn is_writable_on(&self, operation: Operation) -> bool {
        !self.is_hidden_on(operation) && !self.is_disabled_on(operation) && !self.read_only
    }

    /// Whether a create can leave the field out: it is hidden, disabled or read-only on the create
    /// page, an expression can hide or disable it, or a policy method can keep a user from seeing or
    /// changing it.
    pub(crate) fn can_be_left_out(&self) -> bool {
        !self.is_writable_on(Operation::Create)
            || self.visible_when.is_some()
            || self.hidden_when.is_some()
            || self.disabled_when.is_some()
            || self.visible_for.is_some()
            || self.editable_for.is_some()
    }

    /// The value the create page starts with, which a create also writes when the input leaves
    /// the field out.
    pub fn default_value(&self) -> Option<&Value> {
        self.default.as_ref()
    }

    /// Whether a create gives the column a value without the user: a `default`, one per user, or one
    /// that the server fills in.
    pub(crate) fn has_default(&self) -> bool {
        self.default.is_some() || self.default_with.is_some() || self.fill_on_create.is_some()
    }

    /// The value the create page starts with for `user`, when a `default_with` gives one.
    pub(crate) fn default_with(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<Option<Value>> {
        self.default_with.as_ref().map(|default| (default.0)(user)).transpose()
    }

    /// Whether the server alone sets the field, as a
    /// [`Hidden::fill_on_create`](crate::form::Hidden::fill_on_create), which no page shows.
    pub(crate) fn is_filled_on_create(&self) -> bool {
        self.fill_on_create.is_some()
    }

    /// The value that a create by `user` writes whatever the input holds, when the field is a
    /// [`Hidden::fill_on_create`](crate::form::Hidden::fill_on_create).
    pub(crate) fn fill_on_create(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<Option<Value>> {
        self.fill_on_create.as_ref().map(|fill| (fill.0)(user)).transpose()
    }

    /// Whether the field writes `value`. A password is only written when filled, so it keeps the
    /// record's value when its input is blank.
    pub fn is_dehydrated(&self, value: &Value) -> bool {
        !self.password || !is_blank(value)
    }

    /// The JSON Schema 2020-12 of the value that the field takes, which a client that writes without
    /// the panel's pages, such as an MCP client, fills in: its column's (see
    /// [`FormValue::json_schema`]), or an editor's content or a list's items, with what its rules
    /// and options allow, titled by its label, described by its plain helper text, and with its
    /// default.
    pub fn json_schema(&self) -> Schema {
        self.json_schema_for(Operation::Create, &FieldAccess::default())
    }

    /// [`json_schema`](Self::json_schema) on `operation`'s page, for a user with `access` to its
    /// form, which narrows a list's items.
    pub(crate) fn json_schema_for(&self, operation: Operation, access: &FieldAccess) -> Schema {
        let base = match &self.items {
            Some(items) => items.json_schema(self.name, operation, access),
            None => self.value_json_schema.map_or_else(any, |schema| schema()),
        };
        let mut value = self.rules.json_schema(base);
        if self.nullable {
            value = nullable(value);
        }
        value.insert("title".into(), self.label().into());
        let description = self.helper_text.as_ref().and_then(Text::plain_text);
        let attaches = self.upload.as_ref().and_then(Upload::content).is_some();
        let attachments = attaches.then_some("Images can't be attached here: attach them in the panel.");
        let description = [description.as_deref(), attachments]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        if !description.is_empty() {
            value.insert("description".into(), description.join(" ").into());
        }
        if let Some(default) = access.default_of(self.name).or(self.default.as_ref()) {
            value.insert("default".into(), default.clone());
        }
        value
    }

    /// Whether the field uploads files, which a client that writes without the panel's pages can't
    /// send: a [`FileUpload`](crate::form::FileUpload), but not an editor, whose content it can.
    pub fn is_file_upload(&self) -> bool {
        self.upload.as_ref().is_some_and(|upload| upload.content().is_none())
    }

    /// Gives the field the JSON Schema of the value it takes, its column's by default.
    pub(crate) fn set_json_schema(&mut self, json_schema: fn() -> Schema) {
        self.value_json_schema = Some(json_schema);
    }

    /// Whether the field is a password, whose value no page receives.
    pub fn is_password(&self) -> bool {
        self.password
    }

    /// Whether the field takes the acting user's current password, which the form checks against
    /// their hash.
    pub fn is_current_password(&self) -> bool {
        self.current_password
    }

    /// The value the field validates and writes for the input `value`, such as midnight UTC for the
    /// date of a timestamp picked without its time: a text without the characters that its
    /// `strip_characters` lists and, when it trims, without the whitespace at its start and end,
    /// then after its `dehydrate_state` hooks.
    pub fn dehydrate_state(&self, value: Value) -> Value {
        let value = self.clean(value);
        self.dehydrate.iter().fold(value, |value, hook| (hook.0)(value))
    }

    /// Whether the field trims its text: a text field does unless its `without_trim`, or the panel's
    /// [`FormDefaults`](super::FormDefaults), says otherwise, and a password never does.
    pub fn is_trimmed(&self) -> bool {
        self.trims && !self.password && self.trim.unwrap_or_else(|| FormDefaults::current().is_trimmed())
    }

    /// `value`, or each text of a list, without the characters that `strip_characters` lists and,
    /// when the field trims, the whitespace at its start and end. A nullable column's text that
    /// nothing is left of is `null`, as the browser sends an empty one.
    fn clean(&self, value: Value) -> Value {
        let trim = self.is_trimmed();
        if !trim && self.strip_characters.is_empty() {
            return value;
        }
        let clean = |text: String| {
            let text = self
                .strip_characters
                .iter()
                .fold(text, |text, characters| text.replace(characters.as_str(), ""));
            if trim { text.trim().to_owned() } else { text }
        };
        match value {
            Value::String(text) => match clean(text) {
                text if text.is_empty() && self.nullable => Value::Null,
                text => Value::String(text),
            },
            Value::Array(items) => Value::Array(
                items
                    .into_iter()
                    .map(|item| match item {
                        Value::String(text) => Value::String(clean(text)),
                        item => item,
                    })
                    .collect(),
            ),
            value => value,
        }
    }

    /// The value the edit and View pages show for the record's `value`, after its `format_state`
    /// hooks.
    pub fn format_state(&self, value: Value) -> Value {
        self.format.iter().fold(value, |value, hook| (hook.0)(value))
    }

    /// The record's `value` after the field's `after_state_hydrated` hooks, then its `format_state`
    /// ones, as the edit and View pages show it.
    ///
    /// # Errors
    ///
    /// A `500` when a hook can't read the value as its column's.
    pub fn hydrate_state(&self, value: Value) -> laravel::Result<Value> {
        let value = self.hydrated.iter().try_fold(value, |value, hook| (hook.0)(value))?;
        Ok(self.format_state(value))
    }

    /// The value the create page starts with for `user`, from `default_with` or `default`, after
    /// the field's `after_state_hydrated` hooks, when it has any: a value that the hooks leave as it
    /// is needs no entry beside the schema's `default`.
    ///
    /// # Errors
    ///
    /// A `500` when `default_with` or a hook can't give or read the value as its column's.
    pub(crate) fn hydrated_default(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<Option<Value>> {
        let default = match self.default_with(user)? {
            Some(default) => default,
            None if self.hydrated.is_empty() => return Ok(None),
            None => match &self.default {
                Some(default) => default.clone(),
                None => return Ok(None),
            },
        };
        self.hydrated
            .iter()
            .try_fold(default, |value, hook| (hook.0)(value))
            .map(Some)
    }

    /// The valid input `value` after the field's `mutate_dehydrated_state` hooks, as the form writes
    /// it, or as the resource's hooks receive an extra input.
    ///
    /// # Errors
    ///
    /// A `500` when a hook can't read the value as its column's.
    pub fn mutate_dehydrated_state(&self, value: Value) -> laravel::Result<Value> {
        self.mutate_dehydrated
            .iter()
            .try_fold(value, |value, hook| (hook.0)(value))
    }

    /// Whether an expression that hides the field keeps its value: the form submits it, and the
    /// server validates and writes it.
    pub fn is_dehydrated_when_hidden(&self) -> bool {
        self.dehydrated_when_hidden
    }

    /// Whether `user` may see the field, as its `visible_for` decides.
    pub(crate) async fn is_visible_for(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<bool> {
        allows(self.visible_for.as_ref(), user).await
    }

    /// Whether `user` may change the field, as its `editable_for` decides.
    pub(crate) async fn is_editable_by(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<bool> {
        allows(self.editable_for.as_ref(), user).await
    }

    /// The rules that validate the field's input on both pages: `required` first when both require
    /// it, then the ones its modifiers and `rule` added, in order. `unique` is left to the resource,
    /// which builds it for the model's table.
    pub fn rules(&self) -> Vec<Rule> {
        self.rules.rules(self.is_required())
    }

    /// The rules that validate the field's input on `operation`'s page, as [`rules`](Self::rules).
    pub fn rules_on(&self, operation: Operation) -> Vec<Rule> {
        self.rules.rules(self.is_required_on(operation))
    }

    /// The props every built-in field has.
    pub(crate) fn base(&self) -> FieldBase {
        let required = self.is_required();
        let disabled = OPERATIONS.iter().all(|operation| self.is_disabled_on(*operation));
        FieldBase {
            name: self.name.into(),
            label: self.label(),
            required,
            without_required_mark: self.without_required_mark,
            required_on: if required {
                Vec::new()
            } else {
                OPERATIONS
                    .into_iter()
                    .filter(|operation| self.is_required_on(*operation))
                    .collect()
            },
            hidden_on: OPERATIONS
                .into_iter()
                .filter(|operation| self.is_hidden_on(*operation))
                .collect(),
            disabled,
            disabled_on: if disabled { Vec::new() } else { self.disabled_on.clone() },
            dehydrated_when_hidden: self.dehydrated_when_hidden,
            read_only: self.read_only,
            placeholder: self.placeholder.as_ref().map(Label::text),
            helper_text: self.helper_text.as_ref().and_then(Text::plain_text),
            helper_text_html: self.helper_text.as_ref().and_then(Text::html),
            hint: self.hint.as_ref().and_then(Text::plain_text),
            hint_html: self.hint.as_ref().and_then(Text::html),
            hint_color: self.hint_color,
            hint_icon: self.hint_icon,
            hint_icon_tooltip: self.hint_icon_tooltip.as_ref().map(Label::text),
            hidden_label: self.hidden_label,
            inline_label: self.inline_label,
            after_label: self.after_label.iter().map(Slot::to_schema).collect(),
            below_content: self.below_content.iter().map(Slot::to_schema).collect(),
            autofocus: self.autofocus,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            default: self.default.clone(),
            visible_when: self.visible_when.clone(),
            hidden_when: self.hidden_when.clone(),
            required_when: self.required_when.clone(),
            disabled_when: self.disabled_when.clone(),
            derive_from: self.derive_from.clone(),
            visible_to: self.visible_for.is_some(),
            // Only a hook makes a request worth sending.
            live: self
                .after_state_updated
                .as_ref()
                .map(|_| self.live.unwrap_or(super::live::ON_CHANGE)),
            live_validation: self.has_live_validation(),
            hint_actions: self.actions.hint.iter().map(FormActionEntry::to_schema).collect(),
            prefix_actions: self.actions.prefix.iter().map(FormActionEntry::to_schema).collect(),
            suffix_actions: self.actions.suffix.iter().map(FormActionEntry::to_schema).collect(),
        }
    }

    /// Whether the field has any expression, which the server then evaluates on the input.
    pub(crate) fn has_expressions(&self) -> bool {
        self.visible_when.is_some()
            || self.hidden_when.is_some()
            || self.disabled_when.is_some()
            || self.required_when.is_some()
    }

    /// The fields whose values the expressions that can hide or disable this field read.
    pub(crate) fn excluded_by(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for expr in [&self.visible_when, &self.hidden_when, &self.disabled_when]
            .into_iter()
            .flatten()
        {
            fields_read(expr, &mut names);
        }
        names
    }

    /// What the field's expressions make of it over the form's `values`.
    pub(crate) fn state(&self, values: &Map<String, Value>) -> FieldState {
        let holds = |expr: &Option<Expr>| expr.as_ref().map(|expr| expr.evaluate(values));
        FieldState {
            hidden: holds(&self.visible_when) == Some(false) || holds(&self.hidden_when) == Some(true),
            required: holds(&self.required_when) == Some(true),
            disabled: holds(&self.disabled_when) == Some(true),
        }
    }

    /// The rules, for the client hints of a field's schema.
    pub(crate) fn field_rules(&self) -> &FieldRules {
        &self.rules
    }

    pub(crate) fn rules_mut(&mut self) -> &mut FieldRules {
        &mut self.rules
    }

    pub(crate) fn set_label(&mut self, label: Label) {
        self.label = Some(label);
    }

    pub(crate) fn hide_on(&mut self, operation: Operation) {
        push_once(&mut self.hidden_on, operation);
    }

    pub(crate) fn show_on(&mut self, operation: Operation) {
        push_once(&mut self.visible_on, operation);
    }

    pub(crate) fn disable_on(&mut self, operation: Operation) {
        push_once(&mut self.disabled_on, operation);
    }

    pub(crate) fn disable(&mut self) {
        for operation in OPERATIONS {
            self.disable_on(operation);
        }
    }

    pub(crate) fn set_read_only(&mut self) {
        self.read_only = true;
    }

    pub(crate) fn set_placeholder(&mut self, placeholder: Label) {
        self.placeholder = Some(placeholder);
    }

    pub(crate) fn set_helper_text(&mut self, helper_text: Text) {
        self.helper_text = Some(helper_text);
    }

    pub(crate) fn set_hint(&mut self, hint: Text) {
        self.hint = Some(hint);
    }

    pub(crate) fn set_hint_color(&mut self, color: Color) {
        self.hint_color = Some(color);
    }

    pub(crate) fn set_hint_icon(&mut self, icon: Icon) {
        self.hint_icon = Some(icon);
    }

    pub(crate) fn set_hint_icon_tooltip(&mut self, tooltip: Label) {
        self.hint_icon_tooltip = Some(tooltip);
    }

    pub(crate) fn hide_label(&mut self) {
        self.hidden_label = true;
    }

    pub(crate) fn set_inline_label(&mut self) {
        self.inline_label = true;
    }

    pub(crate) fn hide_required_mark(&mut self) {
        self.without_required_mark = true;
    }

    #[track_caller]
    pub(crate) fn add_after_label(&mut self, slot: Slot) {
        assert!(
            !slot.is_character_count(),
            "a character count shows under the input: give it to `below_content`"
        );
        self.after_label.push(slot);
    }

    pub(crate) fn add_below_content(&mut self, slot: Slot) {
        self.below_content.push(slot);
    }

    pub(crate) fn set_live_validation(&mut self, live: bool) {
        self.live_validation = Some(live);
    }

    /// Whether the server validates the field as the user leaves it: as its `live_validation` or
    /// `without_live_validation` says, or else as the panel's
    /// [`FormDefaults`](super::FormDefaults) do.
    pub fn has_live_validation(&self) -> bool {
        self.live_validation
            .unwrap_or_else(|| FormDefaults::current().has_live_validation())
    }

    pub(crate) fn set_autofocus(&mut self) {
        self.autofocus = true;
    }

    pub(crate) fn set_column_span(&mut self, span: Responsive<ColumnSpan>) {
        self.column_span = span;
    }

    pub(crate) fn set_column_start(&mut self, start: Responsive<u8>) {
        self.column_start = start;
    }

    pub(crate) fn set_column_order(&mut self, order: Responsive<i16>) {
        self.column_order = order;
    }

    pub(crate) fn set_default(&mut self, value: Value) {
        self.default = Some(value);
    }

    /// Starts the create page with the value that `default` gives the user who opens it, as `value`
    /// turns it into the field's JSON, or `None` when it isn't one that the column takes.
    pub(crate) fn set_default_with<U: Send + Sync + 'static, O>(
        &mut self,
        default: impl Fn(&U) -> O + Send + Sync + 'static,
        value: impl Fn(O) -> Option<Value> + Send + Sync + 'static,
    ) {
        self.default_with = Some(UserDefault::new(self.name, default, value));
    }

    pub(crate) fn set_fill_on_create(&mut self, fill: UserDefault) {
        self.fill_on_create = Some(fill);
    }

    /// Marks the column as one that an empty input can't write, which the field then requires.
    pub(crate) fn set_needs_value(&mut self) {
        self.needs_value = true;
    }

    pub(crate) fn set_password(&mut self) {
        self.password = true;
    }

    pub(crate) fn set_current_password(&mut self) {
        self.current_password = true;
    }

    pub(crate) fn add_format(&mut self, format: impl Fn(Value) -> Value + Send + Sync + 'static) {
        self.format.push(StateFn(Arc::new(format)));
    }

    pub(crate) fn add_dehydrate(&mut self, dehydrate: impl Fn(Value) -> Value + Send + Sync + 'static) {
        self.dehydrate.push(StateFn(Arc::new(dehydrate)));
    }

    /// Makes the field a text field, which trims its text unless told otherwise.
    pub(crate) fn set_trims(&mut self) {
        self.trims = true;
    }

    pub(crate) fn set_trim(&mut self, trim: bool) {
        self.trim = Some(trim);
    }

    pub(crate) fn add_strip_characters(&mut self, characters: impl IntoIterator<Item = String>) {
        self.strip_characters
            .extend(characters.into_iter().filter(|characters| !characters.is_empty()));
    }

    pub(crate) fn set_dehydrated_when_hidden(&mut self) {
        self.dehydrated_when_hidden = true;
    }

    #[track_caller]
    pub(crate) fn add_after_state_hydrated<T: FormValue<Input = T>>(
        &mut self,
        hook: impl Fn(T) -> T + Send + Sync + 'static,
    ) {
        let hook = self.typed_hook("after_state_hydrated", hook);
        self.hydrated.push(hook);
    }

    #[track_caller]
    pub(crate) fn add_mutate_dehydrated_state<T: FormValue<Input = T>>(
        &mut self,
        hook: impl Fn(T) -> T + Send + Sync + 'static,
    ) {
        let hook = self.typed_hook("mutate_dehydrated_state", hook);
        self.mutate_dehydrated.push(hook);
    }

    /// `hook` on the field's JSON value, which it reads and writes as its column's type `T`.
    ///
    /// # Panics
    ///
    /// When `T` isn't the type of the field's column, so that the panel fails to boot.
    #[track_caller]
    fn typed_hook<T: FormValue<Input = T>>(
        &self,
        kind: &'static str,
        hook: impl Fn(T) -> T + Send + Sync + 'static,
    ) -> TypedStateFn {
        let name = self.name;
        if let Some(column) = self.value_type.filter(|column| *column != type_name::<T>()) {
            panic!(
                "the `{name}` field's `{kind}` takes a `{}`, not its column's `{column}`",
                type_name::<T>()
            );
        }
        TypedStateFn(Arc::new(move |value| {
            let value = T::decode(value).ok_or_else(|| {
                laravel::abort_with(500, format!("the `{name}` field's `{kind}` can't read its value"))
            })?;
            Ok(T::encode(hook(value)))
        }))
    }

    pub(crate) fn set_visible_when(&mut self, expr: Expr) {
        self.visible_when = Some(expr);
    }

    pub(crate) fn set_hidden_when(&mut self, expr: Expr) {
        self.hidden_when = Some(expr);
    }

    pub(crate) fn set_required_when(&mut self, expr: Expr) {
        self.required_when = Some(expr);
    }

    /// Requires the field while `expr` holds too, besides while its `required_when` does.
    pub(crate) fn add_required_when(&mut self, expr: Expr) {
        self.required_when = Some(any_of(self.required_when.take().into_iter().chain([expr])));
    }

    pub(crate) fn set_unique_in<N, C>(
        &mut self,
        column: C,
        modify: impl Fn(C::Unique) -> C::Unique + Send + Sync + 'static,
    ) where
        C: HasUniqueInRule<N> + Send + Sync + 'static,
    {
        self.unique_in = Some(UniqueIn(Arc::new(move |record| {
            modify(column.unique_in_rule(record)).into()
        })));
    }

    pub(crate) fn set_unique_where<U: 'static>(&mut self, modify: impl Fn(U) -> U + Send + Sync + 'static) {
        let modify: ModifyUnique<U> = Box::new(modify);
        self.unique_where = Some(UniqueWhere(Arc::new(modify)));
    }

    /// Hides the field wherever `layout` hides the layout that holds it: on its pages, while its
    /// `visible_when` doesn't hold, and while its `hidden_when` does.
    pub(crate) fn hide_with(&mut self, layout: &Visibility) {
        hide_within(
            &mut self.hidden_on,
            &mut self.visible_when,
            &mut self.hidden_when,
            layout,
        );
    }

    pub(crate) fn set_disabled_when(&mut self, expr: Expr) {
        self.disabled_when = Some(expr);
    }

    #[track_caller]
    pub(crate) fn set_derive_from(&mut self, field: &'static str, using: Derive) {
        assert!(
            !matches!(using, Derive::Template(_)),
            "the `{}` field derives from a template with `derive_from_template`, which names its columns",
            self.name
        );
        self.derive_from = Some(DeriveFrom {
            field: field.into(),
            using,
        });
    }

    /// Derives the field from `template`, whose `{}` take the values of the fields `fields` in order.
    ///
    /// # Panics
    ///
    /// When the template's `{}` don't match `fields` one for one, or it holds a lone brace.
    #[track_caller]
    pub(crate) fn set_derive_template(&mut self, fields: Vec<&'static str>, template: &str) {
        let name = self.name;
        let mut names = fields.iter();
        let mut filled = String::new();
        let mut characters = template.chars().peekable();
        while let Some(character) = characters.next() {
            match (character, characters.peek()) {
                ('{', Some('{')) | ('}', Some('}')) => {
                    characters.next();
                    filled.extend([character, character]);
                }
                ('{', Some('}')) => {
                    characters.next();
                    let field = names
                        .next()
                        .unwrap_or_else(|| panic!("the template of the `{name}` field has more `{{}}` than columns"));
                    filled.extend(['{', '}']);
                    filled.insert_str(filled.len() - 1, field);
                }
                ('{' | '}', _) => {
                    panic!(
                        "the template of the `{name}` field writes a lone `{character}`, which `{{{{` or `}}}}` writes"
                    )
                }
                _ => filled.push(character),
            }
        }
        assert!(
            names.next().is_none() && !fields.is_empty(),
            "the template of the `{name}` field takes a `{{}}` for each of its columns"
        );
        self.derive_from = Some(DeriveFrom {
            field: fields[0].into(),
            using: Derive::Template(filled),
        });
    }

    pub(crate) fn set_visible_to(&mut self, ability: FieldAbility) {
        self.visible_for = Some(ability);
    }

    pub(crate) fn set_editable_by(&mut self, ability: FieldAbility) {
        self.editable_for = Some(ability);
    }

    /// The options of a select that depend on another field's value.
    pub(crate) fn options_from(&self) -> Option<&OptionsFrom> {
        self.options_from.as_ref()
    }

    pub(crate) fn set_options_from(&mut self, options: OptionsFrom) {
        self.options_from = Some(options);
    }

    /// The options of a select that the server finds as the user types.
    pub(crate) fn search_options(&self) -> Option<&SearchOptions> {
        self.search_options.as_ref()
    }

    pub(crate) fn search_options_mut(&mut self) -> &mut Option<SearchOptions> {
        &mut self.search_options
    }

    /// The records of a related model that a relationship field offers.
    pub fn relationship(&self) -> Option<&RecordOptions> {
        self.relationship.as_ref()
    }

    pub(crate) fn relationship_mut(&mut self) -> Option<&mut RecordOptions> {
        self.relationship.as_mut()
    }

    pub(crate) fn set_relationship(&mut self, options: RecordOptions) {
        self.relationship = Some(options);
    }

    /// What a file field uploads and where it stores the files.
    pub(crate) fn upload(&self) -> Option<&Upload> {
        self.upload.as_ref()
    }

    pub(crate) fn upload_mut(&mut self) -> Option<&mut Upload> {
        self.upload.as_mut()
    }

    pub(crate) fn set_upload(&mut self, upload: Upload) {
        self.upload = Some(upload);
    }

    pub(crate) fn take_upload(&mut self) -> Option<Upload> {
        self.upload.take()
    }

    /// The items of a list of items, such as a repeater's, that each fill a form of their own.
    pub(crate) fn items(&self) -> Option<&Items> {
        self.items.as_ref()
    }

    pub(crate) fn set_items(&mut self, items: Items) {
        self.items = Some(items);
    }

    /// How many values a list input, such as a multiple select's, holds at most before anything
    /// reads them (see [`Form::check_lists_for_processing`](crate::form::Form)).
    pub(crate) fn max_items_for_processing(&self) -> Option<usize> {
        self.max_items_for_processing
    }

    pub(crate) fn set_max_items_for_processing(&mut self, items: Option<usize>) {
        self.max_items_for_processing = items;
    }

    /// The field's `after_state_updated`, which its changes run on the server.
    pub(crate) fn state_hook(&self) -> Option<&StateHook> {
        self.after_state_updated.as_ref()
    }

    pub(crate) fn set_live(&mut self, live: LiveField) {
        self.live = Some(live);
    }

    /// The actions the field shows, wherever it shows them.
    pub(crate) fn actions(&self) -> impl Iterator<Item = &FormActionEntry> {
        let actions = &self.actions;
        actions.hint.iter().chain(&actions.prefix).chain(&actions.suffix)
    }

    /// Shows `action` at `place`.
    pub(crate) fn add_action(&mut self, place: ActionPlace, action: FormActionEntry) {
        match place {
            ActionPlace::Hint => self.actions.hint.push(action),
            ActionPlace::Prefix => self.actions.prefix.push(action),
            ActionPlace::Suffix => self.actions.suffix.push(action),
        }
    }

    pub(crate) fn set_after_state_updated(&mut self, hook: StateHook) {
        self.after_state_updated = Some(hook);
    }

    /// Whether a policy method decides who may see or change the field.
    pub(crate) fn has_policy(&self) -> bool {
        self.visible_for.is_some() || self.editable_for.is_some()
    }
}

fn push_once(operations: &mut Vec<Operation>, operation: Operation) {
    if !operations.contains(&operation) {
        operations.push(operation);
    }
}

/// `null`, a string of only whitespace, or an empty list, as Laravel's `blank()` sees it.
fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

/// The closure of `unique_where`, a [`ModifyUnique`] over laravel-rust's `Unique` builder, which
/// `#[halogen::resource]` builds for the column and [`Field::modify_unique`] passes through it.
#[derive(Clone)]
struct UniqueWhere(Arc<dyn Any + Send + Sync>);

type ModifyUnique<U> = Box<dyn Fn(U) -> U + Send + Sync>;

impl fmt::Debug for UniqueWhere {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UniqueWhere")
    }
}

/// The rule of `unique_in`, for the record that the form edits, if any.
#[derive(Clone)]
struct UniqueIn(Arc<UniqueInRule>);

type UniqueInRule = dyn Fn(Option<&(dyn Any + Send + Sync)>) -> Rule + Send + Sync;

impl fmt::Debug for UniqueIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UniqueIn")
    }
}

/// A column's value as the JSON that a rule compares the input with.
#[track_caller]
pub(crate) fn rule_value(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value)
        .unwrap_or_else(|error| panic!("a rule can't compare with a value that isn't JSON: {error}"))
}

/// A hook on a field's JSON value, from `format_state` or `dehydrate_state`.
#[derive(Clone)]
struct StateFn(Arc<dyn Fn(Value) -> Value + Send + Sync>);

impl fmt::Debug for StateFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StateFn")
    }
}

/// A hook on a field's value as its column's type, from `after_state_hydrated` or
/// `mutate_dehydrated_state`.
#[derive(Clone)]
struct TypedStateFn(Arc<dyn Fn(Value) -> laravel::Result<Value> + Send + Sync>);

impl fmt::Debug for TypedStateFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TypedStateFn")
    }
}

type DefaultFn = dyn Fn(&(dyn Any + Send + Sync)) -> laravel::Result<Value> + Send + Sync;

/// A field's default that depends on the user who opens the create page, from a field's
/// `default_with`. Like a [`FieldAbility`], it is boxed over any user: a user of another type than
/// the one it takes is a server error.
#[derive(Clone)]
pub(crate) struct UserDefault(Arc<DefaultFn>);

impl UserDefault {
    /// The default that `default` gives for a user of type `U`, as `value` turns it into the field's
    /// JSON value, or `None` when it isn't one the field takes.
    pub(crate) fn new<U: Send + Sync + 'static, O>(
        name: &'static str,
        default: impl Fn(&U) -> O + Send + Sync + 'static,
        value: impl Fn(O) -> Option<Value> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(move |user| {
            let user = user.downcast_ref::<U>().ok_or_else(|| {
                laravel::abort_with(
                    500,
                    format!(
                        "the `{name}` field's default takes a `{}`, not the panel's user",
                        type_name::<U>()
                    ),
                )
            })?;
            value(default(user)).ok_or_else(|| {
                laravel::abort_with(500, format!("the `{name}` field's default isn't a value of its column"))
            })
        }))
    }
}

impl fmt::Debug for UserDefault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserDefault")
    }
}

type CheckFn = dyn for<'a> Fn(Option<&'a (dyn Any + Send + Sync)>) -> BoxFuture<'a, Access> + Send + Sync;

/// A `#[policy]` method without a record, such as `PostPolicy::publish`, that decides whether a
/// user may see or change a field. A form doesn't name the panel's user type, so the method is
/// boxed over any user: a user of another type than the one it checks is a server error. A guest,
/// `None`, is checked as the method takes one: denied by a method that takes `&User`.
#[derive(Clone)]
pub(crate) struct FieldAbility(Arc<CheckFn>);

impl FieldAbility {
    pub(crate) fn new<U, A, Mk>(ability: A) -> Self
    where
        U: Send + Sync + 'static,
        A: Ability<U, (), Mk> + 'static,
    {
        Self(Arc::new(move |user| {
            Box::pin(async move {
                let Some(user) = user else {
                    return ability.check(None, ()).await;
                };
                let Some(user) = user.downcast_ref::<U>() else {
                    return Err(laravel::abort_with(
                        500,
                        format!(
                            "a field's policy method checks a `{}`, not the panel's user",
                            type_name::<U>()
                        ),
                    ));
                };
                ability.check(Some(user), ()).await
            })
        }))
    }

    /// Whether the ability allows `user`, or a guest when `user` is `None`.
    pub(crate) async fn allows(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        Ok((self.0)(user).await?.allowed())
    }
}

/// An ability equals itself alone, and not another made of the same policy method, so that a page
/// tells apart the layouts that it hides.
impl PartialEq for FieldAbility {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for FieldAbility {}

impl fmt::Debug for FieldAbility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FieldAbility")
    }
}

/// Whether `ability` allows `user`, or there is none.
async fn allows(ability: Option<&FieldAbility>, user: &(dyn Any + Send + Sync)) -> laravel::Result<bool> {
    match ability {
        Some(ability) => ability.allows(Some(user)).await,
        None => Ok(true),
    }
}
