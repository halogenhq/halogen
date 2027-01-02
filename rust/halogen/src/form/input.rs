use std::collections::{BTreeMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use laravel::db::Json;
use laravel::hash::{MAX_PASSWORD_BYTES, Password, PasswordHash};
use laravel::model::{Morph, MorphType};
use laravel::numeric::Decimal;
use laravel::str::{Ulid, Uuid};
use laravel::time::{Timestamp, civil};
use laravel::validation::{InvalidInput, Rule, Rules};
use schemars::Schema;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::fields::file_upload::{StoredFiles, UploadTarget, store_files};
use super::fields::relation::{add_invalid_choice, attached};
use super::fields::repeater::{item_fields, item_fields_of_page};
use super::fields::repeater_relationship::ItemKeys;
use super::item_passwords::ItemPasswords;
use super::json_schema::{ULID, array_of, nullable, schema, string_matching, string_of};
use super::state::Reach;
use super::{Field, FormData, FormSpec, Operation, Written, fields_of_page};
use crate::Resource;
use crate::accounts::confirmation;
use crate::accounts::current_password::CurrentPasswordCheck;
use crate::form::Wording;
use crate::form::with_attribute;
use crate::form::word;
use crate::http::precognition::Precognition;
use crate::resource::{ErasedRecord, RecordOptions, Write};
use crate::schema::FormStatePatch;
use crate::table::option_text;

/// A column type that a form field can write, and the type its JSON input decodes into, which the
/// model's setter for the column accepts.
#[diagnostic::on_unimplemented(
    message = "a form can't write a column of type `{Self}`",
    label = "Halogen doesn't know how to decode input for this column",
    note = "implement `halogen::form::FormValue` for the column's type to decode its JSON input"
)]
pub trait FormValue: Send + 'static {
    /// What the field's JSON input decodes into, before it becomes the column's value.
    type Input: Send + 'static;

    /// Whether the column takes `null`: it is an `Option`.
    const NULLABLE: bool = false;

    /// Whether the column holds a list, such as `Json<Vec<String>>`, which a multiple select writes.
    /// A list type also implements [`List`].
    const LIST: bool = false;

    /// `None` when the value isn't a valid input for the column.
    fn decode(value: Value) -> Option<Self::Input>;

    /// The JSON that a form sends for `input`, which [`decode`](Self::decode) reads back. Tests send
    /// it through [`FormData`](crate::testing::FormData).
    fn encode(input: Self::Input) -> Value;

    /// `value` as the form sends it, from a query string, whose values are all text, such as the
    /// dashboard's filters: `"true"` for a boolean, `"5"` for a number, and a single value for a list.
    /// Text that isn't one is left for [`decode`](Self::decode) to reject.
    fn from_query(value: Value) -> Value {
        value
    }

    /// The JSON Schema 2020-12 of the JSON that [`decode`](Self::decode) takes and
    /// [`encode`](Self::encode) sends, which a client that writes without the panel's pages, such as
    /// an MCP client, fills in. Any value by default.
    fn json_schema() -> Schema {
        Schema::from(true)
    }
}

/// A column type that holds a list: a JSON column such as `Json<Vec<String>>`, or a `Vec`, or an
/// `Option` of one. A multiple select, a checkbox list and a file upload of many files write it,
/// `TextColumn::list` shows its items one per line, `ImageColumn::stacked` overlaps its images and
/// an expression's `count_gt` counts its items.
#[diagnostic::on_unimplemented(
    message = "a list modifier can't take a column of type `{Self}`",
    label = "this column isn't a list",
    note = "`Select::multiple`, `CheckboxList::new`, `FileUpload::reorderable`, `TextColumn::list`, `ImageColumn::stacked` and `count_gt` take a list column, such as `Json<Vec<String>>`; drop them to show one value"
)]
pub trait List: FormValue {}

fn deserialize<T: DeserializeOwned>(value: Value) -> Option<T> {
    serde_json::from_value(value).ok()
}

// JavaScript's `Number.MAX_SAFE_INTEGER`.
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// `value` as the browser receives it: an integer that a JavaScript number can't hold exactly, past
/// `Number.MAX_SAFE_INTEGER` either way, becomes its text, which Halogen's decoders read back (D1).
/// The values of arrays and objects are converted too, and every other value stays as it is.
pub fn to_wire(value: Value) -> Value {
    match value {
        Value::Number(number)
            if number.as_u64().or(number.as_i64().map(i64::unsigned_abs)) > Some(MAX_SAFE_INTEGER) =>
        {
            Value::String(number.to_string())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(to_wire).collect()),
        Value::Object(entries) => {
            Value::Object(entries.into_iter().map(|(key, value)| (key, to_wire(value))).collect())
        }
        value => value,
    }
}

impl FormValue for String {
    type Input = String;

    fn decode(value: Value) -> Option<String> {
        deserialize(value)
    }

    fn encode(input: String) -> Value {
        Value::String(input)
    }

    fn json_schema() -> Schema {
        schema(json!({ "type": "string" }))
    }
}

impl FormValue for bool {
    type Input = bool;

    fn decode(value: Value) -> Option<bool> {
        deserialize(value)
    }

    fn encode(input: bool) -> Value {
        Value::Bool(input)
    }

    fn json_schema() -> Schema {
        schema(json!({ "type": "boolean" }))
    }

    fn from_query(value: Value) -> Value {
        match value.as_str() {
            Some("true" | "1") => Value::Bool(true),
            Some("false" | "0") => Value::Bool(false),
            _ => value,
        }
    }
}

impl FormValue for Timestamp {
    type Input = Timestamp;

    fn decode(value: Value) -> Option<Timestamp> {
        deserialize(value)
    }

    fn encode(input: Timestamp) -> Value {
        Value::String(input.to_string())
    }

    /// RFC 3339 with an offset, such as `2026-10-05T19:30:00Z`.
    fn json_schema() -> Schema {
        string_of("date-time")
    }
}

// A `<select>` sends numeric strings, and so does `to_wire` for an integer past `Number.MAX_SAFE_INTEGER`.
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

            fn encode(input: $ty) -> Value {
                to_wire(input.into())
            }

            fn from_query(value: Value) -> Value {
                match Self::decode(value.clone()) {
                    Some(number) if value.is_string() => Self::encode(number),
                    _ => value,
                }
            }

            /// An integer within the type's bounds, those that a JavaScript number holds exactly.
            fn json_schema() -> Schema {
                let mut integer = json!({ "type": "integer" });
                let (min, max) = (<$ty>::MIN as i128, <$ty>::MAX as i128);
                for (keyword, bound) in [("minimum", min), ("maximum", max)] {
                    if bound.unsigned_abs() <= u128::from(MAX_SAFE_INTEGER) {
                        integer[keyword] = json!(bound as i64);
                    }
                }
                schema(integer)
            }
        })*
    };
}

numbers!(i8, i16, i32, i64, u8, u16, u32, u64, usize);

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

            fn encode(input: $ty) -> Value {
                input.into()
            }

            fn from_query(value: Value) -> Value {
                match Self::decode(value.clone()) {
                    Some(number) if value.is_string() => number.into(),
                    _ => value,
                }
            }

            fn json_schema() -> Schema {
                schema(json!({ "type": "number" }))
            }
        })*
    };
}

floats!(f32, f64);

/// An exact decimal, sent as text so that no float rounds it on the way, such as `19.99`. A JSON
/// number decodes too, through its shortest text.
impl FormValue for Decimal {
    type Input = Decimal;

    fn decode(value: Value) -> Option<Decimal> {
        match value {
            Value::String(text) => text.trim().parse().ok(),
            value @ Value::Number(_) => deserialize(value),
            _ => None,
        }
    }

    fn encode(input: Decimal) -> Value {
        Value::String(input.to_string())
    }

    /// Its digits, as it sends them.
    fn json_schema() -> Schema {
        string_matching(r"-?[0-9]+(?:\.[0-9]+)?")
    }
}

macro_rules! texts {
    ($($ty:ty),* $(,)?) => {
        $(impl FormValue for $ty {
            type Input = $ty;

            fn decode(value: Value) -> Option<$ty> {
                value.as_str()?.trim().parse().ok()
            }

            fn encode(input: $ty) -> Value {
                Value::String(input.to_string())
            }

            fn json_schema() -> Schema {
                <$ty as TextSchema>::text_schema()
            }
        })*
    };
}

