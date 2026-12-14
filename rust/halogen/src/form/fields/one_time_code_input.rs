use std::marker::PhantomData;

use laravel::validation::{self, InputValue, Message, Rule, RuleError, ValidationRule};

use crate::form::{Field, FormValue, RuleKind, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema;

/// The digits of a code unless [`length`](OneTimeCodeInput::length) says otherwise, as an
/// authenticator app's and an emailed sign-in code's.
const DEFAULT_LENGTH: u8 = 6;

/// A one-time code of digits, one box per digit, bound to a text column: a sign-in code from an
/// authenticator app or an email, as the multi-factor challenge and its set-up ask for it, or a
/// host's own, such as a code that confirms a phone number. A pasted or autofilled code fills every
/// box, and the server requires exactly as many digits as the boxes.
///
/// ```ignore
/// OneTimeCodeInput::new(ConfirmPhone::code).length(6).submit_on_completion()
/// ```
pub struct OneTimeCodeInput<M> {
    field: Field,
    length: u8,
    submit_on_completion: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for OneTimeCodeInput<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OneTimeCodeInput")
            .field("length", &self.length)
            .field("submit_on_completion", &self.submit_on_completion)
            .finish_non_exhaustive()
    }
}

impl<M> OneTimeCodeInput<M> {
    /// A six-digit code that writes `column`, labelled from the column's name unless `label` sets
    /// another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Text,
    {
        let mut field = Field::of(&column, <C::Value as Text>::NULLABLE);
        field.set_json_schema(<String as FormValue>::json_schema);
        Self {
            field,
            length: DEFAULT_LENGTH,
            submit_on_completion: false,
            model: PhantomData,
        }
        .length(DEFAULT_LENGTH)
    }

    /// Asks for `length` digits rather than 6, one box each.
    ///
    /// # Panics
    ///
    /// Panics for a length of 0.
    #[track_caller]
    pub fn length(mut self, length: u8) -> Self {
        assert!(
            length > 0,
            "`{}`'s one-time code needs at least one digit",
            self.field.name()
        );
        self.length = length;
        self.field
            .rules_mut()
            .replace(RuleKind::Digits, Rule::custom(Digits(usize::from(length))));
        self
    }

    /// Submits the form once every digit is in, as a sign-in challenge does.
    pub fn submit_on_completion(mut self) -> Self {
        self.submit_on_completion = true;
        self
    }

    fn to_builtin(&self) -> schema::OneTimeCodeInput {
        schema::OneTimeCodeInput {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            length: self.length,
            submit_on_completion: self.submit_on_completion,
        }
    }
}

field!(OneTimeCodeInput);

/// Exactly as many digits as the code has, as Laravel's `digits` rule checks them: no sign, space or
/// separator, and leading zeros kept.
#[derive(Debug, Clone, Copy)]
struct Digits(usize);

impl ValidationRule for Digits {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        match field.value.map(InputValue::as_str) {
            None | Some(Some("")) => Ok(()),
            Some(Some(text)) if text.len() == self.0 && text.bytes().all(|byte| byte.is_ascii_digit()) => Ok(()),
            _ => Err(field.reject(Message::new(format!("The :attribute field must be {} digits.", self.0)))),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_code_sends_its_length_and_whether_it_submits_once_full() {
        let code = OneTimeCodeInput::new(Post::TITLE).length(8).submit_on_completion();
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&code)).unwrap(),
            json!({
                "component": "OneTimeCodeInput",
                "name": "title",
                "label": "Title",
                "required": false,
                "length": 8,
                "submitOnCompletion": true,
            })
        );
        let plain = serde_json::to_value(FormComponent::<Post>::to_schema(&OneTimeCodeInput::new(Post::BODY))).unwrap();
        assert_eq!((&plain["length"], &plain["nullable"]), (&json!(6), &json!(true)));
        assert_eq!(plain.get("submitOnCompletion"), None);
    }

    #[test]
    #[should_panic(expected = "one-time code needs at least one digit")]
    fn a_code_must_have_at_least_one_digit() {
        let _ = OneTimeCodeInput::new(Post::TITLE).length(0);
    }

    #[test]
    fn a_new_length_replaces_the_digits_rule() {
        let code = OneTimeCodeInput::new(Post::TITLE).length(4);
        assert_eq!(code.field.rules().len(), 1);
    }
}
