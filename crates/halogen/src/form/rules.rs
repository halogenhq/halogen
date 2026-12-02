//! Validation declared on form fields: the `laravel::validation::Rule`s each field contributes for
//! its column, the hints that let the browser check some of them first, and the check a form must
//! pass when the panel boots.

use std::error::Error;
use std::fmt;

use laravel::validation::{self, InputValue, InvalidInput, Message, Rule, RuleError, Rules, ValidationRule};
use serde_json::{Map, Value};

use crate::schema::InputMode;

use super::expr::{FieldStates, condition_cycle};
use super::{Field, FieldAccess, Form, Operation};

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

    /// Allows only the options' `values`, or with `list`, only lists of them, for a `Select` or a
    /// `Radio`.
    pub(crate) fn one_of_options(&mut self, values: Vec<String>, list: bool) {
        self.add(Rule::custom(OneOfOptions { values, list }));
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

/// Allows only the options' values, or on a list column, only lists of them, with Laravel's `in`
/// message. `Rule::one_of` checks a single value only. The input compares as text, as the browser
/// sends it: `1` and `"1"` both choose the option `1`, and `true` the option `true`.
#[derive(Debug, Clone)]
struct OneOfOptions {
    values: Vec<String>,
    list: bool,
}

impl OneOfOptions {
    fn is_option(&self, value: &InputValue) -> bool {
        let text = match value {
            InputValue::String(text) => text.clone(),
            InputValue::Number(number) => number.to_string(),
            InputValue::Bool(boolean) => boolean.to_string(),
            _ => return false,
        };
        self.values.contains(&text)
    }
}

impl ValidationRule for OneOfOptions {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            None | Some(InputValue::Null) => true,
            Some(InputValue::Array(items)) if self.list => items.iter().all(|item| self.is_option(item)),
            Some(value) => !self.list && self.is_option(value),
        };
        if valid {
            Ok(())
        } else {
            Err(field.reject(Message::new("The selected :attribute is invalid.")))
        }
    }
}

/// Gives a text field the rules on its length and format, each with its client hint. A field over
/// more than text, written `text_rules!($ty<V, ..> where V: Text)`, gets them for text columns only.
macro_rules! text_rules {
    ($ty:ident $(<$($p:ident),+> where $v:ident: $bound:path)?) => {
        impl<M $($(, $p)+)?> $ty<M $($(, $p)+)?> {
            /// Allows at most `max` characters.
            pub fn max_length(mut self, max: usize) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().max_length(max);
                self
            }

            /// Requires at least `min` characters, when a value is given.
            pub fn min_length(mut self, min: usize) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().min_length(min);
                self
            }

            /// Requires exactly `length` characters, when a value is given.
            pub fn length(self, length: usize) -> Self
            $(where $v: $bound)?
            {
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
            pub fn regex(mut self, pattern: &str) -> Self
            $(where $v: $bound)?
            {
                self.field.rules_mut().regex(pattern);
                self
            }
        }
    };
}

pub(crate) use text_rules;

