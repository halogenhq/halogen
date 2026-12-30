use serde::{Deserialize, Serialize};

use super::{ColumnSpan, Responsive, Visibility};
use crate::{Component, Icon, Operation};

/// A form filled in one `Step` at a time. The server validates each step's fields before the next
/// one opens, over the Precognition protocol on the form's own route, and the form submits on the
/// last step. The page keeps the open step's `key` in the `step` query string. On the View page,
/// and wherever the form is disabled, every step can be opened.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wizard {
    /// The pages on which every step can be opened from the list of steps, without validating the
    /// steps before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skippable_on: Vec<Operation>,
    /// The `key` of the step that opens when the URL names none. It defaults to the first.
    pub start_step: Option<String>,
    /// The text of the button that submits the form on the last step, rather than the page's own.
    pub submit_label: Option<String>,
    /// The icon of a step that the user has completed. It defaults to a check.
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
/// form's. A step that its expressions hide is skipped.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// The step's value in the `step` query string: the slug of its label.
    pub key: String,
    /// The step's name.
    pub label: String,
    /// The text under the step's name.
    pub description: Option<String>,
    /// The icon of the step.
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
