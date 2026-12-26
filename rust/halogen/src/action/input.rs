use std::marker::PhantomData;

use laravel::validation::InvalidInput;
use schemars::Schema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::ModelColumn;
use crate::form::json_schema;

/// What an action's modal collects, which its `handle` receives, or an item of a
/// [`Repeater`](crate::form::Repeater). Derive it on a struct with named fields, beside serde's
/// derives:
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct PublishInput {
///     pub published_at: Option<Timestamp>,
/// }
/// ```
///
/// The derive gives the struct a typed key per field, such as `PublishInput::published_at`, which
/// the modal's fields take as their column: `DateTimePicker::new(PublishInput::published_at)`. The
/// input is `Serialize` and `DeserializeOwned` so that a queued action can carry it. An action
/// without a modal takes `()`. The derive also implements [`FormValue`](crate::form::FormValue),
/// which decodes a repeater's item from its values as `decode` does.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't the input of a form",
    label = "derive `halogen::Input` for it",
    note = "add `#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]` to `{Self}`, or use `()` for no input"
)]
pub trait Input: Serialize + DeserializeOwned + Send + 'static {
    /// Decodes the modal's validated values: [normalizes](Self::normalize) them, and then
    /// deserializes the struct, so that its serde attributes, such as `#[serde(default)]`, apply. A
    /// value that isn't valid for its field is that field's error, a `422`, and a payload that still
    /// doesn't fit the struct a `400`.
    fn decode(mut values: Map<String, Value>) -> laravel::Result<Self> {
        let mut errors = InvalidInput::new();
        Self::normalize(&mut values, &mut errors);
        if !errors.is_empty() {
            return Err(errors.into());
        }
        serde_json::from_value(Value::Object(values))
            .map_err(|_| laravel::abort_with(400, "The action's input is invalid."))
    }

    /// Brings each field's value in `values` to the one that its type deserializes from, under the
    /// name that serde reads it by, and adds an invalid one to `errors`. The derive's does so with
    /// [`normalize_input`], for the fields of the inputs that it flattens too; the default leaves them.
    fn normalize(values: &mut Map<String, Value>, errors: &mut InvalidInput) {
        let _ = (values, errors);
    }

    /// `values` as the form sends them, from a query string, whose values are all text, such as the
    /// dashboard's filters. The derive reads each field's value as its type's
    /// [`FormValue::from_query`](crate::form::FormValue::from_query) does; the default leaves them.
    fn from_query(values: Map<String, Value>) -> Map<String, Value> {
        values
    }

    /// The JSON Schema 2020-12 of the values that [`decode`](Self::decode) takes: the derive's is an
    /// object of the fields, each by its type's
    /// [`FormValue::json_schema`](crate::form::FormValue::json_schema), requiring those that serde
    /// can't leave out, and closed to any other. Any object by default.
    fn json_schema() -> Schema {
        json_schema::schema(serde_json::json!({ "type": "object" }))
    }
}

impl Input for () {
    fn decode(_values: Map<String, Value>) -> laravel::Result<Self> {
        Ok(())
    }

    fn json_schema() -> Schema {
        json_schema::object(Map::new(), Vec::new(), true)
    }
}

/// The JSON Schema of a derived input: an object of `fields`, each its name, its schema and whether
/// the input requires it, closed to any other.
pub fn input_json_schema(fields: Vec<(&'static str, Schema, bool)>) -> Schema {
    let required = fields
        .iter()
        .filter(|(_, _, required)| *required)
        .map(|(name, ..)| *name)
        .collect();
    let properties = fields
        .into_iter()
        .map(|(name, schema, _)| (name.to_owned(), schema.to_value()))
        .collect();
    json_schema::object(properties, required, true)
}

/// A typed key of the input `S`, such as `PublishInput::published_at`, which `#[derive(halogen::Input)]`
/// declares for each field, and which the fields of an action's modal or a repeater's items take as
/// their column.
pub struct InputField<S, T> {
    name: &'static str,
    input: PhantomData<fn() -> (S, T)>,
}

impl<S, T> std::fmt::Debug for InputField<S, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InputField")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl<S, T> InputField<S, T> {
    /// The key of the input's field `name`.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            input: PhantomData,
        }
    }
}

impl<S, T> Clone for InputField<S, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S, T> Copy for InputField<S, T> {}

/// The model `M` whose forms take the keys of the input `Self` as their columns: the input itself,
/// for an action's modal, a schema page or a repeater's item, and the model of a resource whose
/// extra inputs it holds, which `#[halogen::resource(.., input = PostInput)]` declares. A trait of
/// the input rather than of its keys, so that a resource declares it wherever its model lives.
pub trait InputOf<M> {
    /// Whether the input's keys are extra inputs of `M`'s forms, which no column of `M` holds.
    const IS_EXTRA_INPUT: bool = true;
}

impl<S> InputOf<S> for S {
    const IS_EXTRA_INPUT: bool = false;
}

impl<S: InputOf<M>, T: 'static, M> ModelColumn<M> for InputField<S, T> {
    type Value = T;

    fn name(&self) -> &'static str {
        self.name
    }

    fn is_extra_input(&self) -> bool {
        S::IS_EXTRA_INPUT
    }
}

/// How a field's value is brought to the value its type deserializes from, as a form field writes
/// it: a number from a numeric string, which a select sends, for instance. `None` when the value is
/// invalid for the field.
pub type Normalize = fn(Value) -> Option<Value>;

/// Normalizes each of `fields` in `values`, and adds one whose value isn't valid for it to `errors`.
pub fn normalize_input(
    values: &mut Map<String, Value>,
    fields: &[(&'static str, Normalize)],
    errors: &mut InvalidInput,
) {
    for &(name, normalize) in fields {
        let Some(value) = values.remove(name) else {
            continue;
        };
        match normalize(value) {
            Some(value) => {
                values.insert(name.to_owned(), value);
            }
            None => {
                errors.add(name, format!("The {} field is invalid.", name.replace('_', " ")));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::form::FormValue;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Assign {
        user_id: i64,
        #[serde(default)]
        note: Option<String>,
    }

    impl Input for Assign {
        fn normalize(values: &mut Map<String, Value>, errors: &mut InvalidInput) {
            let user_id: Normalize = |value| serde_json::to_value(<i64 as FormValue>::decode(value)?).ok();
            normalize_input(values, &[("user_id", user_id)], errors);
        }
    }

    fn values(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    #[test]
    fn fields_decode_as_their_form_fields_write_them() {
        let input = Assign::decode(values(json!({ "user_id": "7" }))).unwrap();
        assert_eq!(input, Assign { user_id: 7, note: None });
    }

    #[test]
    fn an_invalid_field_is_a_field_error() {
        let error = Assign::decode(values(json!({ "user_id": "seven" }))).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        assert_eq!(error.to_string(), "The user id field is invalid.");
    }

    #[test]
    fn an_input_that_does_not_fit_the_struct_is_a_bad_request() {
        let error = Assign::decode(values(json!({}))).unwrap_err();
        assert_eq!(error.status().as_u16(), 400);
    }

    #[test]
    fn input_fields_are_typed_keys() {
        const NOTE: InputField<Assign, Option<String>> = InputField::new("note");
        assert_eq!(ModelColumn::<Assign>::name(&NOTE), "note");
    }
}
