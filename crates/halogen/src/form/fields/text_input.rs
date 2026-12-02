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
    prefix: Option<String>,
    suffix: Option<String>,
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
            prefix: None,
            suffix: None,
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

    /// Shows text before the input, such as `https://` or a currency sign. It isn't part of the value.
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Shows text after the input, such as a unit. It isn't part of the value.
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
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
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
        }
    }
}

field!(TextInput);
text_rules!(TextInput);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    fn schema(input: TextInput<Post>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&input)).unwrap()
    }

    fn rules(input: TextInput<Post>) -> Vec<String> {
        input.field.rules().iter().map(|rule| format!("{rule:?}")).collect()
    }

    #[test]
    fn variants_set_the_input_type_or_keyboard() {
        assert_eq!(schema(TextInput::new(Post::TITLE).email())["type"], json!("email"));
        assert_eq!(
            schema(TextInput::new(Post::SECRET).password())["type"],
            json!("password")
        );
        let tel = schema(TextInput::new(Post::TITLE).tel());
        assert_eq!((tel.get("type"), &tel["inputMode"]), (None, &json!("tel")));
        let url = schema(TextInput::new(Post::BODY).url());
        assert_eq!((url.get("type"), &url["inputMode"]), (None, &json!("url")));
    }

    #[test]
    fn variants_validate_what_they_ask_for() {
        let debug = |rule: Rule| format!("{rule:?}");
        assert_eq!(rules(TextInput::new(Post::TITLE).email()), [debug(Rule::email())]);
        assert_eq!(
            rules(TextInput::new(Post::TITLE).url()),
            [debug(Rule::url(["http", "https"]))]
        );
        assert_eq!(
            rules(TextInput::new(Post::TITLE).tel()),
            [debug(Rule::regex(TEL).unwrap())]
        );
        assert!(rules(TextInput::new(Post::SECRET).password()).is_empty());
    }

    #[test]
    fn length_limits_are_hinted_to_the_browser() {
        let title = schema(TextInput::new(Post::TITLE).max_length(255).min_length(3));
        assert_eq!((&title["maxLength"], &title["minLength"]), (&json!(255), &json!(3)));
        assert_eq!(title.get("nullable"), None);
        assert_eq!(schema(TextInput::new(Post::BODY))["nullable"], json!(true));
    }

    #[test]
    fn affixes_are_shown_around_the_input() {
        let url = schema(TextInput::new(Post::TITLE).url().prefix("https://").suffix(".com"));
        assert_eq!((&url["prefix"], &url["suffix"]), (&json!("https://"), &json!(".com")));
        let plain = schema(TextInput::new(Post::TITLE));
        assert_eq!((plain.get("prefix"), plain.get("suffix")), (None, None));
        assert!(rules(TextInput::new(Post::TITLE).prefix("$")).is_empty());
    }
}
