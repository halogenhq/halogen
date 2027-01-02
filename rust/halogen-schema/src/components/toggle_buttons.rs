use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, GridDirection, OptionsFrom, Responsive, SelectOption, is_false};
use crate::{ActionSize, Color, Icon};

/// A choice among options shown as buttons, each with its own color and icon. On a list column it
/// chooses several.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToggleButtons {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when no option is chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown. A `boolean` field without options offers `true`
    /// and `false`, which the renderer labels with the catalog's `values.true` and `values.false`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The fields whose values the options depend on, which the renderer loads them for from the
    /// field-options endpoint.
    pub options_from: Option<OptionsFrom>,
    /// The color of a chosen option's button, keyed by the option's value. It defaults to `primary`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<String, Color>,
    /// The icon on an option's button, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<String, Icon>,
    /// Whether the options are `true` and `false`, which the renderer sends as booleans rather than
    /// as the text of their values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// Whether the user chooses several options, which the renderer sends as a list of their values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub multiple: bool,
    /// Whether the buttons are joined into one control rather than spaced apart.
    #[serde(default, skip_serializing_if = "is_false")]
    pub grouped: bool,
    /// How many columns the buttons are laid out in at each size of their container. Without any, they sit in a
    /// row that wraps.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// The order the buttons fill the columns in. It defaults to across, row by row.
    pub grid_direction: Option<GridDirection>,
    /// The values of the options whose buttons show but can't be pressed, which the server refuses
    /// too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
    /// The tooltip of an option's button, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tooltips: BTreeMap<String, String>,
    /// The buttons' size. It defaults to a form control's, `md`.
    pub size: Option<ActionSize>,
    /// Whether the buttons show their icons alone, each named by its label and explained by its
    /// tooltip.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_button_labels: bool,
    /// Whether the buttons stretch to fill the field's width.
    #[serde(default, skip_serializing_if = "is_false")]
    pub full_width: bool,
}

builtin!(ToggleButtons);
