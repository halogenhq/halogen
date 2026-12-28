use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, OptionGroup, Relationship, Responsive, SelectOption, is_false};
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
    /// of `record_options`, are loaded from the field-options endpoint instead.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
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
                .map(|(value, label)| SelectOption::new(value, label))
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
        assert_eq!(audiences["columns"], json!({ "default": 2 }));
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
            "optionGroups",
            "recordOptions",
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

    #[test]
    fn round_trips_its_groups_and_the_options_of_a_record() {
        let option = |value: &str, label: &str| SelectOption::new(value, label);
        let channels = round_trip(BuiltinComponent::CheckboxList(CheckboxList {
            field: field("channels"),
            options: vec![option("web", "Website")],
            option_groups: vec![OptionGroup {
                label: "Print".into(),
                options: vec![option("print", "Quarterly"), option("flyer", "Flyer")],
            }],
            disabled_options: vec!["flyer".into()],
            ..CheckboxList::default()
        }));
        assert_eq!(
            channels["optionGroups"],
            json!([{ "label": "Print", "options": [
                { "value": "print", "label": "Quarterly" },
                { "value": "flyer", "label": "Flyer" },
            ] }])
        );
        let permissions = round_trip(BuiltinComponent::CheckboxList(CheckboxList {
            field: field("permissions"),
            record_options: true,
            ..CheckboxList::default()
        }));
        assert_eq!(permissions["recordOptions"], json!(true));

        let answer = round_trip(CheckboxListOptions {
            option_groups: vec![OptionGroup {
                label: "Posts".into(),
                options: vec![SelectOption {
                    description: Some("PostPolicy::update".into()),
                    ..option("PostPolicy::update", "Edit")
                }],
            }],
            disabled_options: vec!["PostPolicy::update".into()],
            ..CheckboxListOptions::default()
        });
        assert!(answer.get("options").is_none());
        assert_eq!(
            answer["optionGroups"][0]["options"][0]["description"],
            json!("PostPolicy::update")
        );
        assert_eq!(answer["disabledOptions"], json!(["PostPolicy::update"]));
    }
}
