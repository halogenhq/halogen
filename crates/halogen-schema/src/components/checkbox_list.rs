use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, FieldBase, Relationship, SelectOption, is_false};

/// A choice of several options shown as checkboxes, or of several records of a related model. The
/// wire carries the chosen options' values as a list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CheckboxList {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The options, in the order they are shown. A relationship's are loaded from the field-options
    /// endpoint instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// How many columns the checkboxes are laid out in at each breakpoint. One below the first.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub columns: Breakpoints<u8>,
    /// The order the options fill the columns in. It defaults to across, row by row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid_direction: Option<GridDirection>,
    /// Whether the list offers to check or uncheck every option at once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bulk_toggleable: bool,
    /// Whether a search box above the options shows only those whose label holds what is typed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable: bool,
    /// The text shown under an option's label, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub descriptions: BTreeMap<String, String>,
    /// The values of the options that show but can't be checked, which the server refuses too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
    /// The fewest options that may be checked, when any is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u32>,
    /// The most options that may be checked. The renderer stops offering more once they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
    /// The relationship whose related records are the options, when the field edits one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<Relationship>,
}

builtin!(CheckboxList);

/// The order in which a choice's options fill its columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum GridDirection {
    /// Across, row by row, as text reads.
    Row,
    /// Down, column by column.
    Column,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips_with_options_or_a_relationship() {
        let audiences = round_trip(BuiltinComponent::CheckboxList(CheckboxList {
            field: field("audiences"),
            options: [("beginners", "Beginners"), ("experts", "Experts")]
                .map(|(value, label)| SelectOption {
                    value: value.into(),
                    label: label.into(),
                })
                .into(),
            columns: 2.into(),
            bulk_toggleable: true,
            ..CheckboxList::default()
        }));
        assert_eq!(audiences["component"], json!("CheckboxList"));
        assert_eq!(
            audiences["options"][1],
            json!({ "value": "experts", "label": "Experts" })
        );
        assert_eq!(audiences["columns"], json!({ "sm": 2 }));
        assert_eq!(audiences["bulkToggleable"], json!(true));
        assert!(audiences.get("relationship").is_none());

        let tags = round_trip(BuiltinComponent::CheckboxList(CheckboxList {
            field: field("tags"),
            relationship: Some(Relationship {
                title_attribute: "name".into(),
                ..Relationship::default()
            }),
            ..CheckboxList::default()
        }));
        assert_eq!(tags["relationship"], json!({ "titleAttribute": "name" }));
        for absent in [
            "options",
            "columns",
            "gridDirection",
            "bulkToggleable",
            "searchable",
            "descriptions",
            "disabledOptions",
            "minItems",
            "maxItems",
        ] {
            assert!(tags.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn round_trips_its_search_descriptions_and_limits() {
        let audiences = round_trip(BuiltinComponent::CheckboxList(CheckboxList {
            field: field("audiences"),
            grid_direction: Some(GridDirection::Column),
            searchable: true,
            descriptions: BTreeMap::from([("experts".into(), "Who ship Rust.".into())]),
            disabled_options: vec!["students".into()],
            min_items: Some(1),
            max_items: Some(2),
            ..CheckboxList::default()
        }));
        assert_eq!(
            (&audiences["gridDirection"], &audiences["searchable"]),
            (&json!("column"), &json!(true))
        );
        assert_eq!(audiences["descriptions"], json!({ "experts": "Who ship Rust." }));
        assert_eq!(audiences["disabledOptions"], json!(["students"]));
        assert_eq!((&audiences["minItems"], &audiences["maxItems"]), (&json!(1), &json!(2)));
    }
}
