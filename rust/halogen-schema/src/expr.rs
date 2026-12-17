use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// An expression on a form's live values, for the `visibleWhen`, `hiddenWhen`, `requiredWhen` and
/// `disabledWhen` props of a field. The browser evaluates it as the user edits the form, and the
/// server evaluates it again on the submitted values.
///
/// The values are the ones the form submits, so a field that submits nothing, because it is hidden
/// or disabled, reads as `null`, and so does a name that is not a field. Every evaluator must agree
/// with the cases in `conformance/vectors/expr-cases.json`, at the repository's root.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Expr {
    /// The value is `true`.
    IsTrue {
        /// The name of the field whose value it reads.
        field: String,
    },
    /// The value equals `value`. Numbers compare by value, and a number equals a string that writes
    /// it in plain decimal (`-?[0-9]+(\.[0-9]+)?`), such as `2` and `"2.0"`, since a select submits
    /// its options as strings. Lists compare item by item and objects key by key.
    Eq {
        /// The name of the field whose value it reads.
        field: String,
        /// The value it compares with.
        value: Value,
    },
    /// The value equals one of `values`, as [`Eq`](Self::Eq) compares them. A list value, such as a
    /// multiple select's, holds when one of its items does.
    IsIn {
        /// The name of the field whose value it reads.
        field: String,
        /// The values it compares with.
        values: Vec<Value>,
    },
    /// The value is not `null`, a string of only whitespace, an empty list or an empty object, as
    /// Laravel's `filled` sees it. `false` and `0` are filled.
    Filled {
        /// The name of the field whose value it reads.
        field: String,
    },
    /// The value is greater than `than`. Numbers compare with numbers, and a string that writes one
    /// in plain decimal is one, as for [`Eq`](Self::Eq). Dates and times compare with dates and
    /// times: text as `YYYY-MM-DD`, or as `YYYY-MM-DDTHH:MM` with `:SS` and a fraction of a second
    /// of 1 to 9 digits optionally, and then `Z` optionally. They compare by their digits, a date
    /// alone as its midnight, since the field's column type keeps instants and wall times apart. Any
    /// other value, such as `null` or a number and a date, compares with nothing, so it fails.
    Gt {
        /// The name of the field whose value it reads.
        field: String,
        /// What it compares with.
        than: Operand,
    },
    /// The value is greater than or equal to `than`, as [`Gt`](Self::Gt) compares them.
    Gte {
        /// The name of the field whose value it reads.
        field: String,
        /// What it compares with.
        than: Operand,
    },
    /// The value is less than `than`, as [`Gt`](Self::Gt) compares them.
    Lt {
        /// The name of the field whose value it reads.
        field: String,
        /// What it compares with.
        than: Operand,
    },
    /// The value is less than or equal to `than`, as [`Gt`](Self::Gt) compares them.
    Lte {
        /// The name of the field whose value it reads.
        field: String,
        /// What it compares with.
        than: Operand,
    },
    /// The value is text that holds `value`, case-sensitively. Any other value fails.
    Contains {
        /// The name of the field whose value it reads.
        field: String,
        /// The text it looks for.
        value: String,
    },
    /// The value is text that starts with `value`, case-sensitively. Any other value fails.
    StartsWith {
        /// The name of the field whose value it reads.
        field: String,
        /// The text it starts with.
        value: String,
    },
    /// The value is a list of more than `count` items. Any other value, such as `null`, fails.
    CountGt {
        /// The name of the field whose value it reads.
        field: String,
        /// The number of items that the list must exceed.
        count: u32,
    },
    /// Every expression holds. With none, it holds.
    And {
        /// The expressions.
        exprs: Vec<Expr>,
    },
    /// At least one expression holds. With none, it doesn't.
    Or {
        /// The expressions.
        exprs: Vec<Expr>,
    },
    /// The expression doesn't hold.
    Not {
        /// The expression.
        expr: Box<Expr>,
    },
}

/// What an [`Expr`] compares a field's value with: a value, `{ "value": 3 }`, or the value of another
/// field, `{ "field": "capacity" }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Operand {
    /// A value.
    Value(Value),
    /// The value of the field of this name.
    Field(String),
}

impl Expr {
    /// Whether the expression holds over `values`, the form's values by field name.
    pub fn evaluate(&self, values: &Map<String, Value>) -> bool {
        let read = |field: &str| values.get(field).unwrap_or(&Value::Null);
        let compare = |field: &str, than: &Operand| match than {
            Operand::Value(value) => compare(read(field), value),
            Operand::Field(other) => compare(read(field), read(other)),
        };
        match self {
            Self::IsTrue { field } => read(field) == &Value::Bool(true),
            Self::Eq { field, value } => equals(read(field), value),
            Self::IsIn { field, values } => {
                let value = read(field);
                let items = match value {
                    Value::Array(items) => items.as_slice(),
                    value => std::slice::from_ref(value),
                };
                items
                    .iter()
                    .any(|item| values.iter().any(|candidate| equals(item, candidate)))
            }
            Self::Filled { field } => is_filled(read(field)),
            Self::Gt { field, than } => compare(field, than).is_some_and(Ordering::is_gt),
            Self::Gte { field, than } => compare(field, than).is_some_and(Ordering::is_ge),
            Self::Lt { field, than } => compare(field, than).is_some_and(Ordering::is_lt),
            Self::Lte { field, than } => compare(field, than).is_some_and(Ordering::is_le),
            Self::Contains { field, value } => read(field).as_str().is_some_and(|text| text.contains(value.as_str())),
            Self::StartsWith { field, value } => read(field)
                .as_str()
                .is_some_and(|text| text.starts_with(value.as_str())),
            Self::CountGt { field, count } => read(field)
                .as_array()
                .is_some_and(|items| items.len() > *count as usize),
            Self::And { exprs } => exprs.iter().all(|expr| expr.evaluate(values)),
            Self::Or { exprs } => exprs.iter().any(|expr| expr.evaluate(values)),
            Self::Not { expr } => !expr.evaluate(values),
        }
    }
}

