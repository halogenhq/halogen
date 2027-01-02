mod macros;

use std::any::{Any, TypeId, type_name};
use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use laravel::validation::Rule;
use schemars::Schema;
use serde_json::{Map, Value};

pub(crate) use self::macros::{derived, field, trimmed};
use super::defaults::FormDefaults;
use super::expr::{FieldState, any_of, fields_read};
use super::fields::file_upload::{FileRules, Upload};
use super::fields::morph_to_select::MorphOptions;
use super::fields::repeater::Items;
use super::fields::select::{OptionsFrom, SearchOptions};
use super::input::FormValue;
use super::json_schema::{any, nullable};
use super::layouts::hide_within;
use super::passwords::is_write_only_within;
use super::related::Offer;
use super::rules::{FieldRules, SchemaError};
use super::state::StateHook;
use super::text::{Slot, Text};
use super::{FieldAccess, Lock, Operation, format_items};
use crate::action::form_action::FormActionEntry;
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::Decides;
use crate::i18n::Label;
use crate::model_column::{HasUniqueInRule, ModelColumn};
use crate::model_type::ModelType;
use crate::resource::engine::related_values::RelatedValue;
use crate::resource::{BoxFuture, RecordOptions};
use crate::schema::{Color, ColumnSpan, Derive, DeriveFrom, Expr, FieldBase, Icon, LiveField, Responsive, Visibility};
use crate::site::Site;

pub(crate) const OPERATIONS: [Operation; 3] = [Operation::Create, Operation::Edit, Operation::View];

// A plugin's related value, which the field keeps in rows of its own.
#[derive(Clone)]
struct Related(Arc<dyn RelatedValue>);

impl fmt::Debug for Related {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Related").field(&self.0.name()).finish()
    }
}

/// The values that a belongs-to-many select writes into the join row of each record that it links, a relation's
/// `JoinValues`, which the relation's sync downcasts.
#[derive(Clone)]
pub(crate) struct PivotData {
    pub(crate) row: &'static str,
    pub(crate) values: Arc<dyn std::any::Any + Send + Sync>,
}

impl fmt::Debug for PivotData {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("PivotData").field(&self.row).finish()
    }
}

/// What every form field shares: the column it writes, its label, visibility and expressions, and
/// the rules that validate its input. The write path reads it to know which columns a form may write.
#[derive(Debug, Clone)]
pub struct Field {
    name: &'static str,
    site: Site,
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
    // Whether no page shows it, as a `Hidden`.
    unseen: bool,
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
    // What the page shows the field at without a value, where that isn't a blank one: a slider's lowest.
    lowest: Option<Value>,
    needs_value: bool,
    needs_choice: bool,
    default: Option<Value>,
    default_with: Option<UserDefault>,
    fill_on_create: Option<UserFill>,
    rules: FieldRules,
    password: bool,
    holds_secret: bool,
    current_password: bool,
    format: Vec<StateFn>,
    dehydrate: Vec<StateFn>,
    hydrated: Vec<TypedStateFn>,
    mutate_dehydrated: Vec<TypedStateFn>,
    trims: bool,
    trim: Option<bool>,
    strip_characters: Vec<String>,
    normalize: Option<TextFn>,
    dehydrated_when_hidden: bool,
    visible_when: Option<Expr>,
    hidden_when: Option<Expr>,
    required_when: Option<Expr>,
    derive_from: Option<DeriveFrom>,
    visible_for: Option<FieldAbility>,
    // Its own, with those of the layouts around it.
    lock: Lock,
    options_from: Option<OptionsFrom>,
    search_options: Option<SearchOptions>,
    icons: Option<Vec<Icon>>,
    relationship: Option<RecordOptions>,
    morph: Option<MorphOptions>,
    upload: Option<Upload>,
    items: Option<Items>,
    max_items_for_processing: Option<usize>,
    extra_input: bool,
    join_row: bool,
    pivot_data: Option<PivotData>,
    value_type: Option<&'static str>,
    value_json_schema: Option<fn() -> Schema>,
    value_description: Option<&'static str>,
    related: Option<Related>,
    related_uploads: Option<FileRules>,
    unique_where: Option<UniqueWhere>,
    unique_in: Option<UniqueIn>,
    live: Option<LiveField>,
    live_validation: Option<bool>,
    after_state_updated: Option<StateHook>,
    actions: FieldActions,
    translatable: bool,
    locale_map: bool,
    required_locales: Vec<String>,
    option_problem: Option<SchemaError>,
    disabled_options: Option<DisabledOptions>,
    props_with: Option<PropsWith>,
    tags: Option<SuggestedTags>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionPlace {
    Hint,
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, Default)]
struct FieldActions {
    hint: Vec<FormActionEntry>,
    prefix: Vec<FormActionEntry>,
    suffix: Vec<FormActionEntry>,
}

