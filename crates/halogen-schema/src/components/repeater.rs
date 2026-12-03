use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, FieldBase, is_false};
use crate::Component;

/// A list of items that each fill the form of its `children`, laid out in its `columns`. The value
/// is a JSON array of objects, each the values of an item's fields by name, and an item's errors
/// are keyed by its path, such as `members.0.name`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Repeater {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The columns that each item lays its children out in.
    pub columns: Breakpoints<u8>,
    /// The fewest items the list takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u32>,
    /// The most items the list takes, past which it can't add one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
    /// The field of each item whose value labels the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_label: Option<String>,
    /// The label of the button that adds an item. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_action_label: Option<String>,
    /// Whether the user may add items.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub addable: bool,
    /// Whether the user may delete items.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub deletable: bool,
    /// Whether the user may move items up and down.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub reorderable: bool,
    /// Whether the user may add a copy of an item after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cloneable: bool,
    /// Whether the user can collapse each item.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether collapsible items start collapsed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// The fields and layouts of each item.
    pub children: Vec<Component>,
}

impl Default for Repeater {
    fn default() -> Self {
        Self {
            field: FieldBase::default(),
            columns: Breakpoints::default(),
            min_items: None,
            max_items: None,
            item_label: None,
            add_action_label: None,
            addable: true,
            deletable: true,
            reorderable: true,
            cloneable: false,
            collapsible: false,
            collapsed: false,
            children: Vec::new(),
        }
    }
}

pub(super) fn allowed() -> bool {
    true
}

pub(super) fn is_allowed(allowed: &bool) -> bool {
    *allowed
}

builtin!(Repeater);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_with_its_children() {
        let members = round_trip(BuiltinComponent::Repeater(Repeater {
            field: field("members"),
            columns: 2.into(),
            min_items: Some(1),
            max_items: Some(5),
            item_label: Some("name".into()),
            add_action_label: Some("Add member".into()),
            reorderable: false,
            cloneable: true,
            collapsible: true,
            children: vec![
                TextInput {
                    field: field("name"),
                    ..TextInput::default()
                }
                .into(),
            ],
            ..Repeater::default()
        }));
        assert_eq!(
            members,
            json!({
                "component": "Repeater",
                "name": "members",
                "label": "Label",
                "required": false,
                "columns": { "sm": 2 },
                "minItems": 1,
                "maxItems": 5,
                "itemLabel": "name",
                "addActionLabel": "Add member",
                "reorderable": false,
                "cloneable": true,
                "collapsible": true,
                "children": [{ "component": "TextInput", "name": "name", "label": "Label", "required": false }],
            })
        );

        let plain = round_trip(BuiltinComponent::Repeater(Repeater {
            field: field("members"),
            ..Repeater::default()
        }));
        for absent in [
            "addable",
            "deletable",
            "reorderable",
            "cloneable",
            "collapsed",
            "minItems",
        ] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }
}