/// `values` as an expression reads them in a form with translatable fields: the value of each of
/// `translatable`, a map from content locale to value, is the one it holds in `locale`, the form's
/// first content locale, or `null` without one, in the browser and on the server alike.
pub fn in_locale<S: AsRef<str>>(values: &Map<String, Value>, translatable: &[S], locale: &str) -> Map<String, Value> {
    let mut read = values.clone();
    for name in translatable {
        if let Some(value) = read.get_mut(name.as_ref()) {
            *value = match value.take() {
                Value::Object(mut translations) => translations.remove(locale).unwrap_or(Value::Null),
                _ => Value::Null,
            };
        }
    }
    read
}

fn equals(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Number(number), Value::String(text)) | (Value::String(text), Value::Number(number)) => {
            is_decimal(text) && text.parse::<f64>().ok() == number.as_f64()
        }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equals(a, b)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(key, a)| b.get(key).is_some_and(|b| equals(a, b)))
        }
        (a, b) => a == b,
    }
}

fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    if let (Some(a), Some(b)) = (number(a), number(b)) {
        return a.partial_cmp(&b);
    }
    Some(date_time(a)?.cmp(&date_time(b)?))
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) if is_decimal(text) => text.parse().ok(),
        _ => None,
    }
}

fn date_time(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    let shape = |part: &str| -> String {
        part.chars()
            .map(|char| if char.is_ascii_digit() { '0' } else { char })
            .collect()
    };
    let (date, time) = match text.split_once('T') {
        Some((date, time)) => (date, time.strip_suffix('Z').unwrap_or(time)),
        None => (text, "00:00"),
    };
    let (clock, fraction) = match time.split_once('.') {
        Some((clock, fraction))
            if shape(clock) == "00:00:00"
                && (1..=9).contains(&fraction.len())
                && shape(fraction) == "0".repeat(fraction.len()) =>
        {
            (clock.to_owned(), fraction)
        }
        Some(_) => return None,
        None => match shape(time).as_str() {
            "00:00" => (format!("{time}:00"), ""),
            "00:00:00" => (time.to_owned(), ""),
            _ => return None,
        },
    };
    (shape(date) == "0000-00-00").then(|| format!("{date}T{clock}.{fraction:0<9}"))
}

fn is_decimal(text: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    match unsigned.split_once('.') {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(unsigned),
    }
}

fn is_filled(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::Bool(_) | Value::Number(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Deserialize)]
    struct Fixture {
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        name: String,
        expr: Expr,
        values: Map<String, Value>,
        #[serde(default)]
        translatable: Vec<String>,
        #[serde(default)]
        locale: String,
        expected: bool,
    }

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!("../../../conformance/vectors/expr-cases.json")).unwrap()
    }

    #[test]
    fn expression_fixture_holds_valid_expressions() {
        let fixture = fixture();
        assert!(!fixture.cases.is_empty());
        for case in fixture.cases {
            let json = serde_json::to_value(&case.expr).unwrap();
            assert_eq!(
                serde_json::from_value::<Expr>(json).unwrap(),
                case.expr,
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn evaluates_every_shared_case() {
        for case in fixture().cases {
            let values = in_locale(&case.values, &case.translatable, &case.locale);
            assert_eq!(case.expr.evaluate(&values), case.expected, "{}", case.name);
        }
    }

    #[test]
    fn decimal_strings_are_plain() {
        for text in ["0", "-3", "02", "2.50", "-0.5"] {
            assert!(is_decimal(text), "{text}");
        }
        for text in ["", "-", "+2", "1.", ".5", "1e3", "0x10", " 2", "1.2.3", "--1", "١"] {
            assert!(!is_decimal(text), "{text}");
        }
        assert!(equals(&json!(-0.0), &json!("0")));
    }

    #[test]
    fn dates_and_times_have_one_text() {
        let text = |value: &str| date_time(&json!(value));
        assert_eq!(text("2026-12-02").as_deref(), Some("2026-12-02T00:00:00.000000000"));
        assert_eq!(
            text("2026-12-02T09:30").as_deref(),
            Some("2026-12-02T09:30:00.000000000")
        );
        assert_eq!(
            text("2026-12-02T09:30:15Z").as_deref(),
            Some("2026-12-02T09:30:15.000000000")
        );
        assert_eq!(
            text("2026-12-02T09:30:15.5Z").as_deref(),
            Some("2026-12-02T09:30:15.500000000")
        );
        assert_eq!(
            text("2026-12-02T09:30:15.123456789").as_deref(),
            Some("2026-12-02T09:30:15.123456789")
        );
        for value in [
            "",
            "2026-12-2",
            "2026-12-02Z",
            "2026-12-02T",
            "2026-12-02T9:30",
            "2026-12-02T09:30.5",
            "2026-12-02T09:30:15.",
            "2026-12-02T09:30:15.1234567890",
            "2026-12-02T09:30:15+07:00",
            "2026-12-02T09:30ZZ",
            "2026-12-02 09:30",
            "١٢٣٤-12-02",
        ] {
            assert_eq!(text(value), None, "{value}");
        }
        assert_eq!(date_time(&json!(20261202)), None);
    }
}