texts!(Uuid, Ulid, IpAddr, Ipv4Addr, Ipv6Addr);

trait TextSchema {
    fn text_schema() -> Schema;
}

impl TextSchema for Uuid {
    fn text_schema() -> Schema {
        string_of("uuid")
    }
}

impl TextSchema for Ulid {
    fn text_schema() -> Schema {
        string_matching(ULID)
    }
}

impl TextSchema for IpAddr {
    fn text_schema() -> Schema {
        schema(json!({ "type": "string", "anyOf": [{ "format": "ipv4" }, { "format": "ipv6" }] }))
    }
}

impl TextSchema for Ipv4Addr {
    fn text_schema() -> Schema {
        string_of("ipv4")
    }
}

impl TextSchema for Ipv6Addr {
    fn text_schema() -> Schema {
        string_of("ipv6")
    }
}

/// The form sends the plaintext, and the column's setter hashes it. A password bcrypt can't hash is
/// a field error here, because the setter's error names no field.
impl FormValue for PasswordHash {
    type Input = Password;

    fn decode(value: Value) -> Option<Password> {
        deserialize::<Password>(value).filter(|password| password.as_str().len() <= MAX_PASSWORD_BYTES)
    }

    fn encode(input: Password) -> Value {
        Value::String(input.as_str().to_owned())
    }

    /// The plaintext, which no read returns.
    fn json_schema() -> Schema {
        schema(json!({ "type": "string", "writeOnly": true }))
    }
}

/// A calendar date, sent as `YYYY-MM-DD`. No time zone applies to it.
impl FormValue for civil::Date {
    type Input = civil::Date;

    fn decode(value: Value) -> Option<civil::Date> {
        match value {
            Value::String(text) if is_date(&text) => text.parse().ok(),
            _ => None,
        }
    }

    fn encode(input: civil::Date) -> Value {
        Value::String(input.to_string())
    }

    fn json_schema() -> Schema {
        string_of("date")
    }
}

pub(crate) fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, byte)| {
            if i == 4 || i == 7 {
                *byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
}

/// A time of day, sent as `HH:MM` or `HH:MM:SS`, with a stored time's fraction of a second kept.
/// No time zone applies to it.
impl FormValue for civil::Time {
    type Input = civil::Time;

    fn decode(value: Value) -> Option<civil::Time> {
        match value {
            Value::String(text) if is_time(&text) => text.parse().ok(),
            _ => None,
        }
    }

    /// Whole seconds, as a time input sends.
    fn encode(input: civil::Time) -> Value {
        Value::String(input.strftime("%H:%M:%S").to_string())
    }

    /// What `is_time` takes, by a pattern: JSON Schema's `time` format requires an offset.
    fn json_schema() -> Schema {
        string_matching(TIME)
    }
}

/// A date and a time of day, sent as `YYYY-MM-DDTHH:MM` or `YYYY-MM-DDTHH:MM:SS`, with a stored
/// time's fraction of a second kept, which no time zone shifts: the wall time as it was picked.
impl FormValue for civil::DateTime {
    type Input = civil::DateTime;

    fn decode(value: Value) -> Option<civil::DateTime> {
        match value {
            Value::String(text)
                if text
                    .split_once('T')
                    .is_some_and(|(date, time)| is_date(date) && is_time(time)) =>
            {
                text.parse().ok()
            }
            _ => None,
        }
    }

    /// Whole seconds, as a date and time input sends.
    fn encode(input: civil::DateTime) -> Value {
        Value::String(input.strftime("%Y-%m-%dT%H:%M:%S").to_string())
    }

    /// A date and a time without an offset, which JSON Schema's `date-time` format requires.
    fn json_schema() -> Schema {
        string_matching(&format!("[0-9]{{4}}-[0-9]{{2}}-[0-9]{{2}}T{TIME}"))
    }
}

const TIME: &str = r"[0-9]{2}:[0-9]{2}(?::[0-9]{2}(?:\.[0-9]{1,9})?)?";

fn is_time(text: &str) -> bool {
    let (time, fraction) = text
        .split_once('.')
        .map_or((text, None), |(time, fraction)| (time, Some(fraction)));
    let bytes = time.as_bytes();
    let fraction_fits = fraction.is_none_or(|fraction| {
        bytes.len() == 8 && (1..=9).contains(&fraction.len()) && fraction.bytes().all(|byte| byte.is_ascii_digit())
    });
    matches!(bytes.len(), 5 | 8)
        && fraction_fits
        && bytes.iter().enumerate().all(|(i, byte)| {
            if i == 2 || i == 5 {
                *byte == b':'
            } else {
                byte.is_ascii_digit()
            }
        })
}

/// A JSON column that holds text by key, sent as a JSON object of strings.
impl FormValue for Json<BTreeMap<String, String>> {
    type Input = Json<BTreeMap<String, String>>;

    fn decode(value: Value) -> Option<Self::Input> {
        deserialize(value).map(Json)
    }

    fn encode(input: Self::Input) -> Value {
        Value::Object(
            input
                .0
                .into_iter()
                .map(|(key, text)| (key, Value::String(text)))
                .collect(),
        )
    }

    fn json_schema() -> Schema {
        schema(json!({ "type": "object", "additionalProperties": { "type": "string" } }))
    }
}

/// A JSON column that holds text by key as a list of `(key, value)` pairs, in the order that the user
/// gives them, sent as a JSON array of `[key, value]` arrays.
impl FormValue for Json<Vec<(String, String)>> {
    type Input = Json<Vec<(String, String)>>;

    fn decode(value: Value) -> Option<Self::Input> {
        deserialize(value).map(Json)
    }

    fn encode(input: Self::Input) -> Value {
        Value::Array(
            input
                .0
                .into_iter()
                .map(|(key, text)| Value::Array(vec![Value::String(key), Value::String(text)]))
                .collect(),
        )
    }

    fn json_schema() -> Schema {
        let text = json!({ "type": "string" });
        array_of(schema(
            json!({ "type": "array", "prefixItems": [text, text], "minItems": 2, "maxItems": 2 }),
        ))
    }
}

/// A JSON column of any JSON, such as a translatable field's map of content locales, sent as it is.
impl FormValue for Json<Value> {
    type Input = Json<Value>;

    fn decode(value: Value) -> Option<Self::Input> {
        Some(Json(value))
    }

    fn encode(input: Self::Input) -> Value {
        input.0
    }

    fn json_schema() -> Schema {
        schema(json!({ "type": "object" }))
    }
}

/// A JSON column of any JSON, such as a rich editor's TipTap document.
impl FormValue for Value {
    type Input = Value;

    fn decode(value: Value) -> Option<Self::Input> {
        Some(value)
    }

    fn encode(input: Self::Input) -> Value {
        input
    }
}

/// `null` clears the column.
/// The type column of a `#[morph_to]` relation, sent as the morph name of one of the models that the
/// enum `E` lists.
impl<E: Morph> FormValue for MorphType<E> {
    type Input = MorphType<E>;

    fn decode(value: Value) -> Option<MorphType<E>> {
        deserialize(value)
    }

    fn encode(input: MorphType<E>) -> Value {
        Value::String(input.name().to_owned())
    }

    fn json_schema() -> Schema {
        schema(json!({ "type": "string" }))
    }
}

impl<T: FormValue> FormValue for Option<T> {
    type Input = Option<T::Input>;

    const NULLABLE: bool = true;

    const LIST: bool = T::LIST;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Null => Some(None),
            value => T::decode(value).map(Some),
        }
    }

    fn encode(input: Self::Input) -> Value {
        input.map_or(Value::Null, T::encode)
    }

    /// An empty value, as a query string carries `null`, clears it.
    fn from_query(value: Value) -> Value {
        match value {
            Value::String(text) if text.is_empty() => Value::Null,
            value => T::from_query(value),
        }
    }

    fn json_schema() -> Schema {
        nullable(T::json_schema())
    }
}

/// A list sent as a JSON array, each item decoded as `T`.
impl<T: FormValue> FormValue for Vec<T> {
    type Input = Vec<T::Input>;