impl Field {
    #[track_caller]
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            site: Site::here(),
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
            unseen: false,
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
            lowest: None,
            needs_value: false,
            needs_choice: false,
            default: None,
            default_with: None,
            fill_on_create: None,
            rules: FieldRules::default(),
            password: false,
            holds_secret: false,
            current_password: false,
            format: Vec::new(),
            dehydrate: Vec::new(),
            hydrated: Vec::new(),
            mutate_dehydrated: Vec::new(),
            trims: false,
            trim: None,
            strip_characters: Vec::new(),
            normalize: None,
            dehydrated_when_hidden: false,
            visible_when: None,
            hidden_when: None,
            required_when: None,
            derive_from: None,
            visible_for: None,
            lock: Lock::default(),
            options_from: None,
            search_options: None,
            icons: None,
            relationship: None,
            morph: None,
            upload: None,
            items: None,
            max_items_for_processing: None,
            extra_input: false,
            join_row: false,
            pivot_data: None,
            value_type: None,
            value_json_schema: None,
            value_description: None,
            related: None,
            related_uploads: None,
            unique_where: None,
            unique_in: None,
            live: None,
            live_validation: None,
            after_state_updated: None,
            actions: FieldActions::default(),
            translatable: false,
            locale_map: false,
            required_locales: Vec::new(),
            option_problem: None,
            disabled_options: None,
            props_with: None,
            tags: None,
        }
    }

    #[track_caller]
    pub(crate) fn of<M, C: ModelColumn<M>>(column: &C, nullable: bool) -> Self {
        let mut field = Self::new(column.name(), nullable);
        field.value_type = Some(type_name::<C::Value>());
        if column.is_extra_input() {
            field.extra_input = true;
            field.hide_on(Operation::View);
        }
        field
    }

    pub(crate) fn site(&self) -> Site {
        self.site
    }

    /// The column's name, which is also the input's key.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The label, which defaults to what the panel's catalog calls the column, or else its name in sentence case.
    pub fn label(&self) -> String {
        self.label_spec().text()
    }

    pub(crate) fn label_spec(&self) -> Label {
        self.label.clone().unwrap_or_else(|| Label::attribute(self.name))
    }

    /// Whether both the create and the edit page require a value.
    pub fn is_required(&self) -> bool {
        self.is_required_on(Operation::Create) && self.is_required_on(Operation::Edit)
    }

    /// Whether `operation`'s page requires a value: the field says so, or its column takes no empty
    /// value, as a number that isn't an `Option`, and the page writes it without a `default`.
    pub(crate) fn is_required_on(&self, operation: Operation) -> bool {
        self.rules.is_required_on(operation)
            || (self.needs_value && self.is_writable_on(operation) && !self.has_default())
    }

    // Marked, too, is a choice that the page can't save empty, such as a select's of a column that isn't an `Option`. A
    // create that leaves it out keeps the model's default, so only an empty one fails.
    fn is_marked_required_on(&self, operation: Operation) -> bool {
        let needs_choice = self.needs_choice && !self.rules.offers_empty_text();
        self.is_required_on(operation) || (needs_choice && self.is_writable_on(operation) && !self.has_default())
    }

    /// Whether `value` is the empty value that the column doesn't take.
    pub(crate) fn lacks(&self, value: Option<&Value>) -> bool {
        (self.needs_value || self.needs_choice) && value.is_some_and(Value::is_null)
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
    pub(crate) fn is_distinct(&self) -> bool {
        self.rules.is_distinct()
    }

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
    pub(crate) fn unique_in_rule(&self, record: Option<&(dyn Any + Send + Sync)>) -> Option<Rule> {
        self.unique_in.as_ref().map(|rule| (rule.0)(record))
    }

    /// Whether the field writes one of the resource's extra inputs rather than a column, which the
    /// form validates and hands to the resource's hooks, and never writes.
    pub fn is_extra_input(&self) -> bool {
        self.extra_input
    }

    /// Whether the field holds a relation manager's join row, which no column of the related model
    /// holds.
    pub fn is_join_row(&self) -> bool {
        self.join_row
    }

    pub(crate) fn mark_join_row(&mut self) {
        self.join_row = true;
    }

    /// What a belongs-to-many select writes into the join rows that it links.
    pub(crate) fn pivot_data(&self) -> Option<&PivotData> {
        self.pivot_data.as_ref()
    }

    pub(crate) fn set_pivot_data(&mut self, values: PivotData) {
        self.pivot_data = Some(values);
    }

    /// Whether the field keeps a value for each of the panel's content locales, in a JSON column
    /// that maps each locale to its value.
    pub fn is_translatable(&self) -> bool {
        self.translatable
    }

    pub(crate) fn writes_locale_map(&self) -> bool {
        self.locale_map
    }

    pub(crate) fn required_locales(&self) -> &[String] {
        &self.required_locales
    }

    // The locales that a required translatable field needs a value in: those it names, or else the panel's first.
    pub(crate) fn locales_required(&self) -> Vec<String> {
        self.locales_required_after(super::translatable::first())
    }

    pub(crate) fn locales_required_after(&self, first: Option<String>) -> Vec<String> {
        if self.required_locales.is_empty() {
            first.into_iter().collect()
        } else {
            self.required_locales.clone()
        }
    }

    pub(crate) fn set_translatable(&mut self) {
        self.translatable = true;
    }

    pub(crate) fn set_locale_map(&mut self) {
        self.locale_map = true;
    }

    pub(crate) fn set_required_locales(&mut self, locales: Vec<String>) {
        self.required_locales = locales;
    }

    /// The column's `unique` rule as the field's `unique_where` changes it, or else `rule` as it is.
    /// `U` is laravel-rust's `Unique` builder, which `#[halogen::resource]` builds for the column.
    pub(crate) fn modify_unique<U: 'static>(&self, rule: U) -> U {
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
    pub(crate) fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation) || (!self.visible_on.is_empty() && !self.visible_on.contains(&operation))
    }

    pub(crate) fn set_unseen(&mut self) {
        self.unseen = true;
    }

    /// Whether `operation`'s page shows the field, to those that no rule hides it from.
    pub(crate) fn is_shown_on(&self, operation: Operation) -> bool {
        !self.unseen && !self.is_hidden_on(operation)
    }

    /// Whether a rule hides the field from some users, or by the form's values.
    pub(crate) fn is_conditional(&self) -> bool {
        self.visible_for.is_some() || self.visible_when.is_some() || self.hidden_when.is_some()
    }

    /// Whether its value is a value of the column itself that a page shows as words: no file, password, secret,
    /// list of items or related record.
    pub(crate) fn is_text(&self) -> bool {
        let is_file = self.upload.as_ref().is_some_and(|upload| upload.content().is_none());
        let is_related = self.relationship.is_some() || self.morph.is_some() || self.related.is_some();
        !is_file
            && !is_related
            && self.items.is_none()
            && !self.password
            && !self.current_password
            && !self.holds_secret
    }

    /// Whether `operation`'s page shows the field disabled, through `disabled` or `disabled_on`.
    pub(crate) fn is_disabled_on(&self, operation: Operation) -> bool {
        self.disabled_on.contains(&operation)
    }

    /// Whether the field shows its value and writes none.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Whether `operation` may write the field: its page shows it, and neither disabled nor
    /// read-only. A field that the user may not change, or that an expression hides or disables, is
    /// still left out on the request (see [`FieldAccess`](super::FieldAccess)).
    pub(crate) fn is_writable_on(&self, operation: Operation) -> bool {
        !self.is_hidden_on(operation) && !self.is_disabled_on(operation) && !self.read_only
    }

    pub(crate) fn can_be_left_out(&self) -> bool {
        !self.is_writable_on(Operation::Create)
            || self.visible_when.is_some()
            || self.hidden_when.is_some()
            || self.lock.disabled_when.is_some()
            || self.visible_for.is_some()
            || !self.lock.editable_for.is_empty()
    }

    /// The value the create page starts with, which a create also writes when the input leaves
    /// the field out.
    pub fn default_value(&self) -> Option<&Value> {
        self.default.as_ref()
    }

    pub(crate) fn has_default(&self) -> bool {
        self.default.is_some() || self.default_with.is_some() || self.fill_on_create.is_some()
    }

    pub(crate) fn is_filled_on_create(&self) -> bool {
        self.fill_on_create.is_some()
    }

    pub(crate) fn fill_on_create(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<Option<Value>> {
        self.fill_on_create.as_ref().map(|fill| (fill.0)(user)).transpose()
    }

    /// Whether the field writes `value`. A password is only written when filled, so it keeps the
    /// record's value when its input is blank.
    pub(crate) fn is_dehydrated(&self, value: &Value) -> bool {
        // A layout whose related record is `null`, as in the edit page's record without one, writes none.
        let names_no_record = self.edits_related_record() && value.is_null();
        (!self.password || !is_blank(value)) && !names_no_record
    }

    /// Whether `value` is what the page shows the field with when it has no value.
    pub(crate) fn is_empty_on_page(&self, value: &Value) -> bool {
        match value {
            Value::Bool(value) => !value,
            Value::Array(items) if items.is_empty() => true,
            Value::Object(values) if values.values().all(is_blank) => true,
            value => is_blank(value) || self.lowest.as_ref() == Some(value),
        }
    }

    pub(crate) fn set_lowest(&mut self, value: Value) {
        self.lowest = Some(value);
    }

    /// The JSON Schema 2020-12 of the value that the field takes, which a client that writes without
    /// the panel's pages, such as an MCP client, fills in: its column's (see
    /// [`FormValue::json_schema`]), or an editor's content or a list's items, with what its rules
    /// and options allow, titled by its label, described by its plain helper text, and with its
    /// default.
    pub fn json_schema(&self) -> Schema {
        self.json_schema_for(Operation::Create, &FieldAccess::default())
    }

    pub(crate) fn json_schema_for(&self, operation: Operation, access: &FieldAccess) -> Schema {
        let base = match &self.items {
            Some(items) => items.json_schema(self.name, operation, access),
            None => self.value_json_schema.map_or_else(any, |schema| schema()),
        };
        let disabled = access.disabled_options_of(self.name).unwrap_or_default();
        let mut value = self.rules.json_schema(base, disabled);
        if self.translatable {
            value = self.locales_json_schema(value, operation);
        } else if self.nullable {
            value = nullable(value);
        }
        value.insert("title".into(), self.label().into());
        if self.password {
            value.insert("writeOnly".into(), true.into());
        }
        let description = self.helper_text.as_ref().and_then(Text::plain_text);
        let attaches = self.upload.as_ref().and_then(Upload::content).is_some();
        let attachments = attaches.then_some("Images can't be attached here: attach them in the panel.");
        let value_description = self
            .rules
            .value_description()
            .or(self.value_description.map(Cow::Borrowed));
        let description = [description.as_deref(), value_description.as_deref(), attachments]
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

    // An object of the content locales, each holding the field's value or null, which requires those that the page
    // requires.
    fn locales_json_schema(&self, value: Schema, operation: Operation) -> Schema {
        let locale = nullable(value).to_value();
        let properties: Map<String, Value> = super::translatable::codes()
            .into_iter()
            .map(|code| (code, locale.clone()))
            .collect();
        let required = if self.is_required_on(operation) {
            self.locales_required()
        } else {
            Vec::new()
        };
        super::json_schema::schema(serde_json::json!({
            "type": "object",
            "properties": properties,
            "required": required,
        }))
    }

    /// Whether the field's value is a file, which a client that writes without the panel's pages can't
    /// send: a [`FileUpload`](crate::form::FileUpload), or a custom field that hands its uploads to an
    /// action, but not an editor, whose content it can.
    pub(crate) fn is_file_upload(&self) -> bool {
        self.upload.as_ref().is_some_and(|upload| upload.content().is_none())
            || (self.related_uploads.is_some() && self.related.is_none())
    }

    /// The related value that the field keeps in rows of its own, which `CustomField::related` gives it.
    pub(crate) fn related_value(&self) -> Option<&dyn RelatedValue> {
        self.related.as_ref().map(|related| &*related.0)
    }

    pub(crate) fn set_related(&mut self, value: Arc<dyn RelatedValue>) {
        self.related = Some(Related(value));
    }

    /// The checks of the files that a related value's field takes through the panel's upload route.
    pub(crate) fn related_uploads(&self) -> Option<&FileRules> {
        self.related_uploads.as_ref()
    }

    pub(crate) fn set_related_uploads(&mut self, rules: FileRules) {
        self.related_uploads = Some(rules);
    }

    pub(crate) fn set_json_schema(&mut self, json_schema: fn() -> Schema) {
        self.value_json_schema = Some(json_schema);
        // A value that no read returns, as a `Secret`'s, is a password whichever field holds it.
        let schema = json_schema();
        if schema.get("writeOnly") == Some(&Value::Bool(true)) {
            self.password = true;
        }
        self.holds_secret = schema.as_object().is_some_and(is_write_only_within);
    }

    /// Whether the value is or holds a [`Secret`](super::Secret), with a field of its own or without one.
    pub(crate) fn holds_secret(&self) -> bool {
        self.holds_secret
    }

    /// Whether the field writes a text whose length nothing limits.
    pub(crate) fn takes_any_length(&self) -> bool {
        self.trims
            && !self.password
            && self.rules.takes_any_length()
            && [Operation::Create, Operation::Edit]
                .into_iter()
                .any(|operation| self.is_writable_on(operation))
    }

    /// Whether the field is a password, whose value no page receives.
    pub(crate) fn is_password(&self) -> bool {
        self.password
    }

    /// Whether the field takes the acting user's current password, which the form checks against
    /// their hash.
    pub(crate) fn is_current_password(&self) -> bool {
        self.current_password
    }

    /// The value the field validates and writes for the input `value`, such as midnight UTC for the
    /// date of a timestamp picked without its time: a text without the characters that its
    /// `strip_characters` lists and, when it trims, without the whitespace at its start and end,
    /// then after its `dehydrate_state` hooks.
    ///
    /// A translatable field does so for each locale's value, and a blank one becomes `null`, which
    /// removes the locale.
    pub fn dehydrate_state(&self, value: Value) -> Value {
        if self.translatable {
            return self.each_locale(value, |value| {
                let value = self
                    .dehydrate
                    .iter()
                    .fold(self.clean(value), |value, hook| (hook.0)(value));
                if super::translatable::is_blank(&value) {
                    Value::Null
                } else {
                    value
                }
            });
        }
        let value = self.clean(value);
        self.dehydrate.iter().fold(value, |value, hook| (hook.0)(value))
    }

    fn each_locale(&self, value: Value, mut each: impl FnMut(Value) -> Value) -> Value {
        match value {
            Value::Object(translations) => Value::Object(
                translations
                    .into_iter()
                    .map(|(locale, value)| (locale, each(value)))
                    .collect(),
            ),
            value => value,
        }
    }

    /// Whether the field trims its text: a text field does unless its `without_trim`, or the panel's
    /// [`FormDefaults`](super::FormDefaults), says otherwise, and a password never does.
    pub(crate) fn is_trimmed(&self) -> bool {
        self.trims && !self.password && self.trim.unwrap_or_else(|| FormDefaults::current().is_trimmed())
    }

    // An empty text chooses nothing, unless an option has it for its value. Only a nullable column holds the `null` that
    // it reads as.
    fn is_empty_choice(&self, value: &Value) -> bool {
        value.as_str() == Some("")
            && (self.rules.offers_no_empty_text()
                || self.relationship().is_some()
                || self.options_from().is_some()
                || self.search_options().is_some()
                || self.icons.is_some())
    }

    fn clean(&self, value: Value) -> Value {
        if self.is_empty_choice(&value) {
            return Value::Null;
        }
        let trim = self.is_trimmed();
        if !trim && self.strip_characters.is_empty() && self.normalize.is_none() {
            return value;
        }
        let clean = |text: String| {
            if let Some(normalize) = &self.normalize {
                return (normalize.0)(&text);
            }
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
    pub(crate) fn format_state(&self, value: Value) -> Value {
        if self.translatable {
            return self.each_locale(value, |value| {
                self.format.iter().fold(value, |value, hook| (hook.0)(value))
            });
        }
        self.format.iter().fold(value, |value, hook| (hook.0)(value))
    }

    pub(crate) fn formats_state(&self) -> bool {
        !(self.format.is_empty() && self.hydrated.is_empty())
    }

    /// The record's `value` after the field's `after_state_hydrated` hooks, then its `format_state`
    /// ones, as the edit and View pages show it.
    ///
    /// # Errors
    ///
    /// A `500` when a hook can't read the value as its column's.
    pub(crate) fn hydrate_state(&self, value: Value) -> laravel::Result<Value> {
        let value = self.hydrated.iter().try_fold(value, |value, hook| (hook.0)(value))?;
        Ok(self.format_state(value))
    }

    pub(crate) async fn hydrated_default(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<Option<Value>> {
        let default = match &self.default_with {
            Some(default) => format_items(self, (default.0)(user).await?)?,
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
    pub(crate) fn mutate_dehydrated_state(&self, value: Value) -> laravel::Result<Value> {
        self.mutate_dehydrated
            .iter()
            .try_fold(value, |value, hook| (hook.0)(value))
    }

    /// Whether an expression that hides the field keeps its value: the form submits it, and the
    /// server validates and writes it.
    pub(crate) fn is_dehydrated_when_hidden(&self) -> bool {
        self.dehydrated_when_hidden
    }

    pub(crate) async fn is_visible_for(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        allows(self.visible_for.as_ref(), user).await
    }

    pub(crate) async fn is_editable_by(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        for ability in &self.lock.editable_for {
            if !ability.allows(user).await? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The rules that validate the field's input on both pages: `required` first when both require
    /// it, then the ones its modifiers and `rule` added, in order. `unique` is left to the resource,
    /// which builds it for the model's table.
    pub fn rules(&self) -> Vec<Rule> {
        self.rules.rules(self.is_required(), None, None, &[])
    }

    pub(crate) fn base(&self) -> FieldBase {
        let required = [Operation::Create, Operation::Edit]
            .into_iter()
            .all(|operation| self.is_marked_required_on(operation));
        let disabled = OPERATIONS.iter().all(|operation| self.is_disabled_on(*operation));
        FieldBase {
            name: self.name.into(),
            label: self.label(),
            required,
            without_required_mark: self.without_required_mark,
            translatable: self.translatable,
            // Without its own, a field requires the form's first locale, which the form's `locales` says.
            required_locales: self.required_locales.clone(),
            required_on: if required {
                Vec::new()
            } else {
                OPERATIONS
                    .into_iter()
                    .filter(|operation| self.is_marked_required_on(*operation))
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
            disabled_when: self.lock.disabled_when.clone(),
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

    pub(crate) fn has_expressions(&self) -> bool {
        self.visible_when.is_some()
            || self.hidden_when.is_some()
            || self.lock.disabled_when.is_some()
            || self.required_when.is_some()
    }

    /// The names that the field reads in its conditions and its options.
    pub(crate) fn names_read(&self) -> Vec<&str> {
        let mut names = self.excluded_by();
        if let Some(expr) = &self.required_when {
            fields_read(expr, &mut names);
        }
        names.extend(self.options_from().into_iter().flat_map(OptionsFrom::parents));
        names
    }

    pub(crate) fn excluded_by(&self) -> Vec<&str> {
        let mut names = Vec::new();
        for expr in [&self.visible_when, &self.hidden_when, &self.lock.disabled_when]
            .into_iter()
            .flatten()
        {
            fields_read(expr, &mut names);
        }
        names
    }

    pub(crate) fn state(&self, values: &Map<String, Value>) -> FieldState {
        let holds = |expr: &Option<Expr>| expr.as_ref().map(|expr| expr.evaluate(values));
        FieldState {
            hidden: holds(&self.visible_when) == Some(false) || holds(&self.hidden_when) == Some(true),
            required: holds(&self.required_when) == Some(true),
            disabled: holds(&self.lock.disabled_when) == Some(true),
        }
    }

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
    pub(crate) fn has_live_validation(&self) -> bool {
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

    pub(crate) fn set_default_with<U: Send + Sync + 'static, O>(
        &mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = O> + Send + Sync + 'static,
        value: impl Fn(O) -> Option<Value> + Copy + Send + Sync + 'static,
    ) {
        self.default_with = Some(UserDefault::new(self.name, default, value));
    }

    pub(crate) fn set_fill_on_create(&mut self, fill: UserFill) {
        self.fill_on_create = Some(fill);
    }

    pub(crate) fn set_needs_value(&mut self) {
        self.needs_value = true;
    }

    pub(crate) fn set_needs_choice(&mut self) {
        self.needs_choice = true;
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

    /// Writes a text as `normalize` gives it, before the field's rules and hooks read it.
    #[cfg(feature = "phone")]
    pub(crate) fn set_normalize(&mut self, normalize: impl Fn(&str) -> String + Send + Sync + 'static) {
        self.normalize = Some(TextFn(Arc::new(normalize)));
    }

    /// Says what the value is, for a program that fills in the field.
    #[cfg(feature = "phone")]
    pub(crate) fn set_value_description(&mut self, description: &'static str) {
        self.value_description = Some(description);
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

    pub(crate) fn hide_with(&mut self, layout: &Visibility) {
        hide_within(
            &mut self.hidden_on,
            &mut self.visible_when,
            &mut self.hidden_when,
            layout,
        );
    }

    /// Where the field shows, for a component that shows as its fields do.
    pub(crate) fn visibility(&self) -> Visibility {
        Visibility {
            hidden_on: OPERATIONS
                .into_iter()
                .filter(|operation| self.is_hidden_on(*operation))
                .collect(),
            visible_when: self.visible_when.clone(),
            hidden_when: self.hidden_when.clone(),
        }
    }

    pub(crate) fn lock_with(&mut self, layout: &Lock) {
        self.lock.add(layout);
    }

    pub(crate) fn disabled_when(&self) -> Option<&Expr> {
        self.lock.disabled_when.as_ref()
    }

    pub(crate) fn set_disabled_when(&mut self, expr: Expr) {
        self.lock.disabled_when = Some(expr);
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
        self.lock.editable_for = vec![ability];
    }

    pub(crate) fn own_abilities(&self) -> impl Iterator<Item = &FieldAbility> {
        self.visible_for
            .iter()
            .chain(&self.lock.editable_for)
            .chain(self.new_tags_ability())
    }

    // The tags that a tags input suggests, which no other field has.
    pub(crate) fn suggested_tags(&self) -> Option<&SuggestedTags> {
        self.tags.as_ref()
    }

    pub(crate) fn suggested_tags_mut(&mut self) -> &mut SuggestedTags {
        self.tags.get_or_insert_default()
    }

    fn new_tags_ability(&self) -> Option<&FieldAbility> {
        match &self.tags.as_ref()?.new_tags {
            NewTags::AddedBy(ability) => Some(ability),
            NewTags::Added | NewTags::Refused => None,
        }
    }

    /// Whether `user` may add a tag that the field doesn't suggest.
    pub(crate) async fn takes_new_tags_of(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        match self.tags.as_ref().map(|tags| &tags.new_tags) {
            None | Some(NewTags::Added) => Ok(true),
            Some(NewTags::Refused) => Ok(false),
            Some(NewTags::AddedBy(ability)) => ability.allows(user).await,
        }
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn abilities(&self) -> impl Iterator<Item = (Decides, &FieldAbility)> {
        let visible = self.visible_for.iter().map(|ability| (Decides::Visible, ability));
        visible.chain(
            self.lock
                .editable_for
                .iter()
                .map(|ability| (Decides::Editable, ability)),
        )
    }

    pub(crate) fn options_from(&self) -> Option<&OptionsFrom> {
        self.options_from.as_ref()
    }

    pub(crate) fn set_options_from(&mut self, options: OptionsFrom) {
        self.options_from = Some(options);
    }

    pub(crate) fn option_problem(&self) -> Option<&SchemaError> {
        self.option_problem.as_ref()
    }

    // A choice field sets it after each setter of its options or of what they show, so that the boot
    // reports it whichever came first.
    pub(crate) fn set_option_problem(&mut self, problem: Option<SchemaError>) {
        self.option_problem = problem;
    }

    // A choice field's options that the request's user may not choose, as `disabled_options_with` decides for them.
    pub(crate) fn set_disabled_options(&mut self, values: Vec<String>, disabled: Arc<DisabledFn>) {
        self.disabled_options = Some(DisabledOptions { values, disabled });
    }

    pub(crate) fn disables_options(&self) -> bool {
        self.disabled_options.is_some()
    }

    pub(crate) fn set_disabled_values(&mut self, values: Vec<String>) {
        if let Some(options) = &mut self.disabled_options {
            options.values = values;
        }
    }

    /// The values of the options that `user` may see but not choose, in the request's locale: none for a field
    /// whose `disabled_options_with` doesn't decide them for the request.
    pub(crate) fn disabled_options_for(&self, user: &(dyn Any + Send + Sync)) -> Option<Vec<String>> {
        let options = self.disabled_options.as_ref()?;
        let offer = Offer {
            field: self.name,
            user,
            locale: crate::i18n::locale(),
        };
        Some(
            options
                .values
                .iter()
                .filter(|value| (options.disabled)(value, &offer))
                .cloned()
                .collect(),
        )
    }

    // A custom component's props for the request, as `props_with` gives them.
    pub(crate) fn set_props_with(&mut self, props: Arc<PropsFn>) {
        self.props_with = Some(PropsWith(props));
    }

    pub(crate) async fn request_props(&self) -> laravel::Result<Option<Value>> {
        match &self.props_with {
            Some(PropsWith(props)) => props().await.map(Some),
            None => Ok(None),
        }
    }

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

    /// The records of each model that a polymorphic relation's key field offers.
    pub(crate) fn morph(&self) -> Option<&MorphOptions> {
        self.morph.as_ref()
    }

    /// The records that the field offers: its relationship's, or those of each of a polymorphic relation's types.
    pub(crate) fn record_options(&self) -> impl Iterator<Item = &RecordOptions> {
        let types = self
            .morph
            .iter()
            .flat_map(|morph| morph.types.iter().map(|(_, options)| options));
        self.relationship.iter().chain(types)
    }

    pub(crate) fn set_morph(&mut self, options: MorphOptions) {
        self.morph = Some(options);
    }

    // The field's name with the model of its relationship, or with each of a polymorphic relation's.
    pub(crate) fn related_models(&self) -> impl Iterator<Item = (&'static str, ModelType)> {
        let morph = self.morph.iter().flat_map(|morph| &morph.types);
        self.relationship
            .iter()
            .chain(morph.map(|(_, options)| options))
            .filter_map(|options| Some((self.name, options.model()?)))
    }

    // The options that the field's key in `values` is one of: in a polymorphic relation's, those of its type.
    pub(crate) fn record_options_in(&self, values: &Map<String, Value>) -> Option<&RecordOptions> {
        match &self.morph {
            Some(morph) => morph.of(values.get(morph.kind)),
            None => self.relationship.as_ref(),
        }
    }

    // The same for the type `parent` that a search sends.
    pub(crate) fn record_options_of(&self, parent: &Value) -> Option<&RecordOptions> {
        match &self.morph {
            Some(morph) => morph.of(Some(parent)),
            None => self.relationship.as_ref(),
        }
    }

    // Whether the field-options endpoint serves the field's options.
    pub(crate) fn loads_options(&self) -> bool {
        self.relationship.is_some()
            || self.morph.is_some()
            || self.options_from.is_some()
            || self.search_options.is_some()
            || self.icons.is_some()
    }

    // Whether what the field holds has labels, or an icon's drawing, that its page preloads.
    pub(crate) fn has_option_labels(&self) -> bool {
        self.related_models().next().is_some() || self.search_options.is_some() || self.icons.is_some()
    }

    /// The icons that an icon picker offers, empty for all of the panel's.
    pub(crate) fn icons(&self) -> Option<&[Icon]> {
        self.icons.as_deref()
    }

    /// What `value`, a default, chooses that isn't among the options or the icons that the field offers.
    pub(crate) fn unoffered(&self, value: &Value) -> Option<String> {
        let Some(icons) = self.icons().filter(|icons| !icons.is_empty()) else {
            return self.rules.unoffered(value);
        };
        let name = value.as_str()?;
        let is_offered = |icon: &Icon| serde_json::to_value(icon).is_ok_and(|icon| icon == name);
        (!icons.iter().any(is_offered)).then(|| name.to_owned())
    }

    pub(crate) fn set_icons(&mut self, icons: Vec<Icon>) {
        self.icons = Some(icons);
    }

    pub(crate) fn upload(&self) -> Option<&Upload> {
        self.upload.as_ref()
    }

    /// Whether the server cleans the field's text of the elements that its editor doesn't take.
    pub(crate) fn is_rich_text(&self) -> bool {
        let content = self.upload().and_then(Upload::content);
        content.is_some_and(|content| !content.is_markdown())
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

    pub(crate) fn items(&self) -> Option<&Items> {
        self.items.as_ref()
    }

    // Whether the field is a layout over the one record of a relation.
    pub(crate) fn edits_related_record(&self) -> bool {
        self.items.as_ref().is_some_and(Items::is_one)
    }

    pub(crate) fn set_items(&mut self, items: Items) {
        self.items = Some(items);
    }

    pub(crate) fn max_items_for_processing(&self) -> Option<usize> {
        self.max_items_for_processing
    }

    pub(crate) fn set_max_items_for_processing(&mut self, items: usize) {
        self.max_items_for_processing = Some(items);
    }

    pub(crate) fn state_hook(&self) -> Option<&StateHook> {
        self.after_state_updated.as_ref()
    }

    pub(crate) fn set_live(&mut self, live: LiveField) {
        self.live = Some(live);
    }

    pub(crate) fn actions(&self) -> impl Iterator<Item = &FormActionEntry> {
        let actions = &self.actions;
        actions.hint.iter().chain(&actions.prefix).chain(&actions.suffix)
    }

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

    pub(crate) fn has_policy(&self) -> bool {
        self.own_abilities().next().is_some()
    }
}

fn push_once(operations: &mut Vec<Operation>, operation: Operation) {
    if !operations.contains(&operation) {
        operations.push(operation);
    }
}

fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

pub(crate) type DisabledFn = dyn Fn(&str, &Offer<'_>) -> bool + Send + Sync;

#[derive(Clone)]
struct DisabledOptions {
    values: Vec<String>,
    disabled: Arc<DisabledFn>,
}

impl fmt::Debug for DisabledOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisabledOptions")
            .field("values", &self.values)
            .finish_non_exhaustive()
    }
}

pub(crate) type PropsFn = dyn Fn() -> BoxFuture<'static, Value> + Send + Sync;

#[derive(Clone)]
struct PropsWith(Arc<PropsFn>);

impl fmt::Debug for PropsWith {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PropsWith")
    }
}

#[derive(Clone)]
struct UniqueWhere(Arc<dyn Any + Send + Sync>);

type ModifyUnique<U> = Box<dyn Fn(U) -> U + Send + Sync>;

impl fmt::Debug for UniqueWhere {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UniqueWhere")
    }
}

#[derive(Clone)]
struct UniqueIn(Arc<UniqueInRule>);

type UniqueInRule = dyn Fn(Option<&(dyn Any + Send + Sync)>) -> Rule + Send + Sync;

impl fmt::Debug for UniqueIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UniqueIn")
    }
}

#[track_caller]
pub(crate) fn rule_value(value: impl serde::Serialize) -> Value {
    serde_json::to_value(value)
        .unwrap_or_else(|error| panic!("a rule can't compare with a value that isn't JSON: {error}"))
}

#[derive(Clone)]
struct StateFn(Arc<dyn Fn(Value) -> Value + Send + Sync>);

impl fmt::Debug for StateFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StateFn")
    }
}

#[derive(Clone)]
struct TextFn(Arc<dyn Fn(&str) -> String + Send + Sync>);

impl fmt::Debug for TextFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TextFn")
    }
}

#[derive(Clone)]
struct TypedStateFn(Arc<dyn Fn(Value) -> laravel::Result<Value> + Send + Sync>);

impl fmt::Debug for TypedStateFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TypedStateFn")
    }
}

/// A callback that gives what the create page starts a field with for its user: an `async fn` or an async closure
/// that takes the user, as a field's `default_with` does.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a callback that gives a `{U}` a default",
    label = "expected an async closure or function that takes `&{U}`",
    note = "write it as `async |user: &{U}| Ok(user.name.clone())`; its future must be `Send`"
)]
pub trait DefaultWith<'a, U: 'a>: Fn(&'a U) -> Self::Future {
    /// What the field starts with.
    type Value;
    /// The callback's future.
    type Future: Future<Output = laravel::Result<Self::Value>> + Send + 'a;
}

impl<'a, U: 'a, F, Fut, O> DefaultWith<'a, U> for F
where
    F: Fn(&'a U) -> Fut,
    Fut: Future<Output = laravel::Result<O>> + Send + 'a,
{
    type Value = O;
    type Future = Fut;
}

type DefaultFn = dyn for<'a> Fn(&'a (dyn Any + Send + Sync)) -> BoxFuture<'a, Value> + Send + Sync;

#[derive(Clone)]
struct UserDefault(Arc<DefaultFn>);

impl UserDefault {
    fn new<U: Send + Sync + 'static, O>(
        name: &'static str,
        default: impl for<'a> DefaultWith<'a, U, Value = O> + Send + Sync + 'static,
        value: impl Fn(O) -> Option<Value> + Copy + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(move |user| {
            let given = panel_user(name, user).map(&default);
            Box::pin(async move { value(given?.await?).ok_or_else(|| another_value(name)) })
        }))
    }
}

