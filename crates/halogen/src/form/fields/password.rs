use std::marker::PhantomData;

use laravel::hash::PasswordHash;

use crate::form::rules::text_rules;
use crate::form::{Field, Operation, field};
use crate::model_column::ModelColumn;
use crate::schema;

/// A column type that `Password` can write: one whose setter hashes the plaintext on save.
#[diagnostic::on_unimplemented(
    message = "a password field can't write a column of type `{Self}`",
    label = "this column isn't a `PasswordHash`",
    note = "`Password` takes a `PasswordHash` column, whose setter hashes the password on save; use `TextInput` for other text"
)]
pub trait Hashed {}

impl Hashed for PasswordHash {}

/// A masked password input, bound to a `PasswordHash` column. The form sends the plaintext, and the
/// column's setter hashes it on save. The input never shows the stored hash, and a blank password
/// isn't written.
///
/// It is hidden on the edit page unless [`visible_on(Operation::Edit)`](Self::visible_on) shows it
/// there, where leaving it blank keeps the current password.
pub struct Password<M> {
    field: Field,
    revealable: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> Password<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Hashed,
    {
        let mut field = Field::new(column.name(), false);
        field.hide_on(Operation::Edit);
        field.dehydrate_when_filled();
        Self {
            field,
            revealable: false,
            model: PhantomData,
        }
    }

    /// Adds a button that shows and hides the typed password.
    pub fn revealable(mut self) -> Self {
        self.revealable = true;
        self
    }

    /// Shows the field on the create or edit page, such as `visible_on(Operation::Edit)` to let an
    /// edit change the password.
    pub fn visible_on(mut self, operation: Operation) -> Self {
        self.field.show_on(operation);
        self
    }

    fn to_builtin(&self) -> schema::Password {
        let rules = self.field.field_rules();
        schema::Password {
            field: self.field.base(),
            revealable: self.revealable,
            max_length: rules.max_length_hint(),
            min_length: rules.min_length_hint(),
            pattern: rules.pattern_hint(),
        }
    }
}

field!(Password);
text_rules!(Password);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponent};
    use crate::model_column::fixtures::Post;

    fn schema(input: Password<Post>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&input)).unwrap()
    }

    #[test]
    fn a_password_is_hidden_on_edit_unless_shown_there() {
        assert_eq!(
            schema(Password::new(Post::SECRET)),
            json!({ "component": "Password", "name": "secret", "label": "Secret", "required": false, "hiddenOn": ["edit"] })
        );
        let form = Form::<Post>::new().components([Password::new(Post::SECRET)]);
        assert_eq!(form.writable(Operation::Edit), Vec::<&str>::new());
        let form = Form::<Post>::new().components([Password::new(Post::SECRET).visible_on(Operation::Edit)]);
        assert_eq!(form.writable(Operation::Edit), ["secret"]);
    }

    #[test]
    fn a_password_hints_its_rules_and_can_be_revealed() {
        let password = schema(
            Password::new(Post::SECRET)
                .revealable()
                .required_on(Operation::Create)
                .min_length(8),
        );
        assert_eq!(
            (&password["revealable"], &password["minLength"], &password["requiredOn"]),
            (&json!(true), &json!(8), &json!(["create"]))
        );
    }

    #[test]
    fn a_blank_password_is_not_written() {
        let form = Form::<Post>::new().components([Password::new(Post::SECRET).visible_on(Operation::Edit)]);
        let input = |value: Value| [("secret".to_owned(), value)].into_iter().collect();
        assert!(
            form.dehydrate(Operation::Edit, input(json!(" ")), None)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            form.dehydrate(Operation::Edit, input(json!("hunter22")), None).unwrap()["secret"],
            json!("hunter22")
        );
    }
}
