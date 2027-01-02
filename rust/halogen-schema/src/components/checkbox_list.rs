use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, OptionGroup, OptionsFrom, Relationship, Responsive, SelectOption, is_false};
use crate::Icon;

/// A choice of several options shown as checkboxes, or of several records of a related model. The
/// wire carries the chosen options' values as a list.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckboxList {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The options, in the order they are shown, before those of the groups. A relationship's, and those
    /// of `record_options` and `options_from`, are loaded from the field-options endpoint instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The fields whose values the options depend on, which the renderer loads them for from the
    /// field-options endpoint.
    pub options_from: Option<OptionsFrom>,
    /// The options shown under a heading, after `options`, in the order they are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_groups: Vec<OptionGroup>,
    /// How many columns the checkboxes are laid out in at each size of their container. One below the first.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// The order the options fill the columns in. It defaults to across, row by row.
    pub grid_direction: Option<GridDirection>,
    /// Whether the list offers to check or uncheck every option at once, and those of each group.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bulk_toggleable: bool,
    /// Whether a search box above the options shows only those whose label, description or heading holds
    /// each word that is typed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable: bool,
    /// The text shown under an option's label, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub descriptions: BTreeMap<String, String>,
    /// Whether each option is drawn as a card, with its icon beside its label and its description under it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cards: bool,
    /// The icon on an option's card, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<String, Icon>,
    /// The values of the options that show but can't be checked, which the server refuses too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
    /// The fewest options to check. An empty list falls short of it too.
    pub min_items: Option<u32>,
    /// The most options that may be checked. The renderer stops offering more once they are.
    pub max_items: Option<u32>,
    /// The relationship whose related records are the options, when the field edits one.
    pub relationship: Option<Relationship>,
    /// Whether the options are those of a related value, which the server decides for each record and
    /// request: the field-options endpoint answers them as [`CheckboxListOptions`], for the record that
    /// `?record=` names, or for a new one without it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub record_options: bool,
}

builtin!(CheckboxList);

/// The options of a [`CheckboxList`] with `record_options`, which the field-options endpoint answers for one
/// record and request, in the order they are shown. A value that the record holds and that no option shows stays
/// checked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckboxListOptions {
    /// The options without a heading.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The options shown under a heading, after `options`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_groups: Vec<OptionGroup>,
    /// The values of the options that show but can't be checked, which the server refuses unless the record
    /// holds them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
}

/// The order in which a choice's options fill its columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GridDirection {
    /// Across, row by row, as text reads.
    Row,
    /// Down, column by column.
    Column,
}
