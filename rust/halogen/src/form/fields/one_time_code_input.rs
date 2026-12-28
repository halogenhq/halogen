use std::marker::PhantomData;

use laravel::validation::Rule;

use crate::form::{Field, FormValue, RuleKind, field};
use crate::model_column::{ModelColumn, Text};
use crate::schema;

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
    spec: OneTimeCodeInputSpec,
    model: PhantomData<fn() -> M>,
}

struct OneTimeCodeInputSpec {
    field: Field,
    length: u8,
    submit_on_completion: bool,
}

impl<M> std::fmt::Debug for OneTimeCodeInput<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OneTimeCodeInput")
            .field("length", &self.spec.length)
            .field("submit_on_completion", &self.spec.submit_on_completion)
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
            spec: OneTimeCodeInputSpec {
                field,
                length: DEFAULT_LENGTH,
                submit_on_completion: false,
            },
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
            self.spec.field.name()
        );
        self.spec.length = length;
        let rules = self.spec.field.rules_mut();
        rules.remove(RuleKind::Digits);
        rules.add_keyed(RuleKind::Digits, "validation.string", Rule::string());
        rules.add(RuleKind::Digits, Rule::digits(usize::from(length)));
        self
    }

    /// Submits the form once every digit is in, as a sign-in challenge does.
    pub fn submit_on_completion(mut self) -> Self {
        self.spec.submit_on_completion = true;
        self
    }
}

impl OneTimeCodeInputSpec {
    fn to_builtin(&self) -> schema::OneTimeCodeInput {
        schema::OneTimeCodeInput {
            field: self.field.base(),
            nullable: self.field.is_nullable(),
            length: self.length,
            submit_on_completion: self.submit_on_completion,
        }
    }
}

field!(OneTimeCodeInput, OneTimeCodeInputSpec);

#[cfg(test)]
mod tests {
    use laravel::validation::ValidationError;
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    fn no_unique(_: &'static str) -> Rule {
        unreachable!("no field is unique")
    }

    #[test]
    fn a_code_sends_its_length_and_whether_it_submits_once_full() {
        let code = OneTimeCodeInput::new(Post::TITLE).length(8).submit_on_completion();
        assert_eq!(
            serde_json::to_value(code.spec.to_schema()).unwrap(),
            json!({
                "component": "OneTimeCodeInput",
                "name": "title",
                "label": "Title",
                "required": false,
                "length": 8,
                "submitOnCompletion": true,
            })
        );
        let plain = serde_json::to_value(OneTimeCodeInput::new(Post::BODY).spec.to_schema()).unwrap();
        assert_eq!((&plain["length"], &plain["nullable"]), (&json!(6), &json!(true)));
        assert_eq!(plain.get("submitOnCompletion"), None);
    }

    #[test]
    #[should_panic(expected = "one-time code needs at least one digit")]
    fn a_code_must_have_at_least_one_digit() {
        let _ = OneTimeCodeInput::new(Post::TITLE).length(0);
    }

    #[test]
    fn a_code_is_text_of_as_many_digits_as_its_boxes() {
        let form: Form<Post> = Form::new().components((OneTimeCodeInput::new(Post::TITLE).length(4),));
        let errors = |code: Value| {
            let input = Map::from_iter([("title".to_owned(), code)]);
            match ready(form.spec.rules(Operation::Edit, no_unique).validate(&input)) {
                Ok(()) => Vec::new(),
                Err(ValidationError::Invalid(invalid)) => invalid.errors()["title"].clone(),
                Err(error) => panic!("validation failed to run: {error:?}"),
            }
        };
        assert!(errors(json!("0012")).is_empty());
        for code in ["012", "00123", "12ab", "１２３４"] {
            assert_eq!(errors(json!(code)), ["The title field must be 4 digits."], "{code}");
        }
        assert_eq!(errors(json!(1234)), ["The title field must be a string."]);
    }
}
