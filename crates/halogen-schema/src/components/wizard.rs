use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan};
use crate::{Component, Icon};

/// A form filled in one `Step` at a time. The server validates each step's fields before the next
/// one opens, over the Precognition protocol on the form's own route, and the form submits on the
/// last step. The page keeps the open step's `key` in the `step` query string.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Wizard {
    /// How many of its parent's grid columns the wizard spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the wizard starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// The steps: `Step` components.
    pub children: Vec<Component>,
}

builtin!(Wizard);

/// One step of a [`Wizard`], whose components are laid out like the form's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// The step's value in the `step` query string: the slug of its label.
    pub key: String,
    /// The step's name.
    pub label: String,
    /// The text under the step's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The icon of the step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The fields and layouts of the step.
    pub children: Vec<Component>,
}

builtin!(Step);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_with_its_steps() {
        let wizard = BuiltinComponent::Wizard(Wizard {
            column_start: Breakpoints {
                md: Some(2),
                ..Breakpoints::default()
            },
            children: vec![
                Step {
                    key: "account".into(),
                    label: "Account".into(),
                    description: Some("Who signs in.".into()),
                    icon: Some(Icon::User),
                    children: vec![
                        TextInput {
                            field: field("email"),
                            ..TextInput::default()
                        }
                        .into(),
                    ],
                }
                .into(),
                Step {
                    key: "profile".into(),
                    label: "Profile".into(),
                    ..Step::default()
                }
                .into(),
            ],
            ..Wizard::default()
        });
        let json = round_trip(wizard.clone());
        assert_eq!(
            json,
            json!({
                "component": "Wizard",
                "columnStart": { "md": 2 },
                "children": [
                    {
                        "component": "Step",
                        "key": "account",
                        "label": "Account",
                        "description": "Who signs in.",
                        "icon": "user",
                        "children": [{ "component": "TextInput", "name": "email", "label": "Label", "required": false }],
                    },
                    { "component": "Step", "key": "profile", "label": "Profile", "children": [] },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(wizard)).unwrap(), json);
    }
}