impl fmt::Debug for UserDefault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserDefault")
    }
}

type FillFn = dyn Fn(&(dyn Any + Send + Sync)) -> laravel::Result<Value> + Send + Sync;

// What a create sets a column to for its user, whatever the input holds.
#[derive(Clone)]
pub(crate) struct UserFill(Arc<FillFn>);

impl UserFill {
    pub(crate) fn new<U: Send + Sync + 'static, O>(
        name: &'static str,
        fill: impl Fn(&U) -> O + Send + Sync + 'static,
        value: impl Fn(O) -> Option<Value> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(move |user| {
            value(fill(panel_user(name, user)?)).ok_or_else(|| another_value(name))
        }))
    }
}

impl fmt::Debug for UserFill {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserFill")
    }
}

fn panel_user<'a, U: 'static>(name: &str, user: &'a (dyn Any + Send + Sync)) -> laravel::Result<&'a U> {
    user.downcast_ref::<U>().ok_or_else(|| {
        laravel::abort_with(
            500,
            format!(
                "the `{name}` field's default takes a `{}`, not the panel's user",
                type_name::<U>()
            ),
        )
    })
}

fn another_value(name: &str) -> laravel::Error {
    laravel::abort_with(500, format!("the `{name}` field's default isn't a value of its column"))
}

type CheckFn = dyn for<'a> Fn(Option<&'a (dyn Any + Send + Sync)>) -> BoxFuture<'a, Access> + Send + Sync;

