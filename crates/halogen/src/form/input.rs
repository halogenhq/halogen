//! The write path of a form: which values an operation may write, and how each decodes into its
//! column's type. `#[halogen::resource]` calls the model's typed setter with each decoded value.

use laravel::hash::{MAX_PASSWORD_BYTES, Password, PasswordHash};
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, Rule, Rules};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::{Form, Operation};

/// A column type that a form field can write, and the type its JSON input decodes into, which the
/// model's setter for the column accepts.
#[diagnostic::on_unimplemented(
    message = "a form can't write a column of type `{Self}`",
    label = "Halogen doesn't know how to decode input for this column",
    note = "implement `halogen::form::FormValue` for the column's type to decode its JSON input"
)]
pub trait FormValue: Send + 'static {
    type Input: Send + 'static;

    /// Whether the column takes `null`: it is an `Option`.
    const NULLABLE: bool = false;

    /// `None` when the value isn't a valid input for the column.
    fn decode(value: Value) -> Option<Self::Input>;
}

fn deserialize<T: DeserializeOwned>(value: Value) -> Option<T> {
    serde_json::from_value(value).ok()
}

impl FormValue for String {
    type Input = String;

    fn decode(value: Value) -> Option<String> {
        deserialize(value)
    }
}

impl FormValue for bool {
    type Input = bool;

    fn decode(value: Value) -> Option<bool> {
        deserialize(value)
    }
}

impl FormValue for Timestamp {
    type Input = Timestamp;

    fn decode(value: Value) -> Option<Timestamp> {
        deserialize(value)
    }
}

/// Numbers also decode from numeric strings, which is what a `<select>` sends.
macro_rules! numbers {
    ($($ty:ty),* $(,)?) => {
        $(impl FormValue for $ty {
            type Input = $ty;

            fn decode(value: Value) -> Option<$ty> {
                match value {
                    Value::String(text) => text.trim().parse().ok(),
                    value => deserialize(value),
                }
            }
        })*
    };
}

numbers!(i16, i32, i64);

/// As the integers, except that "NaN" and "inf", which parse as floats, are invalid.
macro_rules! floats {
    ($($ty:ty),* $(,)?) => {
        $(impl FormValue for $ty {
            type Input = $ty;

            fn decode(value: Value) -> Option<$ty> {
                let number: $ty = match value {
                    Value::String(text) => text.trim().parse().ok()?,
                    value => deserialize(value)?,
                };
                number.is_finite().then_some(number)
            }
        })*
    };
}

floats!(f32, f64);

/// The form sends the plaintext, and the column's setter hashes it. A password bcrypt can't hash is
/// a field error here, because the setter's error names no field.
impl FormValue for PasswordHash {
    type Input = Password;

    fn decode(value: Value) -> Option<Password> {
        deserialize::<Password>(value).filter(|password| password.as_str().len() <= MAX_PASSWORD_BYTES)
    }
}

/// `null` clears the column.
impl<T: FormValue> FormValue for Option<T> {
    type Input = Option<T::Input>;

    const NULLABLE: bool = true;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Null => Some(None),
            value => T::decode(value).map(Some),
        }
    }
}

/// The input of one create or update: only the values the form lets the operation write, decoded
/// field by field. A value that doesn't decode is a field error, reported by [`finish`](Self::finish)
/// before anything is written.
#[derive(Debug)]
pub struct FormInput {
    values: Map<String, Value>,
    errors: InvalidInput,
}

impl FormInput {
    /// Keeps only the fields in `writable`. Every other key is dropped.
    pub fn new(mut values: Map<String, Value>, writable: &[&str]) -> Self {
        values.retain(|field, _| writable.contains(&field.as_str()));
        Self {
            values,
            errors: InvalidInput::new(),
        }
    }

    /// Validates `input` and keeps what `operation` writes.
    ///
    /// The input is the one [`Form::validate`] checks, and the rules are `rules`, then the form's
    /// own (see [`Form::rules`], which `unique` is for). On create, a field whose column is in
    /// `required_on_create` is also required, because the insert would fail without it.
    pub async fn validate<M: 'static, R: Into<Rule>>(
        form: &Form<M>,
        operation: Operation,
        input: Map<String, Value>,
        rules: Rules,
        required_on_create: &[&str],
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<Self> {
        let input = form.prepare(operation, input);
        let rules = form
            .fields()
            .filter(|field| {
                operation == Operation::Create
                    && !field.is_hidden_on(operation)
                    && !field.is_required_on(operation)
                    && required_on_create.contains(&field.name())
            })
            .fold(rules, |rules, field| rules.field(field.name(), [Rule::required()]));
        form.extend_rules(rules, operation, unique).validate(&input).await?;
        Ok(Self::new(input, &form.writable(operation)))
    }

