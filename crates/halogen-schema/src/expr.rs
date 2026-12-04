use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[cfg(test)]
use ts_rs::TS;

/// A condition on a form's live values, for the `visibleWhen`, `hiddenWhen`, `requiredWhen` and
/// `disabledWhen` props of a field. The browser evaluates it as the user edits the form, and the
/// server evaluates it again on the submitted values.
///
/// The values are the ones the form submits, so a field that submits nothing, because it is hidden
/// or disabled, reads as `null`, and so does a name that is not a field. Every evaluator must agree
/// with the cases in `fixtures/expr-cases.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
    /// Every condition holds. With none, it holds.
    And {
        /// The conditions.
        exprs: Vec<Expr>,
    },
    /// At least one condition holds. With none, it doesn't.
    Or {
        /// The conditions.
        exprs: Vec<Expr>,
    },
    /// The condition doesn't hold.
    Not {
        /// The condition.
        expr: Box<Expr>,
    },
}

impl Expr {
    /// Whether the condition holds over `values`, the form's values by field name.
    pub fn evaluate(&self, values: &Map<String, Value>) -> bool {
        let read = |field: &str| values.get(field).unwrap_or(&Value::Null);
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
            Self::And { exprs } => exprs.iter().all(|expr| expr.evaluate(values)),
            Self::Or { exprs } => exprs.iter().any(|expr| expr.evaluate(values)),
            Self::Not { expr } => !expr.evaluate(values),
        }
    }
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

/// Whether `text` writes a number in plain decimal: `-?[0-9]+(\.[0-9]+)?`.
fn is_decimal(text: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    match unsigned.split_once('.') {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(unsigned),
    }
}

/// `str::trim` strips Unicode's White_Space, which the TypeScript evaluator matches.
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
        expected: bool,
    }

    fn fixture() -> Fixture {
        serde_json::from_str(include_str!("../fixtures/expr-cases.json")).unwrap()
    }

    /// The fixture that the Rust and the TypeScript evaluators share holds valid expressions.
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
            assert_eq!(case.expr.evaluate(&case.values), case.expected, "{}", case.name);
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
}
