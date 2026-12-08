use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{Responsive, is_false};
use crate::{Action, Color, Expr, Icon, Operation};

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
    /// Whether the label leaves out the mark that a required field shows.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_required_mark: bool,
    /// The one page that requires a value, when only one does, such as a password required on create.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_on: Vec<Operation>,
    /// The pages that leave the field out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    /// Whether the field keeps its value while a condition hides it: the form submits it, and the
    /// server validates and writes it, as it does a shown field's.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dehydrated_when_hidden: bool,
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
    /// HTML shown under the input in place of `helperText`, which the server rendered from Markdown
    /// and sanitized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub helper_text_html: Option<String>,
    /// A short note beside the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// HTML beside the label in place of `hint`, which the server rendered from Markdown and
    /// sanitized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_html: Option<String>,
    /// The color of the hint and its icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_color: Option<Color>,
    /// The icon beside the hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_icon: Option<Icon>,
    /// The tooltip of the hint's icon, which then shows as a button that the keyboard reaches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_icon_tooltip: Option<String>,
    /// Whether the label is only read out to screen readers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_label: bool,
    /// Whether the label sits beside the input rather than above it, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// What the label's row shows after the label, before the hint.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after_label: Vec<FieldSlot>,
    /// What shows under the input, after the helper text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub below_content: Vec<FieldSlot>,
    /// Whether the page focuses the field when it opens.
    #[serde(default, skip_serializing_if = "is_false")]
    pub autofocus: bool,
    /// How many of its grid's columns the component spans, which defaults to what its grid sets.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its grid that the component starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the component sits in its grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// The value the create page starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    /// Whether a policy decides who sees the field (`visible_to`): the page then tells no other user
    /// about it, such as by the focus that a user shows on it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub visible_to: bool,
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
    /// Whether the server validates the field once the user leaves it after changing it, through a
    /// Precognition request that names it alone, so its error shows before the form is submitted.
    #[serde(default, skip_serializing_if = "is_false")]
    pub live_validation: bool,
    /// The actions beside the hint, at the end of the label's row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hint_actions: Vec<FormAction>,
    /// The actions before the input, inside its box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prefix_actions: Vec<FormAction>,
    /// The actions after the input, inside its box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suffix_actions: Vec<FormAction>,
}

/// What a field shows in one of its slots: after its label, or under its input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FieldSlot {
    /// A short text, an icon, or both.
    #[serde(rename_all = "camelCase")]
    Text {
        /// The text.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// HTML in place of `text`, which the server rendered from Markdown and sanitized.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        html: Option<String>,
        /// The icon before the text.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        icon: Option<Icon>,
        /// The color of the text and its icon.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<Color>,
    },
    /// How many characters the field's value holds, out of its `maxLength` when it has one, as the
    /// user types.
    CharacterCount,
}

/// An action that a form shows beside a field or among its components. Without a `transform`, it runs
/// on the server at `{form}/form-actions/{name}` with the form's state as the browser holds it, and
/// answers with what it changed. With one, the browser runs the transform alone, without a request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct FormAction {
    /// The action's trigger and its confirmation.
    #[serde(flatten)]
    pub action: Action,
    /// What the action does in the browser alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<FormTransform>,
}

