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
    /// Whether the list offers to check or uncheck every option at once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bulk_toggleable: bool,
    /// The relationship whose related records are the options, when the field edits one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<Relationship>,
}

builtin!(CheckboxList);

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
            relationship: None,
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
        for absent in ["options", "columns", "bulkToggleable"] {
            assert!(tags.get(absent).is_none(), "{absent}");
        }
    }
}
