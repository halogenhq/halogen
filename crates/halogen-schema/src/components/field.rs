use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::Breakpoints;
use crate::{Expr, Operation};

/// The props every built-in field has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FieldBase {
    /// The column the field writes, which is also the input's key.
    pub name: String,
    pub label: String,
    /// Whether both the create and the edit page require a value.
    pub required: bool,
    /// The one page that requires a value, when only one does, such as a password required on create.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_on: Vec<Operation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_text: Option<String>,
    /// How many of its grid's columns the component spans, which defaults to what its grid sets.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its grid that the component starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// The value the create page starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    /// Shows the field only while the condition holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_when: Option<Expr>,
    /// Hides the field while the condition holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_when: Option<Expr>,
    /// Requires a value while the condition holds, on top of `required` and `requiredOn`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_when: Option<Expr>,
    /// Disables the field while the condition holds. A disabled field submits nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_when: Option<Expr>,
}

/// How many grid columns a component spans: a number, or `"full"` for every column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(TS), ts(type = "number | \"full\""))]
pub enum ColumnSpan {
    Columns(u8),
    Full,
}

impl Serialize for ColumnSpan {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Columns(columns) => serializer.serialize_u8(*columns),
            Self::Full => serializer.serialize_str("full"),
        }
    }
}

impl<'de> Deserialize<'de> for ColumnSpan {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let span = Value::deserialize(deserializer)?;
        match &span {
            Value::String(full) if full == "full" => return Ok(Self::Full),
            Value::Number(columns) => {
                if let Some(columns) = columns.as_u64().and_then(|n| u8::try_from(n).ok()) {
                    return Ok(Self::Columns(columns));
                }
            }
            _ => {}
        }
        Err(de::Error::custom(format_args!(
            "invalid column span {span}, expected a number or \"full\""
        )))
    }
}

/// A field named `name` and labelled `Label`, for the component tests.
#[cfg(test)]
pub(crate) fn field(name: &str) -> FieldBase {
    FieldBase {
        name: name.into(),
        label: "Label".into(),
        ..FieldBase::default()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn rejects_invalid_column_spans() {
        assert!(serde_json::from_value::<ColumnSpan>(json!("half")).is_err());
        assert!(serde_json::from_value::<ColumnSpan>(json!(300)).is_err());
    }
}