    const LIST: bool = true;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Array(items) => items.into_iter().map(T::decode).collect(),
            _ => None,
        }
    }

    fn encode(input: Self::Input) -> Value {
        Value::Array(input.into_iter().map(T::encode).collect())
    }

    /// A query string carries a list as `name[]=a&name[]=b`, and a single value as `name=a`.
    fn from_query(value: Value) -> Value {
        match value {
            Value::Array(items) => Value::Array(items.into_iter().map(T::from_query).collect()),
            Value::Null => Value::Null,
            item => Value::Array(vec![T::from_query(item)]),
        }
    }

    fn json_schema() -> Schema {
        array_of(T::json_schema())
    }
}

/// A JSON column that holds a list, as laravel-rust stores one.
impl<T: FormValue> FormValue for Json<Vec<T>> {
    type Input = Json<Vec<T::Input>>;

    const LIST: bool = true;

    fn decode(value: Value) -> Option<Self::Input> {
        Vec::<T>::decode(value).map(Json)
    }

    fn encode(input: Self::Input) -> Value {
        Vec::<T>::encode(input.0)
    }

    fn from_query(value: Value) -> Value {
        Vec::<T>::from_query(value)
    }

    fn json_schema() -> Schema {
        Vec::<T>::json_schema()
    }
}

/// A JSON column that holds a pair, such as a range slider's low and high ends, sent as a JSON array
/// of two values.
impl<T: FormValue> FormValue for Json<[T; 2]> {
    type Input = Json<[T::Input; 2]>;

    fn decode(value: Value) -> Option<Self::Input> {
        let Value::Array(items) = value else { return None };
        let [low, high] = <[Value; 2]>::try_from(items).ok()?;
        Some(Json([T::decode(low)?, T::decode(high)?]))
    }

    fn encode(input: Self::Input) -> Value {
        Value::Array(input.0.into_iter().map(T::encode).collect())
    }

    fn json_schema() -> Schema {
        let item = T::json_schema();
        schema(json!({ "type": "array", "prefixItems": [item, item], "minItems": 2, "maxItems": 2 }))
    }
}

impl<T: FormValue> List for Vec<T> {}
impl<T: FormValue> List for Json<Vec<T>> {}
impl<T: List> List for Option<T> {}

impl FormSpec {
    // Before anything reads them, so that a huge list can't hold a worker.
    pub(crate) fn check_lists_for_processing(
        &self,
        input: &Map<String, Value>,
        wording: &crate::form::Wording,
    ) -> laravel::Result<()> {
        let mut errors = InvalidInput::new();
        for field in self.fields() {
            let (Some(max), Some(Value::Array(values))) = (field.max_items_for_processing(), input.get(field.name()))
            else {
                continue;
            };
            if values.len() > max {
                let label = field.field_rules().attribute(&field.label());
                let message = wording.message("validation.too_many_items");
                errors.add(
                    field.name(),
                    with_attribute(&message, &label).replace(":max", &max.to_string()),
                );
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }
}

/// The input of one create or update: only the values the form lets the operation write, decoded
/// field by field. A value that doesn't decode is a field error, reported by [`finish`](Self::finish)
/// before anything is written.
#[derive(Debug)]
pub struct FormInput {
    values: Map<String, Value>,
    inputs: Map<String, Value>,
    errors: InvalidInput,
    // The records that the save created for the form's `#[belongs_to]` layouts, by relation, and the foreign keys
    // that take theirs.
    related: Vec<(&'static str, ErasedRecord<'static>)>,
    foreign_keys: Map<String, Value>,
    check: Option<Precognition>,
    // The message of a value that doesn't decode, in the request's locale.
    invalid: String,
}

impl FormInput {
    fn new(mut values: Map<String, Value>, writable: &[&str], inputs: &[&str]) -> Self {
        let extra = values
            .iter()
            .filter(|(field, _)| inputs.contains(&field.as_str()))
            .map(|(field, value)| (field.clone(), value.clone()))
            .collect();
        values.retain(|field, _| writable.contains(&field.as_str()));
        Self {
            inputs: extra,
            ..Self::of(values)
        }
    }

    /// The input of a write of `values` alone.
    pub(crate) fn of(values: Map<String, Value>) -> Self {
        Self {
            values,
            inputs: Map::new(),
            errors: InvalidInput::new(),
            related: Vec::new(),
            foreign_keys: Map::new(),
            check: None,
            invalid: Wording::english().message("validation.invalid"),
        }
    }

    /// The input of a resource without pages: `write`'s values, checked already, as the whole of the
    /// resource's input, which [`take_input`](Self::take_input) decodes.
    pub(crate) fn whole_input(write: Write) -> Self {
        let Write { values, check, .. } = write;
        Self {
            inputs: values,
            check,
            ..Self::of(Map::new())
        }
    }

    /// Validates the values of `user`'s `write` and keeps what `operation` writes.
    ///
    /// The fields' expressions are evaluated as the browser evaluates them, over the values the page
    /// would submit: on create, a field that the input leaves out has its `default`, and on edit,
    /// its value in `record`, the JSON of the record being edited. An edit that writes a part of the
    /// form, as a section's save does, leaves the other fields out, whose values in `record` the
    /// expressions read all the same. A field that the page shows
    /// disabled or read-only, that `user` may not see or change, or that an expression hides or
    /// disables, submits nothing: it is neither validated nor written, whatever the input holds, and
    /// the other fields' expressions read it as `null`. `required_when` requires a value. A blank
    /// value of a field that is only written when filled, such as a password, isn't written, and
    /// every other value is the one its field writes (see
    /// [`Field::dehydrate_state`](crate::form::Field::dehydrate_state)).
    ///
    /// The rules are `rules`, then those of every field the page shows, labelled as the form labels
    /// the field, and each item of a repeater is validated with its own fields' (see
    /// [`Repeater`](crate::form::Repeater)). `unique` builds the `unique` rule of a column, such as
    /// `Rule::unique(Post::slug).ignore(post.id)` for `"slug"`, which the resource builds over its
    /// model's typed column. On create, a field whose column is in `required_on_create` is also
    /// required, because the insert would fail without it. A row of an import writes its columns even
    /// where the page shows them disabled or read-only (see
    /// [`ImportAction`](crate::import::ImportAction)). Once they pass, a select whose options depend
    /// on other fields must choose among those of their values (see
    /// [`Select::options_with`](crate::form::Select::options_with)), and one whose options the server
    /// finds as the user types, values that it labels (see
    /// [`Select::search_results_with`](crate::form::Select::search_results_with)). The errors are the
    /// usual `422`: Laravel redirects an Inertia visit back with the error bag, and answers a JSON
    /// request with the errors.
    ///
    /// A Precognition request validates only the fields it names, and keeps only those (see
    /// [`stop_precognition`](Self::stop_precognition)). A create also writes the value that each
    /// [`Hidden::fill_on_create`](crate::form::Hidden::fill_on_create) gives for `user`, which no
    /// input holds. An edit of a record over which the form's
    /// [`disabled_when`](crate::form::Form::disabled_when) holds writes no field.
    ///
    /// A write that a [`SaveButton`](crate::form::SaveButton) sends has the button's values in place of
    /// its own. An unknown button is a `404`, and one that the page doesn't offer `user` a `403`.
    ///
    /// Each valid value then goes through its field's `mutate_dehydrated_state`, and on a Precognition
    /// request only those of the fields it validates. The values of the
    /// resource's extra inputs are kept apart, for [`take_input`](Self::take_input).
    #[expect(clippy::too_many_arguments, reason = "the generated write path passes each of them")]
    pub async fn validate<U: Send + Sync + 'static, R: Into<Rule>>(
        form: &FormSpec,
        operation: Operation,
        user: &U,
        write: Write,
        record: Option<&Map<String, Value>>,
        rules: Rules,
        required_on_create: &[&str],
        unique: impl FnMut(&'static str) -> R,
    ) -> laravel::Result<Self> {
        let mut access = match operation {
            Operation::Create => form.access(user).await?,
            Operation::Edit | Operation::View => form.field_access(user).await?,
        };
        if let Some(part) = write.part().filter(|_| operation == Operation::Edit) {
            access.leave_out_others(form, &part);
        }
        let imported = write.imported();
        let Write {
            values: mut input,
            check,
            button,
            ..
        } = write;
        let button = match &button {
            Some(name) => Some(form.save_button(name).ok_or_else(|| laravel::abort(404))?),
            None => None,
        };
        if operation == Operation::Edit {
            form.fill_translations(&mut input, record);
        }
        if operation == Operation::Edit && record.is_some_and(|record| form.is_disabled_for(record)) {
            access.lock_others(form, &[]);
        }
        let keys = ItemKeys::of(form, &input);
        let wording = crate::form::Wording::current().await;
        let lost = match (record, ItemPasswords::of(form.fields())?) {
            (Some(stored), Some(passwords)) => passwords.keep(&mut input, stored, &access, &wording),
            _ => InvalidInput::new(),
        };
        let open = match button {
            Some(button) => form.press(button, operation, &mut input, record, &access, &wording)?,
            None => HashSet::new(),
        };
        let confirms = check.is_none() && form.requires_confirmation(operation, &input, record, &access, &open);
        let (states, mut input) =
            form.resolve_with_open(operation, input, record, &access, &imported, &open, &wording)?;
        let rules = form
            .fields()
            .filter(|field| {
                operation == Operation::Create
                    && !field.is_hidden_on(operation)
                    && !states.is_excluded(field.name())
                    && !field.is_required_on(operation)
                    && required_on_create.contains(&field.name())
            })
            .fold(rules, |rules, field| {
                rules.field(field.name(), [field.field_rules().required(Some(&wording))])
            });
        let asked = |result| Precognition::asked(check.as_ref(), result);
        asked(
            form.validate_resolved(operation, &states, &mut input, &access, rules, unique)
                .await,
        )?;
        if !lost.is_empty() {
            asked(Err(lost.into()))?;
        }
        asked(form.check_dependent_options(operation, &input, &keys, record).await)?;
        asked(form.check_search_results(operation, &input, record).await)?;
        asked(form.check_new_tags(operation, &input, record, &access).await)?;
        // Each check spends one of the user's guesses, which typing mustn't.
        if check.is_none() {
            let shown = form.fields().filter(|field| {
                field.is_current_password() && !field.is_hidden_on(operation) && !states.is_excluded(field.name())
            });
            check_current_passwords(shown.collect(), user, &input).await?;
        }
        if confirms {
            confirmation::require_recent::<U>().await?;
        }
        let mut writable: Vec<&str> = form.writable(operation);
        for name in &imported {
            if !writable.contains(&name.as_str()) {
                writable.push(name);
            }
        }
        mutate_dehydrated(form, operation, &mut input, |field| {
            check.as_ref().is_none_or(|check| check.covers(field))
        })?;
        let inputs: Vec<&str> = form
            .fields()
            .filter(|field| field.is_extra_input())
            .map(|field| field.name())
            .collect();
        let mut input = Self::new(input, &writable, &inputs);
        input.invalid = wording.message("validation.invalid");
        if let Some(check) = &check {
            input.values.retain(|field, _| check.validates(field));
        }
        input.check = check;
        if operation == Operation::Create {
            for field in form.fields() {
                if let Some(value) = field.fill_on_create(user)? {
                    input.values.insert(field.name().to_owned(), value);
                }
            }
        }
        Ok(input)
    }

    /// Checks that each relationship field that the input writes chooses records that the field
    /// offers `user`: those of the related model's resource's query scope, as the field's
    /// `modify_query` narrows them, without the record being edited, whose route key is `except`, when
    /// the field ignores it, nor, in a tree, any record under it, and only for a user whom that
    /// resource allows to `view_any`, as its options are. `related` holds the resources of the
    /// related models, by field. A field without a
    /// resource in `related`, a null value, and on an update, the value that `record` already holds,
    /// aren't checked. A `#[belongs_to_many]` field's value is a list, whose keys that `record`
    /// doesn't link yet are checked with one query.
    ///
    /// A relationship select in a list's items, such as a story block's post, is checked item by
    /// item, against the resource of its related model, which `related` holds by model too. Without
    /// one, only a value that one of `record`'s items holds for the select already passes. Its errors
    /// go under the item's path, as `sections.2.data.post_id`.
    ///
    /// The key of a polymorphic relation is checked with its type, which a [`MorphToSelect`](super::MorphToSelect)
    /// writes beside it, against the resource of that type's model: a write that changes one of the two checks both.
    ///
    /// The errors are the usual `422`, with the `exists` rule's message, labelled as the form labels
    /// the field.
    pub async fn check_relationships<U: Sync + 'static>(
        &self,
        form: &FormSpec,
        user: &U,
        related: &[(&str, &dyn Resource<U>)],
        record: Option<&Map<String, Value>>,
        except: Option<&str>,
        operation: Operation,
    ) -> laravel::Result<()> {
        check_relationships(
            form,
            user,
            &self.values,
            related,
            record,
            except,
            self.check(),
            operation,
        )
        .await
    }

    /// Stops the save of a Precognition request once its input is valid, before anything is written
    /// (D29): `decode` takes each value as the write would, from a copy of the input, so that a value
    /// that doesn't decode into its column's type is the field error that the save would answer. Any
    /// other request goes on.
    ///
    /// Once the input is valid, the [`after_validation`](crate::form::Step::after_validation) of the
    /// wizard step of `form` whose fields on `operation`'s page, as `user` sees them, are those that
    /// the request validates runs on their values, and the answer carries what it changed of the
    /// fields that `user` may see and change.
    pub async fn stop_precognition<U: Send + Sync + 'static>(
        &self,
        form: &FormSpec,
        operation: Operation,
        user: &U,
        decode: impl FnOnce(&mut Self),
    ) -> laravel::Result<()> {
        let Some(check) = self.check() else {
            return Ok(());
        };
        let mut copy = Self {
            invalid: self.invalid.clone(),
            ..Self::of(self.values.clone())
        };
        decode(&mut copy);
        Precognition::asked(Some(check), copy.finish())?;
        let patch = match check.only() {
            Some(only) => self.after_validation(form, operation, user, only).await?,
            None => None,
        };
        Precognition::stop_with(Some(check), patch)
    }

