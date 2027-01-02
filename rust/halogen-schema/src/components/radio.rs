use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, GridDirection, OptionsFrom, Responsive, SelectOption, is_false};
use crate::Icon;

/// A choice of one option among radio buttons, all shown at once.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Radio {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when no option is chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown. A `boolean` radio without options offers `true`
    /// and `false`, which the renderer labels with the catalog's `values.true` and `values.false`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The fields whose values the options depend on, which the renderer loads them for from the
    /// field-options endpoint.
    pub options_from: Option<OptionsFrom>,
    /// The text shown under an option's label, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub descriptions: BTreeMap<String, String>,
    /// Whether each option is drawn as a card, with its icon beside its label and its description under it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cards: bool,
    /// The icon on an option's card, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<String, Icon>,
    /// Whether the options are `true` and `false`, which the renderer sends as booleans rather than
    /// as the text of their values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// Whether the options are laid out in a row rather than stacked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline: bool,
    /// How many columns the options are laid out in at each size of their container. One below the first.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// The order the options fill the columns in. It defaults to across, row by row.
    pub grid_direction: Option<GridDirection>,
    /// The values of the options that show but can't be chosen, which the server refuses too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
}

builtin!(Radio);