    /// The decoded value of `field`. `None` when it wasn't sent, or when it doesn't decode, which
    /// records a field error.
    pub fn take<T: FormValue>(&mut self, field: &str) -> Option<T::Input> {
        let input = T::decode(self.values.remove(field)?);
        if input.is_none() {
            self.errors.add(field, format!("The {field} field is invalid."));
        }
        input
    }

    /// Fails with the field errors, if any value didn't decode.
    pub fn finish(self) -> laravel::Result<()> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn input(value: Value, writable: &[&str]) -> FormInput {
        let Value::Object(values) = value else { unreachable!() };
        FormInput::new(values, writable)
    }

    #[test]
    fn only_writable_fields_are_taken() {
        let mut form = input(json!({ "title": "A", "slug": "evil" }), &["title"]);
        assert_eq!(form.take::<String>("title").as_deref(), Some("A"));
        assert_eq!(form.take::<String>("slug"), None);
        assert!(form.finish().is_ok());
    }

    #[test]
    fn null_decodes_only_for_nullable_columns() {
        let mut form = input(json!({ "body": null, "title": null }), &["body", "title"]);
        assert_eq!(form.take::<Option<String>>("body"), Some(None));
        assert_eq!(form.take::<String>("title"), None);
        let error = form.finish().unwrap_err();
        assert_eq!(error.status(), laravel::http::StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error.to_string(), "The title field is invalid.");
    }

    #[test]
    fn numbers_decode_from_numbers_and_numeric_strings() {
        let mut form = input(json!({ "a": 7, "b": "8", "c": "x", "d": 1.5 }), &["a", "b", "c", "d"]);
        assert_eq!(form.take::<i64>("a"), Some(7));
        assert_eq!(form.take::<Option<i32>>("b"), Some(Some(8)));
        assert_eq!(form.take::<i64>("c"), None);
        assert_eq!(form.take::<f64>("d"), Some(1.5));
        assert!(form.finish().is_err());

        let mut form = input(json!({ "a": " 2.5 ", "b": "-1e3" }), &["a", "b"]);
        assert_eq!(form.take::<f32>("a"), Some(2.5));
        assert_eq!(form.take::<Option<f64>>("b"), Some(Some(-1000.0)));
        assert!(form.finish().is_ok());
    }

    #[test]
    fn floats_are_finite() {
        for text in ["NaN", "nan", "inf", "-inf", "infinity", "1e999"] {
            let mut form = input(json!({ "a": text, "b": text }), &["a", "b"]);
            assert_eq!(form.take::<f64>("a"), None, "{text}");
            assert_eq!(form.take::<Option<f32>>("b"), None, "{text}");
            assert!(form.finish().is_err());
        }
    }

    #[test]
    fn options_are_nullable() {
        const { assert!(<Option<i64> as FormValue>::NULLABLE) };
        const { assert!(!<i64 as FormValue>::NULLABLE) };
        const { assert!(!<PasswordHash as FormValue>::NULLABLE) };
    }

    #[test]
    fn a_password_too_long_to_hash_is_a_field_error() {
        let longest = "a".repeat(MAX_PASSWORD_BYTES);
        let mut form = input(json!({ "ok": longest, "long": format!("{longest}a") }), &["ok", "long"]);
        assert!(form.take::<PasswordHash>("ok").is_some());
        assert!(form.take::<PasswordHash>("long").is_none());
        assert!(form.finish().is_err());
    }

    #[test]
    fn a_timestamp_needs_an_offset() {
        for (raw, decodes) in [
            ("2026-12-02T10:00:00Z", true),
            ("2026-12-02T10:00:00+07:00", true),
            ("2026-12-02T10:00", false),
        ] {
            let mut form = input(json!({ "at": raw }), &["at"]);
            assert_eq!(form.take::<Option<Timestamp>>("at").is_some(), decodes, "{raw}");
        }
    }
}