    async fn after_validation<U: Send + Sync + 'static>(
        &self,
        form: &FormSpec,
        operation: Operation,
        user: &U,
        only: &[String],
    ) -> laravel::Result<Option<FormStatePatch>> {
        step_patch(form, operation, user, only, &self.values).await
    }

    pub(crate) async fn stop_precognition_after_step<U: Send + Sync + 'static>(
        &self,
        form: &FormSpec,
        operation: Operation,
        user: &U,
    ) -> laravel::Result<()> {
        stop_precognition_after_step(form, operation, user, &self.values, self.check()).await
    }

    /// Stores the uploads that the input's file fields submit for the resource `resource`, and puts
    /// their paths in place of their tokens, so that the write takes the paths. `record` is the
    /// record being edited as stored, whose paths its fields may keep, and `key` its primary key,
    /// whose collaborative documents' attachments its fields take from whichever participant
    /// uploaded them. Any other value is a `422`: a forged or stale token, one of another session or
    /// field, or a path the record doesn't hold (see [`FileUpload`](crate::form::FileUpload)).
    ///
    /// The record holds the related records of its has-many repeaters, and `keys` the keys that the
    /// items of the input carried, which keep the files of the records that no item writes.
    ///
    /// Call this inside the write's transaction, and [`settle`](StoredFiles::settle) the returned files with what the
    /// write answered.
    pub async fn store_files(
        &mut self,
        form: &FormSpec,
        resource: &str,
        record: Option<&Value>,
        key: Option<&Value>,
        keys: &ItemKeys,
    ) -> laravel::Result<StoredFiles> {
        store_files(
            form,
            &UploadTarget::Resource(resource.to_owned()),
            &mut self.values,
            record,
            key,
            keys,
        )
        .await
    }

    /// The keys that the `#[belongs_to_many]` field `field` adds to those that `record`, the JSON of
    /// the record being edited with the keys it links, holds: all of its keys on create. None when
    /// the input doesn't write the field, or its value isn't a list of keys.
    pub fn attached(&self, field: &str, record: Option<&Map<String, Value>>) -> Option<Vec<String>> {
        attached(self.values.get(field)?, record.and_then(|record| record.get(field)))
    }

    pub(crate) fn invalid(&self) -> &str {
        &self.invalid
    }

    /// The decoded value of `field`. `None` when it wasn't sent, or when it doesn't decode, which
    /// records a field error.
    pub fn take<T: FormValue>(&mut self, field: &str) -> Option<T::Input> {
        let input = T::decode(self.values.remove(field)?);
        if input.is_none() {
            self.errors.add(field, with_attribute(&self.invalid, field));
        }
        input
    }

    /// Leaves out the value of `field` if `held`, the JSON of the record being edited, has it. Laravel writes each
    /// value it's given and moves `updated_at`, and that would make a save that changes nothing a conflict for everyone
    /// who has the record open.
    pub fn leave_out_held<T: FormValue>(&mut self, field: &str, held: &Value) {
        let (Some(value), Some(held)) = (self.values.get(field), held.get(field)) else {
            return;
        };
        let is_held = match value {
            // An item may leave a secret out of its JSON, so only what the form sent tells that it's the same.
            Value::Array(_) | Value::Object(_) => value == held,
            value => T::decode(value.clone()).is_some_and(|input| to_wire(T::encode(input)) == *held),
        };
        if is_held {
            self.values.remove(field);
        }
    }

    /// Decodes the validated values of the resource's extra inputs into its input `I`, which the
    /// generated write path hands to its hooks. An extra input that the form didn't submit, such as
    /// one that an expression hid, is missing, which `#[serde(default)]` on its field fills in.
    ///
    /// # Errors
    ///
    /// A `422` for a value that isn't one of its field's type, and a `400` for values that don't fit
    /// `I`, such as a missing field without a default.
    pub fn take_input<I: crate::Input>(&mut self) -> laravel::Result<I> {
        I::decode(std::mem::take(&mut self.inputs))
    }

    pub(crate) fn check(&self) -> Option<&Precognition> {
        self.check.as_ref()
    }

    pub(crate) fn into_values(self) -> Map<String, Value> {
        self.values
    }

    pub(crate) fn value(&self, field: &str) -> Option<&Value> {
        self.values.get(field)
    }

    pub(crate) fn writes(&self, field: &str) -> bool {
        self.values.contains_key(field)
    }

    /// Whether the form let the value of `field` through, a column's or an extra input's.
    pub(crate) fn takes(&self, field: &str) -> bool {
        self.writes(field) || self.inputs.contains_key(field)
    }

    pub(crate) fn remove(&mut self, field: &str) -> Option<Value> {
        self.values.remove(field)
    }

    pub(crate) fn extend(&mut self, values: Map<String, Value>) {
        self.values.extend(values);
    }

    /// Puts back the rich text of `stored`, the record's JSON, that the input holds as the form showed it. The form
    /// cleans what somebody changed, and leaves the rest as it is. The items of related records, whose keys are `keys`,
    /// keep theirs too.
    pub(crate) fn keep_untouched(&mut self, form: &FormSpec, stored: &Value, keys: &ItemKeys) {
        if let Value::Object(stored) = stored {
            keep_untouched(form, stored, &mut self.values, keys);
        }
    }

    /// Keeps `record`, which the save created for the form's layout over `relation`, for the write of
    /// the form's record, with the column that holds its key.
    pub(crate) fn relate(
        &mut self,
        relation: &'static str,
        foreign_key: Option<(&'static str, Value)>,
        record: ErasedRecord<'static>,
    ) {
        self.foreign_keys
            .extend(foreign_key.map(|(column, key)| (column.to_owned(), key)));
        self.related.push((relation, record));
    }

    /// The record that the save created for the form's layout over `relation`, if it created one.
    ///
    /// # Errors
    ///
    /// When the record isn't an `N`.
    pub fn take_related<N: Send + Sync + 'static>(&mut self, relation: &str) -> laravel::Result<Option<N>> {
        match self.related.iter().position(|(name, _)| *name == relation) {
            Some(position) => Ok(Some(self.related.swap_remove(position).1.downcast::<N>()?)),
            None => Ok(None),
        }
    }

    /// Moves the values out, typed by the model `M`, for a hook to change before the write takes them
    /// back through [`put_data`](Self::put_data), with the keys of the related records that the save
    /// created for the form's `#[belongs_to]` layouts.
    pub fn take_data<M>(&mut self) -> FormData<M> {
        let mut values = std::mem::take(&mut self.values);
        values.append(&mut self.foreign_keys);
        FormData::from_values(values)
    }

    /// Puts back the values that [`take_data`](Self::take_data) moved out.
    pub fn put_data<M>(&mut self, data: FormData<M>) {
        self.values = data.into_values();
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

fn keep_untouched(form: &FormSpec, stored: &Map<String, Value>, values: &mut Map<String, Value>, keys: &ItemKeys) {
    for field in form.fields() {
        let (Some(held), Some(sent)) = (stored.get(field.name()), values.get_mut(field.name())) else {
            continue;
        };
        if field.is_rich_text() {
            if field.dehydrate_state(held.clone()) == *sent {
                *sent = held.clone();
            }
        } else if let Some(items) = field.items()
            && let (Some(has_many), Some(kind)) = (items.has_many(), items.kinds().into_iter().next())
        {
            let held = items.entries(held);
            for (item, keys) in items.entries_mut(sent).iter_mut().zip(keys.list(field.name())) {
                let stored = held.iter().find(|held| {
                    has_many.is_one()
                        || keys.key().is_some()
                            && held.get(has_many.key()).and_then(option_text).as_deref() == keys.key()
                });
                if let (Some(stored), Some(item)) = (stored.and_then(Value::as_object), item.as_object_mut()) {
                    keep_untouched(kind.form, stored, item, keys);
                }
            }
        }
    }
}

pub(crate) async fn check_current_passwords<U: Send + Sync + 'static>(
    fields: Vec<&Field>,
    user: &U,
    input: &Map<String, Value>,
) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    for field in fields {
        let password = input.get(field.name()).and_then(Value::as_str).unwrap_or_default();
        if password.is_empty() {
            let label = field.field_rules().attribute(&field.label());
            confirmation::note_blank(field.name(), with_attribute(&word("validation.required").await, &label));
            continue;
        }
        let check = laravel::resolve::<CurrentPasswordCheck<U>>().await?;
        if !check.check(user, password).await? {
            errors.add(field.name(), word("validation.current_password").await);
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}

// A Precognition request doesn't validate the other fields, whose values may not decode yet.
fn mutate_dehydrated(
    form: &FormSpec,
    operation: Operation,
    input: &mut Map<String, Value>,
    validates: impl Fn(&str) -> bool,
) -> laravel::Result<()> {
    let fields = fields_of_page(form.fields(), operation).into_iter();
    for field in fields.filter(|field| validates(field.name())) {
        if let Some(value) = input.remove(field.name()) {
            input.insert(field.name().to_owned(), field.mutate_dehydrated_state(value)?);
        }
    }
    Ok(())
}

// Whether `options` offer `user` the record whose key is `key`, as the resource in `related` of their model reads them.
async fn can_choose<U: Sync + 'static>(
    related: &[(&str, &dyn Resource<U>)],
    user: &U,
    options: &RecordOptions,
    key: &Value,
) -> laravel::Result<bool> {
    let resource = related.iter().map(|(_, resource)| *resource).find(|resource| {
        options
            .model()
            .is_some_and(|model| model == resource.identity().model())
    });
    let Some(resource) = resource else {
        return Ok(false);
    };
    if !resource.authorization().can_view_any(Some(user)).await? {
        return Ok(false);
    }
    let found = resource
        .reads()
        .record_options_for(Some(user), options, std::slice::from_ref(key))
        .await?;
    Ok(found.iter().all(Option::is_some))
}

