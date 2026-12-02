//! Validation declared on form fields: the `laravel::validation::Rule`s each field contributes for
//! its column, the hints that let the browser check some of them first, and the check a form must
//! pass when the panel boots.

use std::error::Error;
use std::fmt;

use laravel::validation::{self, InputValue, Message, Rule, RuleError, Rules, ValidationRule};
use serde_json::{Map, Value};

use crate::schema::InputMode;

use super::expr::FieldStates;
use super::{Field, Form, Operation};

/// What validates one field: whether it is required and unique, its rules in the order they were
/// declared, and the client hints for them, which the field's schema carries. `Rules` can't be read
/// back or serialized (laravel/rust-framework#369), so the hints are kept beside the rules they mirror.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldRules {
    required_on: Vec<Operation>,
    unique: bool,
    rules: Vec<Rule>,
    max_length: Option<usize>,
    min_length: Option<usize>,
    pattern: Option<String>,
    input_mode: Option<InputMode>,
}

impl FieldRules {
    pub(crate) fn require_on(&mut self, operation: Operation) {
        if !self.required_on.contains(&operation) {
            self.required_on.push(operation);
        }
    }

    pub(crate) fn is_required_on(&self, operation: Operation) -> bool {
        self.required_on.contains(&operation)
    }

    pub(crate) fn required_on(&self) -> &[Operation] {
        &self.required_on
    }

    pub(crate) fn max_length_hint(&self) -> Option<usize> {
        self.max_length
    }

    pub(crate) fn min_length_hint(&self) -> Option<usize> {
        self.min_length
    }

    pub(crate) fn pattern_hint(&self) -> Option<String> {
        self.pattern.clone()
    }

    pub(crate) fn input_mode_hint(&self) -> Option<InputMode> {
        self.input_mode
    }

    pub(crate) fn is_unique(&self) -> bool {
        self.unique
    }

    pub(crate) fn unique(&mut self) {
        self.unique = true;
    }

    pub(crate) fn add(&mut self, rule: Rule) {
        self.rules.push(rule);
    }

    pub(crate) fn max_length(&mut self, max: usize) {
        self.max_length = Some(max);
        self.add(Rule::max_length(max));
    }

    pub(crate) fn min_length(&mut self, min: usize) {
        self.min_length = Some(min);
        self.add(Rule::min_length(min));
    }

    #[track_caller]
    pub(crate) fn regex(&mut self, pattern: &str) {
        let rule = Rule::regex(pattern).unwrap_or_else(|error| panic!("invalid regex `{pattern}`: {error}"));
        self.pattern = Some(pattern.to_owned());
        self.add(rule);
    }

    pub(crate) fn input_mode(&mut self, mode: InputMode) {
        self.input_mode = Some(mode);
    }

    pub(crate) fn numeric(&mut self) {
        self.input_mode(InputMode::Decimal);
        self.add(Rule::custom(Numeric::Decimal));
    }

    pub(crate) fn integer(&mut self) {
        self.input_mode(InputMode::Numeric);
        self.add(Rule::custom(Numeric::Integer));
    }

    /// `required` when `required` is set, then the declared rules. `unique` isn't one of them: only
    /// the resource can build it, because it queries the model's table.
    pub(crate) fn rules(&self, required: bool) -> Vec<Rule> {
        required
            .then(Rule::required)
            .into_iter()
            .chain(self.rules.iter().cloned())
            .collect()
    }
}

/// Text that reads as a number, as Laravel's `numeric` and `integer` rules check it. laravel-rust
/// has no such constructors, and a text column keeps the input as text.
#[derive(Debug, Clone, Copy)]
enum Numeric {
    Decimal,
    Integer,
}

impl ValidationRule for Numeric {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match (self, field.value) {
            (_, None) => true,
            (Self::Decimal, Some(InputValue::Number(_))) => true,
            (Self::Integer, Some(InputValue::Number(number))) => number.is_i64() || number.is_u64(),
            (Self::Decimal, Some(InputValue::String(text))) => text.trim().parse::<f64>().is_ok_and(f64::is_finite),
            (Self::Integer, Some(InputValue::String(text))) => text.trim().parse::<i64>().is_ok(),
            _ => false,
        };
        match (valid, self) {
            (true, _) => Ok(()),
            (false, Self::Decimal) => Err(field.reject(Message::new("The :attribute field must be a number."))),
            (false, Self::Integer) => Err(field.reject(Message::new("The :attribute field must be an integer."))),
        }
    }
}

