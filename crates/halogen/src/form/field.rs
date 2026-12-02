use laravel::validation::Rule;
use serde_json::Value;

use super::Operation;
use super::rules::FieldRules;
use crate::model_column::label_for;
use crate::schema::{ColumnSpan, FieldBase};

/// What every form field shares: the column it writes, its label and visibility, and the rules
/// that validate its input. The write path reads it to know which columns a form may write.
#[derive(Debug, Clone)]
pub struct Field {
    name: &'static str,
    label: Option<String>,
    hidden_on: Vec<Operation>,
    placeholder: Option<String>,
    helper_text: Option<String>,
    column_span: Option<ColumnSpan>,
    nullable: bool,
    default: Option<Value>,
    rules: FieldRules,
    dehydrated_when_filled: bool,
    dehydrate_using: Option<fn(Value) -> Value>,
}

impl Field {
    /// A field for the column `name`, which takes `null` when it is `nullable`.
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            label: None,
            hidden_on: Vec::new(),
            placeholder: None,
            helper_text: None,
            column_span: None,
            nullable,
            default: None,
            rules: FieldRules::default(),
            dehydrated_when_filled: false,
            dehydrate_using: None,
        }
    }

    /// The column's name, which is also the input's key.
    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn label(&self) -> String {
        self.label.clone().unwrap_or_else(|| label_for(self.name))
    }

    /// Whether both the create and the edit page require a value.
    pub fn is_required(&self) -> bool {
        self.is_required_on(Operation::Create) && self.is_required_on(Operation::Edit)
    }

    pub fn is_required_on(&self, operation: Operation) -> bool {
        self.rules.is_required_on(operation)
    }

    /// Whether the column takes `null`: it is an `Option`.
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }

    /// Whether no two records may have the same value in the column.
    pub fn is_unique(&self) -> bool {
        self.rules.is_unique()
    }

    pub fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation)
    }

    /// The value the create page starts with, which a create also writes when the input leaves
    /// the field out.
    pub fn default_value(&self) -> Option<&Value> {
        self.default.as_ref()
    }

    /// Whether the field writes `value`. A field that is only written when filled, such as a
    /// password, keeps the record's value when its input is blank.
    pub fn is_dehydrated(&self, value: &Value) -> bool {
        !self.dehydrated_when_filled || !is_blank(value)
    }

    /// The value the field validates and writes for the input `value`, such as midnight UTC for the
    /// date of a timestamp picked without its time.
    pub fn dehydrate_state(&self, value: Value) -> Value {
        match self.dehydrate_using {
            Some(dehydrate) => dehydrate(value),
            None => value,
        }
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
        FieldBase {
            name: self.name.into(),
            label: self.label(),
            required,
            required_on: if required {
                Vec::new()
            } else {
                self.rules.required_on().to_vec()
            },
            hidden_on: self.hidden_on.clone(),
            placeholder: self.placeholder.clone(),
            helper_text: self.helper_text.clone(),
            column_span: self.column_span,
            default: self.default.clone(),
            ..FieldBase::default()
        }
    }

    /// The rules, for the client hints of a field's schema.
    pub(crate) fn field_rules(&self) -> &FieldRules {
        &self.rules
    }

    pub(crate) fn rules_mut(&mut self) -> &mut FieldRules {
        &mut self.rules
    }

    pub(crate) fn set_label(&mut self, label: String) {
        self.label = Some(label);
    }

    pub(crate) fn hide_on(&mut self, operation: Operation) {
        if !self.hidden_on.contains(&operation) {
            self.hidden_on.push(operation);
        }
    }

    pub(crate) fn show_on(&mut self, operation: Operation) {
        self.hidden_on.retain(|hidden| *hidden != operation);
    }

    pub(crate) fn set_placeholder(&mut self, placeholder: String) {
        self.placeholder = Some(placeholder);
    }

    pub(crate) fn set_helper_text(&mut self, helper_text: String) {
        self.helper_text = Some(helper_text);
    }

    pub(crate) fn set_column_span(&mut self, span: ColumnSpan) {
        self.column_span = Some(span);
    }

    pub(crate) fn set_default(&mut self, value: Value) {
        self.default = Some(value);
    }

    pub(crate) fn dehydrate_when_filled(&mut self) {
        self.dehydrated_when_filled = true;
    }

    pub(crate) fn dehydrate_using(&mut self, dehydrate: fn(Value) -> Value) {
        self.dehydrate_using = Some(dehydrate);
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

/// Gives a field type the modifiers every field has, and makes it a [`FormComponent`](super::FormComponent).
/// The type must be `$ty<M>`, or `$ty<M, V>` when written `field!($ty<V>)`, with a `field: Field`
/// member and a `to_builtin` method that returns its typed schema, such as `schema::TextInput`.
macro_rules! field {
    ($ty:ident $(<$v:ident>)?) => {
        impl<M $(, $v)?> $ty<M $(, $v)?> {
            /// Sets the label. It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<String>) -> Self {
                self.field.set_label(label.into());
                self
            }

            /// Requires a value on both pages, both in the browser and through the `required` rule.
            pub fn required(self) -> Self {
                self.required_on($crate::form::Operation::Create)
                    .required_on($crate::form::Operation::Edit)
            }

            /// Requires a value on the create or the edit page only, such as a password that a new
            /// record needs and an edit may leave blank.
            pub fn required_on(mut self, operation: $crate::form::Operation) -> Self {
                self.field.rules_mut().require_on(operation);
                self
            }

            /// Requires a value that no other record has in the column. On edit, the record being
            /// edited doesn't count, so it can keep its own value.
            pub fn unique(mut self) -> Self {
                self.field.rules_mut().unique();
                self
            }

            /// Hides the field on the create or edit page. A hidden field is neither validated nor written.
            pub fn hidden_on(mut self, operation: $crate::form::Operation) -> Self {
                self.field.hide_on(operation);
                self
            }

            pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
                self.field.set_placeholder(placeholder.into());
                self
            }

            /// Shows a hint below the field.
            pub fn helper_text(mut self, text: impl Into<String>) -> Self {
                self.field.set_helper_text(text.into());
                self
            }

            /// Sets how many grid columns the field spans.
            pub fn column_span(mut self, span: u8) -> Self {
                self.field
                    .set_column_span($crate::schema::ColumnSpan::Columns(span));
                self
            }

            /// Spans every grid column.
            pub fn column_span_full(mut self) -> Self {
                self.field.set_column_span($crate::schema::ColumnSpan::Full);
                self
            }

            /// Adds a validation rule for the field's input, such as `Rule::alpha_dash()`. The browser
            /// doesn't see it, so prefer a modifier such as `max_length` where there is one.
            pub fn rule(mut self, rule: impl Into<::laravel::validation::Rule>) -> Self {
                self.field.rules_mut().add(rule.into());
                self
            }
        }

        impl<M: 'static $(, $v: 'static)?> $crate::form::FormComponent<M> for $ty<M $(, $v)?> {
            fn to_schema(&self) -> $crate::schema::Component {
                self.to_builtin().into()
            }

            fn fields(&self) -> Vec<&$crate::form::Field> {
                vec![&self.field]
            }
        }
    };
}

pub(crate) use field;