// The check of `FormInput::check_relationships`, which an action's modal runs on its input too.
#[expect(clippy::too_many_arguments, reason = "each is one of the save's")]
pub(crate) async fn check_relationships<U: Sync + 'static>(
    form: &FormSpec,
    user: &U,
    values: &Map<String, Value>,
    related: &[(&str, &dyn Resource<U>)],
    record: Option<&Map<String, Value>>,
    except: Option<&str>,
    check: Option<&Precognition>,
    operation: Operation,
) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    for field in fields_of_page(form.fields(), operation) {
        let name = field.name();
        if let Some(morph) = field.morph() {
            let allowed = match morph.written(name, values, record) {
                Written::Kept => true,
                Written::Chosen(options, key) => can_choose(related, user, options, key).await?,
                Written::Invalid => false,
            };
            if !allowed {
                add_invalid_choice(&mut errors, form, name, &Wording::current().await);
            }
            continue;
        }
        let (Some(options), Some((_, resource)), Some(value)) = (
            field.relationship(),
            related.iter().find(|(column, _)| *column == name),
            values.get(name).filter(|value| !value.is_null()),
        ) else {
            continue;
        };
        let mut options = options.clone();
        options.set_except(except);
        let stored = record.and_then(|record| record.get(name));
        let allowed = match value {
            Value::Array(_) => match attached(value, stored) {
                Some(keys) if keys.is_empty() => true,
                Some(keys) if resource.authorization().can_view_any(Some(user)).await? => {
                    resource.reads().can_choose(user, &options, &keys).await?
                }
                _ => false,
            },
            value => {
                let current = stored.and_then(option_text);
                current.is_some_and(|current| option_text(value) == Some(current))
                    || (resource.authorization().can_view_any(Some(user)).await?
                        && resource
                            .reads()
                            .record_options_for(Some(user), &options, std::slice::from_ref(value))
                            .await?
                            .iter()
                            .all(Option::is_some)
                        && match options.parent().filter(|_| options.is_ignoring_record()) {
                            Some(parent) => resource.reads().tree_takes(parent, except, value).await?,
                            None => true,
                        })
            }
        };
        if !allowed {
            add_invalid_choice(&mut errors, form, name, &Wording::current().await);
        }
    }
    let held = record
        .map(|record| item_fields(form.fields(), record))
        .unwrap_or_default();
    for item in item_fields_of_page(form.fields(), values, operation) {
        let name = item.field.name();
        if let Some(morph) = item.field.morph() {
            // The type and the key make one choice, which an item keeps from any of the record's items.
            let text = |values: &Map<String, Value>, column: &str| values.get(column).and_then(option_text);
            let kept = held.iter().any(|stored| {
                stored.path == item.path
                    && text(stored.values, name).is_some()
                    && [name, morph.kind]
                        .iter()
                        .all(|column| text(stored.values, column) == text(item.values, column))
            });
            let allowed = kept
                || match morph.written(name, item.values, None) {
                    Written::Kept => true,
                    Written::Chosen(options, key) => can_choose(related, user, options, key).await?,
                    Written::Invalid => false,
                };
            if !allowed {
                let label = item.field.field_rules().attribute(&item.field.label());
                errors.add(
                    format!("{}.{name}", item.item),
                    with_attribute(&word("validation.exists").await, &label),
                );
            }
            continue;
        }
        let (Some(options), Some(value)) = (
            item.field.relationship(),
            item.values.get(name).filter(|value| !value.is_null()),
        ) else {
            continue;
        };
        let kept = held.iter().any(|stored| {
            stored.path == item.path
                && stored.values.get(name).and_then(option_text).is_some()
                && stored.values.get(name).and_then(option_text) == option_text(value)
        });
        if kept {
            continue;
        }
        if !can_choose(related, user, options, value).await? {
            let label = item.field.field_rules().attribute(&item.field.label());
            let key = format!("{}.{name}", item.item);
            errors.add(key, with_attribute(&word("validation.in").await, &label));
        }
    }
    Precognition::asked(check, if errors.is_empty() { Ok(()) } else { Err(errors.into()) })
}