/// Gives a text field the rules on its length and format, each with its client hint.
macro_rules! text_rules {
    ($ty:ident) => {
        impl<M> $ty<M> {
            /// Allows at most `max` characters.
            pub fn max_length(mut self, max: usize) -> Self {
                self.field.rules_mut().max_length(max);
                self
            }

            /// Requires at least `min` characters, when a value is given.
            pub fn min_length(mut self, min: usize) -> Self {
                self.field.rules_mut().min_length(min);
                self
            }

            /// Requires exactly `length` characters, when a value is given.
            pub fn length(self, length: usize) -> Self {
                self.min_length(length).max_length(length)
            }

            /// Requires a value that matches `pattern`. The browser checks the whole value against
            /// the same pattern, so anchor it, as in `^[a-z0-9]+(?:-[a-z0-9]+)*$`, for both to agree.
            /// The browser compiles it with JavaScript's `v` flag, which rejects some patterns Rust
            /// accepts, such as an unescaped `-` at the end of a class: write `[a-z\-]`.
            ///
            /// # Panics
            ///
            /// When `pattern` isn't a valid regex, so that the panel fails to boot.
            #[track_caller]
            pub fn regex(mut self, pattern: &str) -> Self {
                self.field.rules_mut().regex(pattern);
                self
            }
        }
    };
}

pub(crate) use text_rules;

