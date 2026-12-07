use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility};
use crate::{Component, Icon, Operation};

/// A form filled in one `Step` at a time. The server validates each step's fields before the next
/// one opens, over the Precognition protocol on the form's own route, and the form submits on the
/// last step. The page keeps the open step's `key` in the `step` query string. On the View page,
/// and wherever the form is disabled, every step can be opened.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Wizard {
    /// The pages on which every step can be opened from the list of steps, without validating the
    /// steps before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skippable_on: Vec<Operation>,
    /// The `key` of the step that opens when the URL names none. It defaults to the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_step: Option<String>,
    /// The text of the button that submits the form on the last step, rather than the page's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    /// The icon of a step that the user has completed. It defaults to a check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_icon: Option<Icon>,
    /// How many of its parent's grid columns the wizard spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the wizard starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the wizard sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the wizard is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The steps: `Step` components.
    pub children: Vec<Component>,
}

builtin!(Wizard);

/// One step of a [`Wizard`], whose components are laid out in its own `columns`, or else like the
/// form's. A step that its conditions hide is skipped.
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
    /// The columns that the step lays its components out in. Without them, it lays them out in its
    /// form's.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// When the step is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The fields and layouts of the step.
    pub children: Vec<Component>,
}

builtin!(Step);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ContainerSize;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Expr, TextInput};

    #[test]
    fn round_trips_with_its_steps() {
        let wizard = BuiltinComponent::Wizard(Wizard {
            column_start: Responsive::default().at(ContainerSize::Md, 2),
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
                    ..Step::default()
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

    #[test]
    fn round_trips_with_its_options() {
        let wizard = round_trip(BuiltinComponent::Wizard(Wizard {
            skippable_on: vec![Operation::Edit],
            start_step: Some("schedule".into()),
            submit_label: Some("Schedule the issue".into()),
            completed_icon: Some(Icon::CircleCheck),
            children: vec![
                Step {
                    key: "schedule".into(),
                    label: "Schedule".into(),
                    columns: 2.into(),
                    visibility: Visibility {
                        hidden_when: Some(Expr::IsTrue { field: "sent".into() }),
                        ..Visibility::default()
                    },
                    ..Step::default()
                }
                .into(),
            ],
            ..Wizard::default()
        }));
        assert_eq!(wizard["skippableOn"], json!(["edit"]));
        assert_eq!(
            (&wizard["startStep"], &wizard["submitLabel"], &wizard["completedIcon"]),
            (&json!("schedule"), &json!("Schedule the issue"), &json!("circle-check"))
        );
        assert_eq!(wizard["children"][0]["columns"], json!({ "default": 2 }));
        assert_eq!(
            wizard["children"][0]["hiddenWhen"],
            json!({ "op": "isTrue", "field": "sent" })
        );
    }
}