impl<M: 'static> Form<M> {
    /// `operation`'s rules without the fields' conditions.
    #[cfg(test)]
    pub(crate) fn rules<R: Into<Rule>>(&self, operation: Operation, unique: impl FnMut(&'static str) -> R) -> Rules {
        self.extend_rules(Rules::new(), operation, &FieldStates::default(), unique)
    }

    /// `rules`, followed by the rules of every field that `operation`'s page shows, labelled as the
    /// form labels the field, over the fields' `states`: a field that a condition hides or disables
    /// has none, and one that `required_when` requires is required. `unique` builds the `unique`
    /// rule of a column, such as `Rule::unique(Post::slug).ignore(post.id)` for `"slug"`: only the
    /// resource can, because `halogen` builds without a database. On edit it must ignore the record
    /// being edited, so that the record can keep its own value.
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

    /// Validates `operation`'s input, with the fields' conditions, and returns what it writes.
    #[cfg(test)]
    pub(crate) async fn validate<R: Into<Rule>>(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<Map<String, Value>> {
        let (states, input) = self.resolve(operation, input, record, &FieldAccess::default())?;
        self.extend_rules(Rules::new(), operation, &states, unique)
            .validate(&input)
            .await?;
        Ok(input)
    }

    /// The states of the fields that `operation`'s page shows, and the values it writes, over
    /// `input`. The conditions see the values the page starts with for the fields that the input
    /// leaves out: on create, their `default`, which the create also writes, and on edit, their
    /// value in `record`, which the edit doesn't write back. A field that the page shows disabled
    /// or read-only, or that the user's `access` locks, submits nothing, whatever the input holds.
    /// Fails with a `422` on the fields whose conditions never settle.
    pub(crate) fn resolve(
        &self,
        operation: Operation,
        input: Map<String, Value>,
        record: Option<&Map<String, Value>>,
        access: &FieldAccess,
    ) -> laravel::Result<(FieldStates, Map<String, Value>)> {
        let fields: Vec<&Field> = self.fields().filter(|field| !field.is_hidden_on(operation)).collect();
        let mut values = input.clone();
        for field in &fields {
            let start = match operation {
                Operation::Create => field.default_value(),
                Operation::Edit | Operation::View => record.and_then(|record| record.get(field.name())),
            };
            if let Some(start) = start {
                values.entry(field.name()).or_insert_with(|| start.clone());
            }
        }
        let locked = |field: &Field| !field.is_writable_on(operation) || access.is_locked(field.name());
        let states = FieldStates::resolve(&fields, &values, locked).map_err(|unsettled| {
            let mut errors = InvalidInput::new();
            for name in unsettled {
                let label = fields
                    .iter()
                    .find(|field| field.name() == name)
                    .map(|field| field.label());
                let label = attribute(&label.unwrap_or_default());
                errors.add(name, format!("The {label} field's conditions never settle."));
            }
            laravel::Error::from(errors)
        })?;
        let written = match operation {
            Operation::Create => values,
            Operation::Edit | Operation::View => input,
        };
        let values = written
            .into_iter()
            .filter_map(|(key, value)| {
                let field = fields
                    .iter()
                    .find(|field| field.name() == key && !states.is_excluded(&key) && field.is_dehydrated(&value))?;
                let value = field.dehydrate_state(value);
                Some((key, value))
            })
            .collect();
        Ok((states, values))
    }

    /// Checks that the form can be submitted, when the panel boots:
    ///
    /// - The conditions that hide or disable its fields don't read one another in a cycle, as in
    ///   `TextInput::new(Post::title).disabled_when(field(Post::title).filled())`: they could never
    ///   settle which fields the form submits.
    /// - A create can't leave out a column in `required`, the columns that the model requires a
    ///   create to set, such as those its `META` marks `required`: not an `Option`, not `#[default]`,
    ///   and neither the key nor a timestamp. Each field of such a column must be required on create,
    ///   or have a `default`, so that the create page asks for a value that the INSERT would otherwise
    ///   fail without. A field hidden, disabled or read-only on create isn't written there, and
    ///   neither is one that a condition or a policy method can hide or lock, so its `default` only
    ///   states that a `creating` hook gives the column a value.
    pub fn check(&self, required: &[&str]) -> Result<(), SchemaError> {
        let fields: Vec<&Field> = self.fields().collect();
        if let Some(cycle) = condition_cycle(&fields) {
            return Err(SchemaError::ConditionCycle(cycle));
        }
        let fields: Vec<_> = fields
            .into_iter()
            .filter(|field| required.contains(&field.name()) && field.default_value().is_none())
            .filter(|field| field.can_be_left_out() || !field.is_required_on(Operation::Create))
            .map(Field::name)
            .collect();
        if fields.is_empty() {
            Ok(())
        } else {
            Err(SchemaError::RequiredColumns(fields))
        }
    }
}

/// A form that [`Form::check`] rejects.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaError {
    /// A create could submit the form without these fields, whose columns have to have a value.
    RequiredColumns(Vec<&'static str>),
    /// The conditions that hide or disable these fields read one another in a cycle: each field's
    /// read the next one's value, and the last one's the first's.
    ConditionCycle(Vec<&'static str>),
}

impl SchemaError {
    /// The fields at fault.
    pub fn fields(&self) -> &[&'static str] {
        match self {
            Self::RequiredColumns(fields) | Self::ConditionCycle(fields) => fields,
        }
    }
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = |fields: &[&str], separator| {
            fields
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(separator)
        };
        match self {
            Self::RequiredColumns(fields) => write!(
                f,
                "a create could leave out {}, whose column the model requires: show the field on create, with no \
                 condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, \
                 give it a `default(..)`, or make the column an `Option` or `#[default]`",
                names(fields, ", ")
            ),
            Self::ConditionCycle(fields) => write!(
                f,
                "the conditions that hide or disable {} read one another in a cycle ({} → `{}`), so the form could \
                 never settle which fields it submits: a field's `visible_when`, `hidden_when` and `disabled_when` \
                 can't read the field itself, nor a field whose own conditions read it",
                names(fields, ", "),
                names(fields, " → "),
                fields[0]
            ),
        }
    }
}

impl Error for SchemaError {}

/// How messages name a field: its label, lowercased as Filament does, except for an acronym such
/// as "ID".
pub(super) fn attribute(label: &str) -> String {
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
        Form::new().components((
            TextInput::new(Post::TITLE).required().max_length(10),
            Textarea::new(Post::BODY).min_length(3),
            TextInput::new(Post::SECRET).password().required_on(Operation::Create),
            Toggle::new(Post::PUBLISHED),
        ))
    }

    #[test]
    fn modifiers_contribute_rules_in_order() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE)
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
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).required().hidden_on(Operation::Edit),));
        assert!(errors(&form, Operation::Edit, json!({})).is_empty());
        assert_eq!(errors(&form, Operation::Create, json!({})).len(), 1);
    }

    fn validated(form: &Form<Post>, operation: Operation, value: Value) -> Result<Value, Vec<String>> {
        match ready(form.validate(operation, input(value), None, no_unique)) {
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
        let form = Form::<Post>::new().components((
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
        let form = Form::<Post>::new().components((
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
        let form = Form::<Post>::new().components((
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
    fn a_create_applies_defaults_before_the_conditions() {
        let locked = Form::<Post>::new().components((
            Select::new(Post::BODY)
                .options([("open", "Open"), ("locked", "Locked")])
                .default("locked"),
            TextInput::new(Post::TITLE).disabled_when(field(Post::BODY).eq("locked")),
        ));
        assert_eq!(
            validated(&locked, Operation::Create, json!({ "title": "Sneaked in" })),
            Ok(json!({ "body": "locked" })),
            "the default locks the title, as it does on the create page"
        );
        assert_eq!(
            validated(&locked, Operation::Create, json!({ "body": "open", "title": "Hello" })),
            Ok(json!({ "body": "open", "title": "Hello" }))
        );
        assert_eq!(
            validated(&locked, Operation::Edit, json!({ "title": "Hello" })),
            Ok(json!({ "title": "Hello" })),
            "an edit doesn't default what it leaves out"
        );

        let published = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED).default(true),
            DateTimePicker::new(Post::PUBLISHED_AT).required_when(field(Post::PUBLISHED).is_true()),
        ));
        assert_eq!(
            validated(&published, Operation::Create, json!({})),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            validated(
                &published,
                Operation::Create,
                json!({ "published_at": "2026-12-02T10:00:00Z" })
            ),
            Ok(json!({ "published": true, "published_at": "2026-12-02T10:00:00Z" }))
        );
        assert_eq!(
            validated(&published, Operation::Create, json!({ "published": false })),
            Ok(json!({ "published": false }))
        );
    }

    #[test]
    fn an_edit_applies_the_records_values_before_the_conditions() {
        let form = Form::<Post>::new().components((
            Select::new(Post::BODY)
                .options([("open", "Open"), ("locked", "Locked")])
                .default("open"),
            TextInput::new(Post::TITLE).disabled_when(field(Post::BODY).eq("locked")),
            Toggle::new(Post::PUBLISHED),
            DateTimePicker::new(Post::PUBLISHED_AT).required_when(field(Post::PUBLISHED).is_true()),
        ));
        let edit = |value, record| match ready(form.validate(
            Operation::Edit,
            input(value),
            Some(&input(record)),
            no_unique,
        )) {
            Ok(written) => Ok(Value::Object(written)),
            Err(error) => Err(error
                .downcast_ref::<InvalidInput>()
                .expect("an error bag")
                .errors()
                .keys()
                .cloned()
                .collect::<Vec<_>>()),
        };
        let locked = json!({ "body": "locked", "title": "Kept", "published": false, "published_at": null });
        assert_eq!(
            edit(json!({ "title": "Sneaked in" }), locked.clone()),
            Ok(json!({})),
            "the stored value locks the title, and isn't written back"
        );
        assert_eq!(
            edit(json!({ "body": "open", "title": "Hello" }), locked),
            Ok(json!({ "body": "open", "title": "Hello" })),
            "a submitted value wins over the stored one"
        );
        let published = json!({ "body": "open", "title": "Live", "published": true, "published_at": null });
        assert_eq!(
            edit(json!({ "title": "Live" }), published.clone()),
            Err(vec!["published_at".to_owned()])
        );
        assert_eq!(
            edit(
                json!({ "title": "Live", "published_at": "2026-12-02T10:00:00Z" }),
                published
            ),
            Ok(json!({ "title": "Live", "published_at": "2026-12-02T10:00:00Z" }))
        );
        assert_eq!(
            ready(form.validate(
                Operation::Create,
                Map::new(),
                Some(&input(json!({ "body": "locked" }))),
                no_unique
            ))
            .map(Value::Object)
            .unwrap(),
            json!({ "body": "open", "published": false }),
            "a create starts from the defaults"
        );
    }

    #[test]
    fn a_create_with_conditions_that_never_settle_is_rejected() {
        let form = Form::<Post>::new().components((
            Select::new(Post::BODY).options([("a", "A")]).default("a"),
            TextInput::new(Post::TITLE).hidden_when(field(Post::TITLE).filled()),
        ));
        assert_eq!(
            validated(&form, Operation::Create, json!({ "title": "Hello" })),
            Err(vec!["title".to_owned()])
        );
        assert_eq!(form.check(&[]), Err(SchemaError::ConditionCycle(vec!["title"])));
    }

    #[test]
    fn numeric_and_integer_accept_numbers_as_text() {
        let form = Form::<Post>::new().components((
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
        let form = Form::<Post>::new().components((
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
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE).required().unique(),));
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
        is_send(form.validate(Operation::Edit, Map::new(), None, |_| Rule::alpha()));
        let written = ready(form.validate(
            Operation::Create,
            input(json!({ "title": "Hello", "secret": "hunter22", "id": 7 })),
            None,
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
            None,
            no_unique,
        ))
        .unwrap();
        assert_eq!(Value::Object(edited), json!({ "title": "Hello" }));

        let error =
            ready(form.validate(Operation::Create, input(json!({ "title": "" })), None, no_unique)).unwrap_err();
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
        let form = Form::<Post>::new().components((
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
        let defaulted = Form::<Post>::new().components((TextInput::new(Post::TITLE).default("Untitled"),));
        assert_eq!(defaulted.check(&required), Ok(()));
        let conditional = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .disabled_when(field(Post::BODY).filled()),
            TextInput::new(Post::SECRET)
                .required()
                .required_when(field(Post::BODY).filled()),
        ));
        assert_eq!(conditional.check(&required).unwrap_err().fields(), ["title"]);
        let cycle = Form::<Post>::new().components((
            TextInput::new(Post::TITLE)
                .required()
                .visible_when(field(Post::BODY).filled()),
            Textarea::new(Post::BODY).disabled_when(field(Post::TITLE).eq("Locked")),
        ));
        let error = cycle.check(&required).unwrap_err();
        assert_eq!(error, SchemaError::ConditionCycle(vec!["title", "body"]));
        assert_eq!(
            error.to_string(),
            "the conditions that hide or disable `title`, `body` read one another in a cycle (`title` → `body` → \
             `title`), so the form could never settle which fields it submits: a field's `visible_when`, \
             `hidden_when` and `disabled_when` can't read the field itself, nor a field whose own conditions read it"
        );
        let unchecked =
            Form::<Post>::new().components((TextInput::new(Post::TITLE), DateTimePicker::new(Post::CREATED_AT)));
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
                .components((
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