/// What a tags input suggests, and who adds other tags.
#[derive(Debug, Clone, Default)]
pub(crate) struct SuggestedTags {
    pub(crate) tags: Vec<String>,
    pub(crate) new_tags: NewTags,
}

/// Who adds a tag that a tags input doesn't suggest.
#[derive(Debug, Clone, Default)]
pub(crate) enum NewTags {
    #[default]
    Added,
    Refused,
    AddedBy(FieldAbility),
}

// A form doesn't name the panel's user type, so the method is boxed over any user: another type than the one it checks
// is a server error. A named method runs after the panel's hooks.
#[derive(Clone)]
pub(crate) struct FieldAbility {
    check: Arc<CheckFn>,
    named: Option<(crate::PolicyAbility, TypeId)>,
}

impl FieldAbility {
    pub(crate) fn new<U, A, Mk>(ability: A) -> Self
    where
        U: Send + Sync + 'static,
        A: crate::IntoAbility<U, (), Mk>,
    {
        let (function, named) = ability.into_named();
        let name = named.map(|(ability, _)| ability);
        Self {
            check: Arc::new(move |user| {
                Box::pin(async move {
                    let Some(user) = user else {
                        return function.check(None, ()).await;
                    };
                    let Some(user) = user.downcast_ref::<U>() else {
                        return Err(another_user::<U>());
                    };
                    crate::panel::checked(name, Some(user), function.check(Some(user), ())).await
                })
            }),
            named,
        }
    }

    pub(crate) fn ability(&self) -> Option<crate::PolicyAbility> {
        self.named.map(|(ability, _)| ability)
    }

    pub(crate) fn decider(&self) -> Option<crate::panel::Decider> {
        self.named
            .map(|(_, function)| crate::panel::Decider::Function(function))
    }

    pub(crate) async fn allows(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        Ok((self.check)(user).await?.allowed())
    }
}

pub(crate) fn another_user<U>() -> laravel::Error {
    laravel::abort_with(
        500,
        format!(
            "a field's policy method checks a `{}`, not the panel's user",
            type_name::<U>()
        ),
    )
}

// Equal to itself alone, so that a page tells apart the layouts that it hides.
impl PartialEq for FieldAbility {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.check, &other.check)
    }
}

impl Eq for FieldAbility {}

impl fmt::Debug for FieldAbility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FieldAbility")
    }
}

async fn allows(ability: Option<&FieldAbility>, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
    match ability {
        Some(ability) => ability.allows(user).await,
        None => Ok(true),
    }
}
