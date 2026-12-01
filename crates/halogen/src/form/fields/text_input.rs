use std::marker::PhantomData;

use laravel::validation::Rule;

use crate::form::rules::text_rules;
use crate::form::{Field, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema::{self, InputMode, TextInputType};

/// A single-line text input, bound to a text column.
pub struct TextInput<M> {
    field: Field,
    input_type: Option<TextInputType>,
    model: PhantomData<fn() -> M>,
}

/// Filament's pattern for a phone number.
const TEL: &str = r"^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\./0-9]*$";

impl<M> TextInput<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        Self {
            field: Field::new(column.name(), <C::Value as Text>::NULLABLE),
            input_type: None,
            model: PhantomData,
        }
    }

    /// Requires an email address, and asks the browser for one.
    pub fn email(mut self) -> Self {
        self.input_type = Some(TextInputType::Email);
        self.field.rules_mut().add(Rule::email());
        self
    }

    /// Masks the input, and never fills it with the record's value. A blank password isn't written,
    /// so leaving it empty on the edit page keeps the current one.
    pub fn password(mut self) -> Self {
        self.input_type = Some(TextInputType::Password);
        self.field.dehydrate_when_filled();
        self
    }

    /// Requires a number, and shows a keyboard for one.
    pub fn numeric(mut self) -> Self {
        self.field.rules_mut().numeric();
        self
    }

    /// Requires a whole number, and shows a keyboard for one.
    pub fn integer(mut self) -> Self {
        self.field.rules_mut().integer();
        self
    }

    /// Requires a phone number, and shows a keyboard for one.
    pub fn tel(mut self) -> Self {
        let rules = self.field.rules_mut();
        rules.input_mode(InputMode::Tel);
        rules.add(Rule::regex(TEL).expect("the phone pattern is valid"));
        self
    }

    /// Requires an `http` or `https` URL, and shows a keyboard for one.
    pub fn url(mut self) -> Self {
        let rules = self.field.rules_mut();
        rules.input_mode(InputMode::Url);
        rules.add(Rule::url(["http", "https"]));
        self
    }

    /// Sets the value the create page starts with, which a create also writes when the input leaves
    /// the field out. A required column needs one, unless the field is required on create.
    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.field.set_default(value.into().into());
        self
    }

    fn to_builtin(&self) -> schema::TextInput {
        let rules = self.field.field_rules();
        schema::TextInput {
            field: self.field.base(),
            input_type: self.input_type,
            nullable: self.field.is_nullable(),
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            pattern: rules.pattern_hint(),
            input_mode: rules.input_mode_hint(),
        }
    }
}

field!(TextInput);
text_rules!(TextInput);
