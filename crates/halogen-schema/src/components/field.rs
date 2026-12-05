use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, is_false};
use crate::{Expr, Icon, Operation};

/// The props every built-in field has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FieldBase {
    /// The column the field writes, which is also the input's key.
    pub name: String,
    /// The label of the input.
    pub label: String,
    /// Whether both the create and the edit page require a value.
    pub required: bool,
    /// The one page that requires a value, when only one does, such as a password required on create.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_on: Vec<Operation>,
    /// The pages that leave the field out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    /// Whether every page shows the field disabled. A disabled field submits nothing, and the server
    /// neither validates nor writes it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
    /// The pages that show the field disabled, when not all of them do.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_on: Vec<Operation>,
    /// Whether the field shows its value without letting the user change it. Like a disabled field,
    /// it submits nothing.
    #[serde(default, skip_serializing_if = "is_false")]
    pub read_only: bool,
    /// Text shown in the empty input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Text shown under the input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_text: Option<String>,
    /// A short note beside the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// The icon beside the hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_icon: Option<Icon>,
    /// Whether the label is only read out to screen readers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_label: bool,
    /// Whether the page focuses the field when it opens.
    #[serde(default, skip_serializing_if = "is_false")]
    pub autofocus: bool,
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
    /// Fills the field from another field's value as the user types it, until the user edits this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derive_from: Option<DeriveFrom>,
    /// Sends the form's state to the server when the field changes, whose `after_state_updated`
    /// answers with what it changed in the form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<LiveField>,
}

/// When a live field sends the form's state: as its value changes, unless it waits for the user to
/// leave it or to stop typing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LiveField {
    /// Whether it waits for the user to leave the field.
    #[serde(default, skip_serializing_if = "is_false")]
    pub on_blur: bool,
    /// How many milliseconds it waits after the last change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub debounce: Option<u32>,
}

/// Where a field takes its value from while the user hasn't edited it: another field's value, as
/// `using` turns it into this one's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct DeriveFrom {
    /// The field whose value this one follows.
    pub field: String,
    /// How the value of `field` becomes this field's.
    pub using: Derive,
}

/// How a field's value follows another's, in the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Derive {
    /// The value as a URL slug, as `laravel::str::Str::slug` writes it: "Hello, World!" is `hello-world`.
    Slug,
    /// The value as it is.
    Copy,
    /// The value in lowercase.
    Lowercase,
}

/// How many grid columns a component spans: a number, or `"full"` for every column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(TS), ts(type = "number | \"full\""))]
pub enum ColumnSpan {
    /// That many of the grid's columns.
    Columns(u8),
    /// Every column of the grid.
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
    fn behaviour_and_presentation_are_left_out_unless_set() {
        let plain = serde_json::to_value(field("slug")).unwrap();
        for absent in [
            "disabled",
            "disabledOn",
            "readOnly",
            "hint",
            "hintIcon",
            "hiddenLabel",
            "autofocus",
            "deriveFrom",
            "live",
        ] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
        let slug = FieldBase {
            disabled_on: vec![Operation::Edit],
            read_only: true,
            hint: Some("Lowercase".into()),
            hint_icon: Some(Icon::Info),
            hidden_label: true,
            autofocus: true,
            derive_from: Some(DeriveFrom {
                field: "title".into(),
                using: Derive::Slug,
            }),
            live: Some(LiveField {
                on_blur: true,
                debounce: None,
            }),
            ..field("slug")
        };
        let json = serde_json::to_value(&slug).unwrap();
        assert_eq!(json["disabledOn"], json!(["edit"]));
        assert_eq!(json["readOnly"], json!(true));
        assert_eq!(json["hintIcon"], json!("info"));
        assert_eq!(json["deriveFrom"], json!({ "field": "title", "using": "slug" }));
        assert_eq!(json["live"], json!({ "onBlur": true }));
        assert_eq!(serde_json::from_value::<FieldBase>(json).unwrap(), slug);
    }

    #[test]
    fn rejects_invalid_column_spans() {
        assert!(serde_json::from_value::<ColumnSpan>(json!("half")).is_err());
        assert!(serde_json::from_value::<ColumnSpan>(json!(300)).is_err());
    }
}
