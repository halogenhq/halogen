//! The part of the S4 write path that lives in the `halogen` crate. It must build without
//! laravel-rust's `database` feature, so it never names `laravel::model` items such as `Column`
//! or `FillValue`. Those bounds are checked in the macro-generated code in the host crate.

use laravel::hash::{MAX_PASSWORD_BYTES, Password, PasswordHash};
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// A column type that a form field can write, and how its JSON input decodes.
///
/// The generated code infers `Self` from `Column<M, Self>` and passes the decoded `Input` to the
/// model's typed setter, so `Input: FillValue<Self>` is checked there.
pub trait FormValue: Send + 'static {
    type Input: Send + 'static;

    /// `None` when the value isn't a valid input.
    fn decode(value: Value) -> Option<Self::Input>;
}

fn deserialize<T: DeserializeOwned>(value: Value) -> Option<T> {
    serde_json::from_value(value).ok()
}

macro_rules! decodes_as_itself {
    ($($ty:ty),* $(,)?) => {
        $(impl FormValue for $ty {
            type Input = $ty;

            fn decode(value: Value) -> Option<$ty> {
                deserialize(value)
            }
        })*
    };
}

decodes_as_itself!(String, bool, i16, i32, i64, f32, f64, Timestamp);

/// The form sends the plain password. `Password` deserializes from a string, and the column's
/// setter hashes it. `PasswordHash` has no `Deserialize`, so a missing impl fails to compile
/// rather than storing plaintext. A password bcrypt can't hash is a field error here, because
/// the setter would fail with a 422 that names no field.
impl FormValue for PasswordHash {
    type Input = Password;

    fn decode(value: Value) -> Option<Password> {
        deserialize::<Password>(value).filter(|password| password.as_str().len() <= MAX_PASSWORD_BYTES)
    }
}

/// `null` clears the column. Any other value decodes as the inner type does.
impl<T: FormValue> FormValue for Option<T> {
    type Input = Option<T::Input>;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Null => Some(None),
            value => T::decode(value).map(Some),
        }
    }
}

/// What a builder such as `TextInput::make` can know about a `laravel::model::Column<M, T>`
/// without naming it. The host implements it, once per model: `impl<T> ModelColumn<Post> for
/// Column<Post, T>` is allowed by the orphan rule because `Post` is local there.
pub trait ModelColumn<M>: Copy + Send + Sync + 'static {
    type Value;

    fn name(&self) -> &'static str;
}

/// A text field bound to a `String` column. Only the column's name and type reach this crate.
pub struct TextInput {
    pub name: &'static str,
}

impl TextInput {
    pub fn make<M, C: ModelColumn<M, Value = String>>(column: C) -> Self {
        Self { name: column.name() }
    }
}

/// The submitted values of one form, consumed field by field, and the decoding errors found.
#[derive(Debug)]
pub struct FormInput {
    values: Map<String, Value>,
    errors: InvalidInput,
}

impl FormInput {
    /// Keeps only the fields that the built form lets this operation write (visible, not
    /// disabled), so a value sent for any other column is ignored.
    pub fn new(mut values: Map<String, Value>, writable: &[&str]) -> Self {
        values.retain(|field, _| writable.contains(&field.as_str()));
        Self {
            values,
            errors: InvalidInput::new(),
        }
    }

    /// Decodes the value sent for `field` as the input of a `T` column. `None` when the field
    /// wasn't sent, so the column keeps its value (or its default on create), or when it doesn't
    /// decode, which records a field error.
    pub fn take<T: FormValue>(&mut self, field: &str) -> Option<T::Input> {
        let input = T::decode(self.values.remove(field)?);
        if input.is_none() {
            self.errors.add(field, format!("The {field} field is invalid."));
        }
        input
    }

    /// Fails with the field errors, which Laravel turns into a redirect back or a 422.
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
    use super::*;
    use serde_json::json;

    fn form(value: Value, writable: &[&str]) -> FormInput {
        let Value::Object(values) = value else { unreachable!() };
        FormInput::new(values, writable)
    }

    #[test]
    fn only_writable_fields_are_taken() {
        let mut form = form(json!({ "title": "A", "slug": "evil" }), &["title"]);

        assert_eq!(form.take::<String>("title").as_deref(), Some("A"));
        assert_eq!(form.take::<String>("slug"), None);
        assert!(form.finish().is_ok());
    }

    #[test]
    fn null_decodes_only_for_nullable_columns() {
        let mut form = form(json!({ "body": null, "title": null }), &["body", "title"]);

        assert_eq!(form.take::<Option<String>>("body"), Some(None));
        assert_eq!(form.take::<String>("title"), None);
        assert!(form.finish().is_err());
    }

    #[test]
    fn a_password_too_long_to_hash_is_a_field_error() {
        let longest = "a".repeat(MAX_PASSWORD_BYTES);
        let mut form = form(json!({ "ok": longest, "long": format!("{longest}a") }), &["ok", "long"]);

        assert!(form.take::<PasswordHash>("ok").is_some());
        assert!(form.take::<PasswordHash>("long").is_none());
        assert!(form.finish().is_err());
    }

    /// `<input type="datetime-local">` sends no offset, so the renderer must send RFC 3339, or
    /// Halogen's `FormValue for Timestamp` must decode local times in the app's timezone.
    #[test]
    fn a_timestamp_needs_an_offset() {
        for (raw, decodes) in [
            ("2026-12-02T10:00:00Z", true),
            ("2026-12-02T10:00:00+07:00", true),
            ("2026-12-02T10:00", false),
            ("2026-12-02 10:00:00", false),
        ] {
            let mut form = form(json!({ "at": raw }), &["at"]);
            assert_eq!(form.take::<Option<Timestamp>>("at").is_some(), decodes, "{raw}");
        }
    }
}