impl<M: 'static> Form<M> {
    /// The rules that validate `operation`'s input: those of every field the page shows, labelled
    /// as the form labels the field. `unique` builds the `unique` rule of a column, such as
    /// `Rule::unique(Post::slug).ignore(post.id)` for `"slug"`: only the resource can, because
    /// `halogen` builds without a database. On edit it must ignore the record being edited, so that
    /// the record can keep its own value.
    ///
    /// The fields' conditions, such as `visible_when`, depend on the input, so these rules leave
    /// them out: [`validate`](Self::validate) applies them.
    pub fn rules<R: Into<Rule>>(&self, operation: Operation, unique: impl FnMut(&'static str) -> R) -> Rules {
        self.extend_rules(Rules::new(), operation, &FieldStates::default(), unique)
    }

    /// `rules`, followed by the form's rules for `operation`, as [`rules`](Self::rules), over the
    /// fields' `states`: a field that a condition hides or disables has none, and one that
    /// `required_when` requires is required.
    pub(crate) fn extend_rules<R: Into<Rule>>(
        &self,
        rules: Rules,
        operation: Operation,
        states: &FieldStates,
        mut unique: impl FnMut(&'static str) -> R,
    ) -> Rules {
        self.fields()
            .filter(|field| !field.is_hidden_on(operation) && !states.is_excluded(field.name()))
            .fold(rules, |rules, field| {
                let name = field.name();
                let required = field.is_required_on(operation) || states.is_required(name);
                let rules = rules
                    .field(name, field.field_rules().rules(required))
                    .label(name, attribute(&field.label()));
                let rules = if field.is_unique() {
                    rules.field(name, [unique(name)])
                } else {
                    rules
                };
                if field.is_nullable() {
                    rules.nullable(name)
                } else {
                    rules
                }
            })
    }

    /// Validates `operation`'s input and returns what it writes. The input first keeps what the
    /// operation writes (see [`dehydrate`](Self::dehydrate)), and on create, a field that the input
    /// leaves out gets its `default`. The fields' conditions are evaluated on the input as the
    /// browser evaluates them: a field that one hides or disables is neither validated nor written,
    /// and `required_when` requires a value. The errors are the usual `422`: Laravel redirects an
    /// Inertia visit back with the error bag, and answers a JSON request with the errors.
    pub async fn validate<R: Into<Rule>>(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<Map<String, Value>> {
        let states = self.resolve(operation, &input);
        let input = self.prepare(operation, input);
        self.extend_rules(Rules::new(), operation, &states, unique)
            .validate(&input)
            .await?;
        Ok(input)
    }

    /// What the conditions of the fields that `operation`'s page shows make of them over `input`.
    pub(crate) fn resolve(&self, operation: Operation, input: &Map<String, Value>) -> FieldStates {
        let fields: Vec<&Field> = self.fields().filter(|field| !field.is_hidden_on(operation)).collect();
        FieldStates::resolve(&fields, input)
    }

    /// The input that [`validate`](Self::validate) checks: what `operation` writes, with the
    /// defaults of the fields a create leaves out.
    pub(crate) fn prepare(&self, operation: Operation, input: Map<String, Value>) -> Map<String, Value> {
        let states = self.resolve(operation, &input);
        let mut input = self.dehydrate(operation, input);
        if operation == Operation::Create {
            for field in self
                .fields()
                .filter(|field| !field.is_hidden_on(operation) && !states.is_excluded(field.name()))
            {
                if let Some(default) = field.default_value() {
                    input.entry(field.name()).or_insert_with(|| default.clone());
                }
            }
        }
        input
    }

    /// Checks that a create can't leave out a column in `required`, the columns that the model
    /// requires a create to set, such as those its `META` marks `required`: not an `Option`, not
    /// `#[default]`, and neither the key nor a timestamp. Each field of such a column must be
    /// required on create, or have a `default`, so that the create page asks for a value that the
    /// INSERT would otherwise fail without. Call it when the panel boots.
    ///
    /// A field hidden on create isn't written there, and neither is one that a condition can hide
    /// or disable, so its `default` only states that a `creating` hook gives the column a value.
    pub fn check(&self, required: &[&str]) -> Result<(), SchemaError> {
        let fields: Vec<_> = self
            .fields()
            .filter(|field| required.contains(&field.name()) && field.default_value().is_none())
            .filter(|field| {
                field.is_hidden_on(Operation::Create)
                    || field.is_conditional()
                    || !field.is_required_on(Operation::Create)
            })
            .map(Field::name)
            .collect();
        if fields.is_empty() {
            Ok(())
        } else {
            Err(SchemaError { fields })
        }
    }
}

/// A form that a create could submit without a column that has to have a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError {
    fields: Vec<&'static str>,
}

impl SchemaError {
    /// The fields whose columns a create could leave without a value.
    pub fn fields(&self) -> &[&'static str] {
        &self.fields
    }
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = self
            .fields
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ");
        write!(
            f,
            "a create could leave out {fields}, whose column the model requires: show the field on create, with no \
             condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, \
             give it a `default(..)`, or make the column an `Option` or `#[default]`"
        )
    }
}

impl Error for SchemaError {}