pub(crate) async fn stop_precognition_after_step<U: Send + Sync + 'static>(
    form: &FormSpec,
    operation: Operation,
    user: &U,
    values: &Map<String, Value>,
    check: Option<&Precognition>,
) -> laravel::Result<()> {
    let Some(check) = check else {
        return Ok(());
    };
    let patch = match check.only() {
        Some(only) => step_patch(form, operation, user, only, values).await?,
        None => None,
    };
    Precognition::stop_with(Some(check), patch)
}

async fn step_patch<U: Send + Sync + 'static>(
    form: &FormSpec,
    operation: Operation,
    user: &U,
    only: &[String],
    values: &Map<String, Value>,
) -> laravel::Result<Option<FormStatePatch>> {
    let fields: Vec<&Field> = form.fields().collect();
    let access = form.field_access(user).await?;
    let reach = Reach::new(&fields, &access, operation);
    let Some(hook) = form
        .steps()
        .find(|step| step.is_validated_by(&reach, only))
        .and_then(|step| step.after_validation_hook())
    else {
        return Ok(None);
    };
    let mut state = reach.state(values.clone(), user).await?;
    hook.run(&mut state, user).await?;
    Ok(Some(reach.patch(state)))
}
#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, FormState, Step, TextInput, Wizard, field};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::resource::WriteKind;

    fn input(value: Value, writable: &[&str]) -> FormInput {
        let Value::Object(values) = value else { unreachable!() };
        FormInput::new(values, writable, &[])
    }

    #[test]
    fn a_save_leaves_out_what_the_record_holds() {
        let held = json!({ "views": 5, "starts_at": "2027-03-04T11:00:00Z", "items": [{ "url": "/a" }], "note": null });
        let sent = json!({
            "views": "5",
            "starts_at": "2027-03-04T18:00:00+07:00",
            "items": [{ "url": "/a", "token": "changed" }],
            "note": "",
            "password": "secret",
        });
        let mut form = input(sent, &["views", "starts_at", "items", "note", "password"]);
        form.leave_out_held::<i32>("views", &held);
        form.leave_out_held::<Timestamp>("starts_at", &held);
        form.leave_out_held::<Json<Value>>("items", &held);
        form.leave_out_held::<Option<String>>("note", &held);
        form.leave_out_held::<String>("password", &held);
        let mut written: Vec<_> = form.values.keys().map(String::as_str).collect();
        written.sort_unstable();
        assert_eq!(written, ["items", "note", "password"]);
    }

    struct Editor;

    async fn count_views(state: &mut FormState<Post>, _: &Editor) -> laravel::Result<()> {
        if state.get(Post::TITLE).as_deref() == Some("draft") {
            return Err(InvalidInput::new()
                .with("title", "Give the post its real title.")
                .into());
        }
        let title = state.get(Post::TITLE).unwrap_or_default();
        state.set(Post::VIEWS, i32::try_from(title.len()).unwrap());
        state.set(Post::BODY, "unreachable");
        state.set_required(Post::VIEWS, true);
        Ok(())
    }

    fn wizard() -> Form<Post> {
        Form::new().components((Wizard::new()
            .step(
                Step::new("Write")
                    .schema((
                        TextInput::new(Post::TITLE),
                        TextInput::new(Post::BODY).read_only().hidden_on(Operation::Create),
                    ))
                    .after_validation(count_views),
            )
            .step(Step::new("Count").schema((TextInput::new(Post::VIEWS),))),))
    }

    fn after_validation(value: Value, only: &[&str]) -> laravel::Result<Option<FormStatePatch>> {
        let only: Vec<String> = only.iter().map(|name| (*name).to_owned()).collect();
        ready(input(value, &["title", "views"]).after_validation(&wizard().spec, Operation::Create, &Editor, &only))
    }

    #[test]
    fn a_step_whose_fields_validate_runs_its_after_validation() {
        let patch = after_validation(json!({ "title": "rust" }), &["title"])
            .unwrap()
            .unwrap();
        assert_eq!(Value::Object(patch.state), json!({ "views": 4 }));
        assert_eq!(patch.fields["views"].required, Some(true));
    }

    #[test]
    fn a_request_for_other_fields_than_a_steps_runs_none() {
        assert!(after_validation(json!({ "views": 1 }), &["views"]).unwrap().is_none());
        assert!(
            after_validation(json!({ "title": "rust" }), &["title", "views"])
                .unwrap()
                .is_none()
        );
        assert!(
            after_validation(json!({ "title": "rust" }), &["title", "body"])
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_steps_after_validation_fails_with_field_errors() {
        let error = after_validation(json!({ "title": "draft" }), &["title"]).unwrap_err();
        assert_eq!(error.status(), laravel::http::StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error.to_string(), "Give the post its real title.");
    }

    #[test]
    fn each_write_takes_what_its_kind_says_and_leaves_nothing_to_the_next() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            TextInput::new(Post::BODY).read_only(),
            TextInput::new(Post::VIEWS),
        ));
        let Value::Object(record) = json!({ "title": "A", "body": null, "views": 1 }) else {
            unreachable!()
        };
        let written = |kind: WriteKind, values: Value| {
            let Value::Object(values) = values else { unreachable!() };
            ready(FormInput::validate(
                &form.spec,
                Operation::Edit,
                &Editor,
                Write::unversioned(kind, values),
                Some(&record),
                Rules::new(),
                &[],
                |_| -> Rule { unreachable!("no field is unique") },
            ))
            .map(|form| form.values.keys().cloned().collect::<Vec<_>>())
            .map_err(|error| {
                let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
                invalid.errors().keys().cloned().collect::<Vec<_>>()
            })
        };
        let views = || json!({ "views": 2 });
        assert_eq!(written(WriteKind::Section, views()), Ok(vec!["views".to_owned()]));
        assert_eq!(written(WriteKind::Form, views()), Err(vec!["title".to_owned()]));
        let body = || json!({ "title": "B", "body": "Sent" });
        assert_eq!(
            written(WriteKind::Import, body()),
            Ok(vec!["title".to_owned(), "body".to_owned()])
        );
        assert_eq!(written(WriteKind::Program, body()), Ok(vec!["title".to_owned()]));
    }

    #[test]
    fn the_expressions_of_a_part_read_the_fields_that_it_leaves_out() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            TextInput::new(Post::BODY).visible_when(field(Post::TITLE).eq("Recap")),
            TextInput::new(Post::VIEWS).disabled_when(field(Post::TITLE).eq("Recap")),
        ));
        let written = |title: &str, values: Value| {
            let (Value::Object(record), Value::Object(values)) =
                (json!({ "title": title, "body": null, "views": 1 }), values)
            else {
                unreachable!()
            };
            let taken = ready(FormInput::validate(
                &form.spec,
                Operation::Edit,
                &Editor,
                Write::unversioned(WriteKind::Section, values),
                Some(&record),
                Rules::new(),
                &[],
                |_| -> Rule { unreachable!("no field is unique") },
            ));
            taken.unwrap().values.keys().cloned().collect::<Vec<_>>()
        };
        let sent = || json!({ "body": "Sent", "views": 2 });
        assert_eq!(written("Recap", sent()), ["body"]);
        assert_eq!(written("Agenda", sent()), ["views"]);
    }

    #[test]
    fn only_writable_fields_are_taken() {
        let mut form = input(json!({ "title": "A", "slug": "evil" }), &["title"]);
        assert_eq!(form.take::<String>("title").as_deref(), Some("A"));
        assert_eq!(form.take::<String>("slug"), None);
        assert!(form.finish().is_ok());
    }

    #[test]
    fn only_the_validated_fields_go_through_their_typed_mutations() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).mutate_dehydrated_state_with(|title: String| title.to_uppercase()),
            TextInput::new(Post::VIEWS).mutate_dehydrated_state_with(|views: i32| views + 1),
        ));
        let Value::Object(mut values) = json!({ "title": "rust", "views": "not yet a number" }) else {
            unreachable!()
        };
        mutate_dehydrated(&form.spec, Operation::Create, &mut values, |field| field == "title").unwrap();
        assert_eq!(
            Value::Object(values.clone()),
            json!({ "title": "RUST", "views": "not yet a number" })
        );
        assert_eq!(
            mutate_dehydrated(&form.spec, Operation::Create, &mut values, |_| true)
                .unwrap_err()
                .status(),
            500
        );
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

    fn through_query<T: FormValue>(input: T::Input) -> Option<T::Input> {
        fn text(value: Value) -> Value {
            match value {
                Value::Array(items) => Value::Array(items.into_iter().map(text).collect()),
                Value::Null => Value::String(String::new()),
                Value::String(text) => Value::String(text),
                value => Value::String(value.to_string()),
            }
        }
        T::decode(T::from_query(text(T::encode(input))))
    }

    #[test]
    fn values_round_trip_through_a_query_string() {
        assert_eq!(through_query::<bool>(true), Some(true));
        assert_eq!(through_query::<bool>(false), Some(false));
        assert_eq!(through_query::<Option<bool>>(Some(false)), Some(Some(false)));
        assert_eq!(through_query::<Option<bool>>(None), Some(None));
        assert_eq!(through_query::<i64>(-42), Some(-42));
        assert_eq!(through_query::<f64>(2.5), Some(2.5));
        assert_eq!(through_query::<Option<i32>>(Some(7)), Some(Some(7)));
        assert_eq!(through_query::<String>("true".into()).as_deref(), Some("true"));
        assert_eq!(through_query::<Vec<i64>>(vec![1, 2]), Some(vec![1, 2]));
        assert_eq!(
            through_query::<Json<Vec<String>>>(Json(vec!["paid".into()])).map(|list| list.0),
            Some(vec!["paid".to_owned()])
        );
    }

    #[test]
    fn query_text_reads_as_the_type_takes_it() {
        assert_eq!(bool::from_query(json!("1")), json!(true));
        assert_eq!(bool::from_query(json!("0")), json!(false));
        assert_eq!(bool::from_query(json!("yes")), json!("yes"));
        assert_eq!(i64::from_query(json!(" 5 ")), json!(5));
        assert_eq!(i64::from_query(json!("five")), json!("five"));
        assert_eq!(f64::from_query(json!("NaN")), json!("NaN"));
        assert_eq!(String::from_query(json!("5")), json!("5"));
        assert_eq!(Option::<String>::from_query(json!("")), Value::Null);
        // A single value of a list, such as `filters[status]=paid` written by hand.
        assert_eq!(Vec::<String>::from_query(json!("paid")), json!(["paid"]));
        assert_eq!(Vec::<bool>::from_query(json!(["true", "false"])), json!([true, false]));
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
    fn every_integer_type_decodes_within_its_range() {
        assert_eq!(i8::decode(json!(-128)), Some(-128));
        assert_eq!(i8::decode(json!(128)), None);
        assert_eq!(u8::decode(json!("255")), Some(255));
        assert_eq!(u8::decode(json!(-1)), None);
        assert_eq!(u16::decode(json!(65_535)), Some(65_535));
        assert_eq!(u32::decode(json!(" 7 ")), Some(7));
        assert_eq!(usize::decode(json!(3)), Some(3));
        assert_eq!(u64::decode(json!(u64::MAX)), Some(u64::MAX));
        assert_eq!(u64::decode(json!("18446744073709551615")), Some(u64::MAX));
        assert_eq!(u64::decode(json!("18446744073709551616")), None);
        assert_eq!(<Option<u32>>::decode(Value::Null), Some(None));
    }

    #[test]
    fn an_integer_past_what_a_javascript_number_holds_is_sent_as_text() {
        let safe = (1_u64 << 53) - 1;
        assert_eq!(u64::encode(safe), json!(safe));
        assert_eq!(u64::encode(safe + 1), json!("9007199254740992"));
        assert_eq!(i64::encode(-(1_i64 << 53)), json!("-9007199254740992"));
        assert_eq!(
            u64::from_query(json!("18446744073709551615")),
            json!("18446744073709551615")
        );
        assert_eq!(through_query::<u64>(u64::MAX), Some(u64::MAX));
        assert_eq!(
            to_wire(json!({ "id": u64::MAX, "views": 3, "tags": [1, i64::MIN], "rating": 4.5 })),
            json!({ "id": "18446744073709551615", "views": 3, "tags": [1, "-9223372036854775808"], "rating": 4.5 })
        );
    }

    #[test]
    fn a_decimal_travels_as_exact_text() {
        let price: Decimal = "19.99".parse().unwrap();
        assert_eq!(Decimal::encode(price.clone()), json!("19.99"));
        assert_eq!(Decimal::decode(json!(" 19.99 ")), Some(price.clone()));
        assert_eq!(Decimal::decode(json!(19.99)), Some(price));
        let exact = "0.1000000000000000055511151231257827";
        assert_eq!(
            Decimal::decode(json!(exact)).map(|value| value.to_string()).as_deref(),
            Some(exact)
        );
        for invalid in [json!("NaN"), json!("1,5"), json!(""), json!(true)] {
            assert_eq!(Decimal::decode(invalid.clone()), None, "{invalid}");
        }
        assert_eq!(<Option<Decimal>>::decode(Value::Null), Some(None));
    }

    #[test]
    fn keys_and_addresses_decode_from_their_text() {
        let uuid: Uuid = "67e55044-10b1-426f-9247-bb680e5fe0c8".parse().unwrap();
        assert_eq!(Uuid::decode(Uuid::encode(uuid)), Some(uuid));
        assert_eq!(Uuid::decode(json!("not-a-uuid")), None);
        let ulid: Ulid = "01ARZ3NDEKTSV4RRFFQ69G5FAV".parse().unwrap();
        assert_eq!(Ulid::decode(json!("01ARZ3NDEKTSV4RRFFQ69G5FAV")), Some(ulid));
        assert_eq!(Ulid::decode(Ulid::encode(ulid)), Some(ulid));
        assert_eq!(IpAddr::decode(json!("2001:db8::1")), "2001:db8::1".parse().ok());
        assert_eq!(Ipv4Addr::decode(json!("192.0.2.1")), Some(Ipv4Addr::new(192, 0, 2, 1)));
        assert_eq!(Ipv4Addr::decode(json!("2001:db8::1")), None);
        assert_eq!(IpAddr::decode(json!(19202)), None);
        assert_eq!(<Vec<Uuid>>::decode(json!([uuid.to_string()])), Some(vec![uuid]));
    }

    #[test]
    fn a_date_and_time_is_the_wall_time_as_picked() {
        let at = civil::date(2026, 12, 4).at(18, 30, 0, 0);
        assert_eq!(civil::DateTime::decode(json!("2026-12-04T18:30")), Some(at));
        assert_eq!(civil::DateTime::decode(json!("2026-12-04T18:30:00")), Some(at));
        assert_eq!(civil::DateTime::encode(at), json!("2026-12-04T18:30:00"));
        let stored = civil::date(2026, 12, 4).at(18, 30, 0, 123_456_000);
        assert_eq!(civil::DateTime::decode(json!(stored.to_string())), Some(stored));
        for invalid in [
            json!("2026-12-04T18:30:00."),
            json!("2026-12-04T18:30.5"),
            json!("2026-12-04T18:30:00Z"),
            json!("2026-12-04T18:30:00+07:00"),
            json!("2026-12-04 18:30"),
            json!("2026-12-04"),
        ] {
            assert_eq!(civil::DateTime::decode(invalid.clone()), None, "{invalid}");
        }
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
    fn the_error_of_an_objects_member_is_the_fields() {
        let mut form = input(json!({ "details": { "Floor": "2", "Lift": null } }), &["details"]);
        assert!(form.take::<Json<BTreeMap<String, String>>>("details").is_none());
        assert_eq!(form.errors.errors().keys().collect::<Vec<_>>(), ["details"]);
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

    #[test]
    fn a_date_is_only_a_calendar_date() {
        assert_eq!(civil::Date::decode(json!("2026-12-02")), Some(civil::date(2026, 12, 2)));
        for invalid in [
            json!("2026-12-02T00:00:00Z"),
            json!("2026-12-2"),
            json!("2026-13-01"),
            json!(20261202),
        ] {
            assert_eq!(civil::Date::decode(invalid.clone()), None, "{invalid}");
        }
        assert_eq!(<Option<civil::Date>>::decode(Value::Null), Some(None));
    }

    #[test]
    fn lists_decode_item_by_item() {
        assert_eq!(<Vec<i64>>::decode(json!(["1", 2])), Some(vec![1, 2]));
        assert_eq!(<Vec<String>>::decode(json!([])), Some(vec![]));
        assert_eq!(<Vec<i64>>::decode(json!(["x"])), None);
        assert_eq!(<Vec<String>>::decode(json!("a")), None);
        assert_eq!(
            <Json<Vec<String>>>::decode(json!(["rust", "go"])),
            Some(Json(vec!["rust".to_owned(), "go".to_owned()]))
        );
        assert_eq!(<Option<Json<Vec<String>>>>::decode(Value::Null), Some(None));
        const { assert!(<Option<Json<Vec<i64>>> as FormValue>::LIST) };
        const { assert!(!<Option<String> as FormValue>::LIST) };
    }

    #[test]
    fn a_time_is_only_a_time_of_day() {
        assert_eq!(civil::Time::decode(json!("14:30")), Some(civil::time(14, 30, 0, 0)));
        assert_eq!(civil::Time::decode(json!("09:05:07")), Some(civil::time(9, 5, 7, 0)));
        assert_eq!(
            civil::Time::decode(json!("09:05:07.5")),
            Some(civil::time(9, 5, 7, 500_000_000))
        );
        for invalid in [
            json!("9:05"),
            json!("14:30:00."),
            json!("14:30:00.1234567891"),
            json!("14:30:00.5Z"),
            json!("24:00"),
            json!("2026-12-02T14:30:00"),
            json!(1430),
        ] {
            assert_eq!(civil::Time::decode(invalid.clone()), None, "{invalid}");
        }
        assert_eq!(<Option<civil::Time>>::decode(Value::Null), Some(None));
    }

    #[test]
    fn encoded_input_decodes_back() {
        fn round_trip<T: FormValue>(input: T::Input) -> Option<T::Input> {
            T::decode(T::encode(input))
        }
        let at: Timestamp = "2026-12-02T10:00:00Z".parse().unwrap();
        assert_eq!(round_trip::<String>("A".to_owned()).as_deref(), Some("A"));
        assert_eq!(round_trip::<bool>(true), Some(true));
        assert_eq!(round_trip::<i16>(-3), Some(-3));
        assert_eq!(round_trip::<f32>(2.5), Some(2.5));
        assert_eq!(round_trip::<Option<i64>>(None), Some(None));
        assert_eq!(round_trip::<Option<Timestamp>>(Some(at)), Some(Some(at)));
        assert_eq!(
            round_trip::<PasswordHash>(Password::from("secret")),
            Some(Password::from("secret"))
        );
        let date = civil::date(2026, 12, 31);
        assert_eq!(round_trip::<civil::Date>(date), Some(date));
        let time = civil::time(18, 30, 0, 0);
        assert_eq!(round_trip::<Option<civil::Time>>(Some(time)), Some(Some(time)));
        let tags = Json(vec!["rust".to_owned()]);
        assert_eq!(round_trip::<Json<Vec<String>>>(tags.clone()), Some(tags));
        let details = Json(BTreeMap::from([("floor".to_owned(), "2".to_owned())]));
        assert_eq!(
            round_trip::<Json<BTreeMap<String, String>>>(details.clone()),
            Some(details)
        );
    }

    #[test]
    fn text_by_key_decodes_from_an_object_of_strings() {
        assert_eq!(
            <Json<BTreeMap<String, String>>>::decode(json!({ "venue": "Hall A", "floor": "2" })),
            Some(Json(BTreeMap::from([
                ("floor".to_owned(), "2".to_owned()),
                ("venue".to_owned(), "Hall A".to_owned()),
            ])))
        );
        for invalid in [json!({ "floor": 2 }), json!(["a"]), json!("a")] {
            assert_eq!(
                <Json<BTreeMap<String, String>>>::decode(invalid.clone()),
                None,
                "{invalid}"
            );
        }
    }

    #[test]
    fn pairs_of_text_keep_their_order() {
        let details = Json(vec![
            ("venue".to_owned(), "Hall A".to_owned()),
            ("floor".to_owned(), "2".to_owned()),
        ]);
        assert_eq!(
            <Json<Vec<(String, String)>>>::encode(details.clone()),
            json!([["venue", "Hall A"], ["floor", "2"]])
        );
        let sent = <Json<Vec<(String, String)>>>::encode(details.clone());
        assert_eq!(<Json<Vec<(String, String)>>>::decode(sent), Some(details));
        for invalid in [
            json!([["floor"]]),
            json!([["floor", "2", "3"]]),
            json!([["floor", 2]]),
            json!({ "floor": "2" }),
        ] {
            assert_eq!(
                <Json<Vec<(String, String)>>>::decode(invalid.clone()),
                None,
                "{invalid}"
            );
        }
    }
}