/// What an action that runs in the browser alone does with the form's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FormTransform {
    /// Sets `field` to the value of `from`, as `using` turns it into the field's, as if the user had
    /// typed it.
    Set {
        /// The field whose value the action sets.
        field: String,
        /// The field whose value the action reads.
        from: String,
        /// How the value of `from` becomes the field's.
        using: Derive,
    },
    /// Copies the value of `field` to the clipboard.
    Copy {
        /// The field whose value the action copies.
        field: String,
    },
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Derive {
    /// The value as a URL slug, as `laravel::str::Str::slug` writes it: "Hello, World!" is `hello-world`.
    Slug,
    /// The value as it is.
    Copy,
    /// The value in lowercase.
    Lowercase,
    /// The value in uppercase.
    Uppercase,
    /// The value without the whitespace at its start and end.
    Trim,
    /// The template's text with each `{name}` replaced by the value of the field `name`, an empty
    /// text for `null`, and `{{` and `}}` written as `{` and `}`, as in `"{first_name} {last_name}"`.
    Template(String),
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
            "dehydratedWhenHidden",
            "live",
            "hintActions",
            "prefixActions",
            "suffixActions",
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
    fn presentation_and_slots_take_their_camel_case_keys() {
        let url = FieldBase {
            without_required_mark: true,
            hint_html: Some("Use <strong>https</strong>.".into()),
            hint_color: Some(Color::Warning),
            hint_icon: Some(Icon::Info),
            hint_icon_tooltip: Some("Search engines read it.".into()),
            inline_label: true,
            live_validation: true,
            after_label: vec![FieldSlot::Text {
                text: Some("Public".into()),
                html: None,
                icon: Some(Icon::Globe),
                color: None,
            }],
            below_content: vec![FieldSlot::CharacterCount],
            ..field("canonical_url")
        };
        let json = serde_json::to_value(&url).unwrap();
        assert_eq!(json["withoutRequiredMark"], json!(true));
        assert_eq!(json["hintHtml"], json!("Use <strong>https</strong>."));
        assert_eq!(json["hintColor"], json!("warning"));
        assert_eq!(json["hintIconTooltip"], json!("Search engines read it."));
        assert_eq!(json["inlineLabel"], json!(true));
        assert_eq!(json["liveValidation"], json!(true));
        assert_eq!(
            json["afterLabel"],
            json!([{ "type": "text", "text": "Public", "icon": "globe" }])
        );
        assert_eq!(json["belowContent"], json!([{ "type": "characterCount" }]));
        assert_eq!(serde_json::from_value::<FieldBase>(json).unwrap(), url);
        let plain = serde_json::to_value(field("title")).unwrap();
        for absent in [
            "withoutRequiredMark",
            "helperTextHtml",
            "hintHtml",
            "hintColor",
            "hintIconTooltip",
            "inlineLabel",
            "liveValidation",
            "afterLabel",
            "belowContent",
        ] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn a_form_action_runs_on_the_server_unless_it_has_a_transform() {
        let regenerate = FormAction {
            action: Action {
                name: "regenerate-api-token".into(),
                label: "Regenerate".into(),
                requires_confirmation: true,
                ..Action::default()
            },
            transform: None,
        };
        let copy = FormAction {
            action: Action {
                name: "copy".into(),
                label: "Copy".into(),
                ..Action::default()
            },
            transform: Some(FormTransform::Copy {
                field: "api_token".into(),
            }),
        };
        let generate = FormTransform::Set {
            field: "slug".into(),
            from: "title".into(),
            using: Derive::Slug,
        };
        let token = FieldBase {
            suffix_actions: vec![regenerate, copy],
            hint_actions: vec![FormAction {
                transform: Some(generate),
                ..FormAction::default()
            }],
            ..field("api_token")
        };
        let json = serde_json::to_value(&token).unwrap();
        assert_eq!(
            json["suffixActions"],
            json!([
                { "name": "regenerate-api-token", "label": "Regenerate", "requiresConfirmation": true },
                {
                    "name": "copy",
                    "label": "Copy",
                    "requiresConfirmation": false,
                    "transform": { "type": "copy", "field": "api_token" },
                },
            ])
        );
        assert_eq!(
            json["hintActions"][0]["transform"],
            json!({ "type": "set", "field": "slug", "from": "title", "using": "slug" })
        );
        assert!(json.get("prefixActions").is_none());
        assert_eq!(serde_json::from_value::<FieldBase>(json).unwrap(), token);
    }

    #[test]
    fn a_template_derivation_carries_its_template() {
        let name = FieldBase {
            dehydrated_when_hidden: true,
            derive_from: Some(DeriveFrom {
                field: "first_name".into(),
                using: Derive::Template("{first_name} {last_name}".into()),
            }),
            ..field("name")
        };
        let json = serde_json::to_value(&name).unwrap();
        assert_eq!(json["dehydratedWhenHidden"], json!(true));
        assert_eq!(
            json["deriveFrom"],
            json!({ "field": "first_name", "using": { "template": "{first_name} {last_name}" } })
        );
        assert_eq!(serde_json::from_value::<FieldBase>(json).unwrap(), name);
        for (using, json) in [(Derive::Uppercase, json!("uppercase")), (Derive::Trim, json!("trim"))] {
            assert_eq!(serde_json::to_value(using).unwrap(), json);
        }
    }

    #[test]
    fn rejects_invalid_column_spans() {
        assert!(serde_json::from_value::<ColumnSpan>(json!("half")).is_err());
        assert!(serde_json::from_value::<ColumnSpan>(json!(300)).is_err());
    }
}