/// How messages name a field: its label, lowercased as Filament does, except for an acronym such
/// as "ID".
fn attribute(label: &str) -> String {
    let mut chars = label.chars();
    match (chars.next(), chars.next()) {
        (Some(first), second) if !second.is_some_and(char::is_uppercase) => {
            first.to_lowercase().chain(label[first.len_utf8()..].chars()).collect()
        }
        _ => label.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::http::StatusCode;
    use laravel::validation::{InvalidInput, ValidationError};
    use serde_json::json;

    use super::*;
    use crate::form::{DateTimePicker, Select, TextInput, Textarea, Toggle, field};
    use crate::model_column::fixtures::Post;

    /// Runs a future that never waits, as validation without database rules doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn input(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    fn no_unique(_: &'static str) -> Rule {
        unreachable!("no field is unique")
    }

    fn errors(form: &Form<Post>, operation: Operation, value: Value) -> Vec<(String, Vec<String>)> {
        let Err(error) = ready(form.rules(operation, no_unique).validate(&input(value))) else {
            return Vec::new();
        };
        let ValidationError::Invalid(invalid) = error else {
            panic!("validation failed to run: {error:?}");
        };
        invalid.errors().clone().into_iter().collect()
    }

    fn form() -> Form<Post> {
        Form::new().schema((
            TextInput::new(Post::TITLE).required().max_length(10),
            Textarea::new(Post::BODY).min_length(3),
            TextInput::new(Post::SECRET).password().required_on(Operation::Create),
            Toggle::new(Post::PUBLISHED),
        ))
    }

    #[test]
    fn modifiers_contribute_rules_in_order() {
        let form = Form::<Post>::new().schema((TextInput::new(Post::TITLE)
            .required()
            .email()
            .length(5)
            .rule(Rule::alpha()),));
        let rules = form.fields().next().unwrap().rules();
        let debug = |rule: &Rule| format!("{rule:?}");
        assert_eq!(
            rules.iter().map(debug).collect::<Vec<_>>(),
            [
                Rule::required(),
                Rule::email(),
                Rule::min_length(5),
                Rule::max_length(5),
                Rule::alpha()
            ]
            .iter()
            .map(debug)
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn required_on_applies_to_one_operation() {
        let form = form();
        let secret = form.fields().nth(2).unwrap();
        assert!(secret.is_required_on(Operation::Create));
        assert!(!secret.is_required_on(Operation::Edit));
        assert!(!secret.is_required());
        assert_eq!(secret.rules_on(Operation::Create).len(), 1);
        assert!(secret.rules_on(Operation::Edit).is_empty());
    }

    #[test]
    fn a_create_validates_every_shown_field_with_labels() {
        let errors = errors(
            &form(),
            Operation::Create,
            json!({ "title": "far too long a title", "body": "ab" }),
        );
        assert_eq!(
            errors,
            [
                (
                    "title".to_owned(),
                    vec!["The title field must not be greater than 10 characters.".to_owned()]
                ),
                (
                    "body".to_owned(),
                    vec!["The body field must be at least 3 characters.".to_owned()]
                ),
                ("secret".to_owned(), vec!["The secret field is required.".to_owned()]),
            ]
        );
    }

    #[test]
    fn an_edit_skips_what_it_does_not_require_and_nullable_fields_take_null() {
        assert!(errors(&form(), Operation::Edit, json!({ "title": "Hello", "body": null })).is_empty());
        assert_eq!(errors(&form(), Operation::Edit, json!({ "title": "" }))[0].0, "title");
    }

    #[test]
    fn hidden_fields_are_not_validated() {
        let form = Form::<Post>::new().schema((TextInput::new(Post::TITLE).required().hidden_on(Operation::Edit),));
        assert!(errors(&form, Operation::Edit, json!({})).is_empty());
        assert_eq!(errors(&form, Operation::Create, json!({})).len(), 1);
    }

    fn validated(form: &Form<Post>, operation: Operation, value: Value) -> Result<Value, Vec<String>> {
        match ready(form.validate(operation, input(value), no_unique)) {
            Ok(written) => Ok(Value::Object(written)),
            Err(error) => Err(error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .keys()
                .cloned()
                .collect()),
        }
    }

    #[test]
    fn a_field_that_a_condition_hides_is_neither_validated_nor_written() {
        let form = Form::<Post>::new().schema((
            Toggle::new(Post::PUBLISHED),
            DateTimePicker::new(Post::PUBLISHED_AT)
                .required()
                .visible_when(field(Post::PUBLISHED).is_true()),
        ));
        for operation in [Operation::Create, Operation::Edit] {
            assert_eq!(
                validated(
                    &form,
                    operation,
                    json!({ "published": false, "published_at": "not a date" })
                ),
                Ok(json!({ "published": false })),
            );
        }
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "published": true })),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            validated(
                &form,
                Operation::Edit,
                json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" })
            ),
            Ok(json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" })),
        );
        assert_eq!(
            errors(&form, Operation::Edit, json!({})).len(),
            1,
            "the rules alone leave conditions out"
        );
    }

    #[test]
    fn required_when_and_disabled_when_apply_on_the_server() {
        let form = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE),
            Textarea::new(Post::BODY).required_when(field(Post::TITLE).eq("Draft").not()),
            TextInput::new(Post::SECRET)
                .password()
                .required()
                .disabled_when(field(Post::TITLE).is_in(["Draft", "Locked"])),
        ));
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "title": "Hello" })),
            Err(vec!["body".to_owned(), "secret".to_owned()])
        );
        assert_eq!(
            validated(
                &form,
                Operation::Edit,
                json!({ "title": "Draft", "secret": "hunter22" })
            ),
            Ok(json!({ "title": "Draft" })),
            "a disabled field submits nothing"
        );
        assert_eq!(
            validated(&form, Operation::Edit, json!({ "title": "Locked", "body": " " })),
            Err(vec!["body".to_owned()])
        );
    }

    #[test]
    fn a_create_doesnt_default_a_field_that_a_condition_hides() {
        let form = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE),
            Toggle::new(Post::PUBLISHED).hidden_when(field(Post::TITLE).filled()),
        ));
        assert_eq!(
            validated(&form, Operation::Create, json!({ "title": "Hello", "published": true })),
            Ok(json!({ "title": "Hello" }))
        );
        assert_eq!(
            validated(&form, Operation::Create, json!({})),
            Ok(json!({ "published": false }))
        );
    }

    #[test]
    fn numeric_and_integer_accept_numbers_as_text() {
        let form = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE).numeric(),
            TextInput::new(Post::SECRET).integer(),
        ));
        for (title, secret) in [
            (json!("1.5"), json!("-42")),
            (json!(" 1e3 "), json!(7)),
            (json!(2.5), json!("+3")),
        ] {
            assert!(errors(&form, Operation::Edit, json!({ "title": title, "secret": secret })).is_empty());
        }
        let invalid = errors(&form, Operation::Edit, json!({ "title": "NaN", "secret": "1.5" }));
        assert_eq!(
            invalid,
            [
                ("title".to_owned(), vec!["The title field must be a number.".to_owned()]),
                (
                    "secret".to_owned(),
                    vec!["The secret field must be an integer.".to_owned()]
                ),
            ]
        );
        assert_eq!(errors(&form, Operation::Edit, json!({ "secret": 1.5 })).len(), 1);
    }

    #[test]
    fn regex_and_tel_and_url_check_the_format() {
        let form = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE).regex("^[a-z-]+$"),
            TextInput::new(Post::BODY).url(),
            TextInput::new(Post::SECRET).tel(),
        ));
        assert!(
            errors(
                &form,
                Operation::Edit,
                json!({ "title": "a-slug", "body": "https://example.com", "secret": "(555) 010-0000" })
            )
            .is_empty()
        );
        let invalid = errors(
            &form,
            Operation::Edit,
            json!({ "title": "Not a slug", "body": "nope", "secret": "call me" }),
        );
        assert_eq!(
            invalid.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
            ["title", "body", "secret"]
        );
    }

    #[test]
    #[should_panic(expected = "invalid regex `(`")]
    fn an_invalid_regex_fails_at_boot() {
        let _ = TextInput::new(Post::TITLE).regex("(");
    }

    #[test]
    fn unique_fields_get_the_resources_rule() {
        let form = Form::<Post>::new().schema((TextInput::new(Post::TITLE).required().unique(),));
        assert!(form.fields().next().unwrap().is_unique());
        let mut columns = Vec::new();
        let rules = form.rules(Operation::Edit, |column| {
            columns.push(column);
            Rule::alpha().message("The :attribute has already been taken.")
        });
        assert_eq!(columns, ["title"]);
        assert!(ready(rules.validate(&input(json!({ "title": "free" })))).is_ok());
        let Err(ValidationError::Invalid(invalid)) = ready(rules.validate(&input(json!({ "title": "taken1" })))) else {
            panic!("the stand-in unique rule rejects digits");
        };
        assert_eq!(invalid.errors()["title"], ["The title has already been taken."]);
    }

    #[test]
    fn validating_returns_the_written_input_or_a_422() {
        fn is_send<T: Send>(_: T) {}
        let form = form();
        is_send(form.validate(Operation::Edit, Map::new(), |_| Rule::alpha()));
        let written = ready(form.validate(
            Operation::Create,
            input(json!({ "title": "Hello", "secret": "hunter22", "id": 7 })),
            no_unique,
        ))
        .unwrap();
        assert_eq!(
            Value::Object(written),
            json!({ "title": "Hello", "secret": "hunter22", "published": false })
        );

        let edited = ready(form.validate(
            Operation::Edit,
            input(json!({ "title": "Hello", "secret": "" })),
            no_unique,
        ))
        .unwrap();
        assert_eq!(Value::Object(edited), json!({ "title": "Hello" }));

        let error = ready(form.validate(Operation::Create, input(json!({ "title": "" })), no_unique)).unwrap_err();
        assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
        assert_eq!(
            invalid.errors().keys().map(String::as_str).collect::<Vec<_>>(),
            ["title", "secret"]
        );
    }

    #[test]
    fn a_required_column_must_be_required_on_create() {
        let required = ["title", "secret", "id"];
        assert_eq!(form().check(&required), Ok(()));
        let form = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE),
            TextInput::new(Post::SECRET)
                .password()
                .required()
                .hidden_on(Operation::Create),
            TextInput::new(Post::SECRET).password().required_on(Operation::Edit),
            Textarea::new(Post::BODY),
            DateTimePicker::new(Post::CREATED_AT),
            DateTimePicker::new(Post::PUBLISHED_AT),
            Select::new(Post::ID),
            Select::new(Post::FEATURED),
            Toggle::new(Post::PUBLISHED),
        ));
        let error = form.check(&required).unwrap_err();
        assert_eq!(error.fields(), ["title", "secret", "secret", "id"]);
        assert!(
            error
                .to_string()
                .starts_with("a create could leave out `title`, `secret`")
        );
        let defaulted = Form::<Post>::new().schema((TextInput::new(Post::TITLE).default("Untitled"),));
        assert_eq!(defaulted.check(&required), Ok(()));
        let conditional = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE)
                .required()
                .disabled_when(field(Post::BODY).filled()),
            TextInput::new(Post::SECRET)
                .required()
                .required_when(field(Post::BODY).filled()),
        ));
        assert_eq!(conditional.check(&required).unwrap_err().fields(), ["title"]);
        let unchecked =
            Form::<Post>::new().schema((TextInput::new(Post::TITLE), DateTimePicker::new(Post::CREATED_AT)));
        assert_eq!(
            unchecked.check(&["secret"]),
            Ok(()),
            "a `#[default]` column or a timestamp needn't be required"
        );
    }

    #[test]
    fn client_hints_are_in_the_schema() {
        let schema = serde_json::to_value(
            Form::<Post>::new()
                .schema((
                    TextInput::new(Post::TITLE)
                        .required()
                        .max_length(255)
                        .min_length(3)
                        .regex("^[a-z]+$"),
                    TextInput::new(Post::SECRET).password().required_on(Operation::Create),
                    TextInput::new(Post::BODY).numeric(),
                    TextInput::new(Post::BODY).integer(),
                    TextInput::new(Post::BODY).email(),
                    Toggle::new(Post::PUBLISHED).default(true),
                ))
                .to_schema(),
        )
        .unwrap();
        let components = &schema["components"];
        assert_eq!(
            components[0],
            json!({
                "component": "TextInput",
                "name": "title",
                "label": "Title",
                "required": true,
                "maxLength": 255,
                "minLength": 3,
                "pattern": "^[a-z]+$",
            })
        );
        assert_eq!(components[1]["required"], json!(false));
        assert_eq!(components[1]["requiredOn"], json!(["create"]));
        assert_eq!(components[2]["inputMode"], json!("decimal"));
        assert_eq!(components[3]["inputMode"], json!("numeric"));
        assert_eq!(components[4]["type"], json!("email"));
        assert_eq!(components[5]["default"], json!(true));
    }

    #[test]
    fn labels_name_the_field_in_messages() {
        assert_eq!(attribute("Published at"), "published at");
        assert_eq!(attribute("ID"), "ID");
        assert_eq!(attribute("É"), "é");
        assert_eq!(attribute(""), "");
    }
}
