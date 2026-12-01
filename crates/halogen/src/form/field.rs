use laravel::validation::Rule;
use serde_json::Value;

use super::Operation;
use crate::model_column::label_for;
use crate::schema::{ColumnSpan, FieldBase};

/// What every form field shares: the column it writes, its label and visibility, and the rules
/// that validate its input. The write path reads it to know which columns a form may write.
#[derive(Debug, Clone)]
pub struct Field {
    name: &'static str,
    label: Option<String>,
    required: bool,
    hidden_on: Vec<Operation>,
    placeholder: Option<String>,
    helper_text: Option<String>,
    column_span: Option<ColumnSpan>,
    rules: Vec<Rule>,
    dehydrated_when_filled: bool,
}

impl Field {
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            label: None,
            required: false,
            hidden_on: Vec::new(),
            placeholder: None,
            helper_text: None,
            column_span: None,
            rules: Vec::new(),
            dehydrated_when_filled: false,
        }
    }

    /// The column's name, which is also the input's key.
    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn label(&self) -> String {
        self.label.clone().unwrap_or_else(|| label_for(self.name))
    }

    pub fn is_required(&self) -> bool {
        self.required
    }

    pub fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation)
    }

    /// Whether the field writes `value`. A field that is only written when filled, such as a
    /// password, keeps the record's value when its input is blank.
    pub fn is_dehydrated(&self, value: &Value) -> bool {
        !self.dehydrated_when_filled || !is_blank(value)
    }

    /// The rules that validate the field's input: `required` first, then the ones added with `rule`.
    pub fn rules(&self) -> Vec<Rule> {
        self.required
            .then(Rule::required)
            .into_iter()
            .chain(self.rules.iter().cloned())
            .collect()
    }

    /// The props every built-in field has.
    pub(crate) fn base(&self) -> FieldBase {
        FieldBase {
            name: self.name.into(),
            label: self.label(),
            required: self.required,
            hidden_on: self.hidden_on.clone(),
            placeholder: self.placeholder.clone(),
            helper_text: self.helper_text.clone(),
            column_span: self.column_span,
        }
    }

    pub(crate) fn set_label(&mut self, label: String) {
        self.label = Some(label);
    }

    pub(crate) fn set_required(&mut self) {
        self.required = true;
    }

    pub(crate) fn hide_on(&mut self, operation: Operation) {
        if !self.hidden_on.contains(&operation) {
            self.hidden_on.push(operation);
        }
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

    pub(crate) fn add_rule(&mut self, rule: Rule) {
        self.rules.push(rule);
    }

    pub(crate) fn dehydrate_when_filled(&mut self) {
        self.dehydrated_when_filled = true;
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
/// The type must be `$ty<M>` with a `field: Field` member and a `to_builtin` method that returns its
/// typed schema, such as `schema::TextInput`.
macro_rules! field {
    ($ty:ident) => {
        impl<M> $ty<M> {
            /// Sets the label. It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<String>) -> Self {
                self.field.set_label(label.into());
                self
            }

            /// Requires a value, both in the browser and through the `required` rule.
            pub fn required(mut self) -> Self {
                self.field.set_required();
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

            /// Adds a validation rule for the field's input, such as `Rule::max_length(255)`.
            pub fn rule(mut self, rule: impl Into<::laravel::validation::Rule>) -> Self {
                self.field.add_rule(rule.into());
                self
            }
        }

        impl<M: 'static> $crate::form::FormComponent<M> for $ty<M> {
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
