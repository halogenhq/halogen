use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Alignment, FieldBase, FormAction, Responsive, is_false};
use crate::Component;

/// A list of items that each fill the form of its `children`, laid out in its `columns`. The value
/// is a JSON array of objects, each the values of an item's fields by name, and an item's errors
/// are keyed by its path, such as `members.0.name`. The items show as cards, one under another or
/// in its `grid`, as the rows of its `table`, or, `simple`, as their one field each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Repeater {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The columns that each item lays its children out in.
    pub columns: Responsive<u8>,
    /// The fewest items the list takes, which a form without a value starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u32>,
    /// How many items a form without a value starts with, when more than `min_items`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_items: Option<u32>,
    /// The most items the list takes, past which it can't add one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
    /// The field of each item whose value labels the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_label: Option<String>,
    /// Whether each item's heading starts with its position in the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub item_numbers: bool,
    /// Whether a long heading of an item is cut to one line, as it is unless the repeater says not.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub truncate_item_label: bool,
    /// The label of the button that adds an item. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_action_label: Option<String>,
    /// Where the button that adds an item sits under the list: at its start unless set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_action_alignment: Option<Alignment>,
    /// Whether a button between two items adds one there.
    #[serde(default, skip_serializing_if = "is_false")]
    pub add_between: bool,
    /// Whether the user may add items.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub addable: bool,
    /// Whether the user may delete items.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub deletable: bool,
    /// Whether the user may move items, by dragging them or with the keyboard.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub reorderable: bool,
    /// Whether each item also has buttons that move it up and down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable_with_buttons: bool,
    /// Whether deleting an item asks the user to confirm first.
    #[serde(default, skip_serializing_if = "is_false")]
    pub requires_delete_confirmation: bool,
    /// Whether the user may add a copy of an item after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cloneable: bool,
    /// Whether the user can collapse each item.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether collapsible items start collapsed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// Whether the items take less room: tighter cards, or a table's tighter cells.
    #[serde(default, skip_serializing_if = "is_false")]
    pub compact: bool,
    /// The columns that the cards of the items are laid out in, one under another when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<Responsive<u8>>,
    /// The columns of the table whose rows are the items, each heading the cell of the component
    /// of `children` in the same place. Empty for cards.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<RepeaterColumn>,
    /// Whether each item shows its one field alone, without a card or a heading.
    #[serde(default, skip_serializing_if = "is_false")]
    pub simple: bool,
    /// The actions on each item beside its own buttons, which the browser runs on the item's values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_item_actions: Vec<FormAction>,
    /// The fields and layouts of each item.
    pub children: Vec<Component>,
}

/// A column of a [`Repeater`]'s `table`, which heads the cells of one of its components.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RepeaterColumn {
    /// The header, which screen readers read out even when it is hidden.
    pub label: String,
    /// Whether the header is hidden from sight.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_header_label: bool,
    /// Whether the header carries the required mark.
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
    /// Whether a long header wraps onto more lines.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_header: bool,
    /// How the header and its cells align.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Alignment>,
    /// The column's width, as a CSS length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
}

impl Default for Repeater {
    fn default() -> Self {
        Self {
            field: FieldBase::default(),
            columns: Responsive::default(),
            min_items: None,
            default_items: None,
            max_items: None,
            item_label: None,
            item_numbers: false,
            truncate_item_label: true,
            add_action_label: None,
            add_action_alignment: None,
            add_between: false,
            addable: true,
            deletable: true,
            reorderable: true,
            reorderable_with_buttons: false,
            requires_delete_confirmation: false,
            cloneable: false,
            collapsible: false,
            collapsed: false,
            compact: false,
            grid: None,
            table: Vec::new(),
            simple: false,
            extra_item_actions: Vec::new(),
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
                "columns": { "default": 2 },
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
            "reorderableWithButtons",
            "cloneable",
            "collapsed",
            "minItems",
            "defaultItems",
            "itemNumbers",
            "truncateItemLabel",
            "addActionAlignment",
            "addBetween",
            "requiresDeleteConfirmation",
            "compact",
            "grid",
            "table",
            "simple",
            "extraItemActions",
        ] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn round_trips_its_modes_and_ordering() {
        let lines = round_trip(BuiltinComponent::Repeater(Repeater {
            field: field("lines"),
            default_items: Some(2),
            item_numbers: true,
            truncate_item_label: false,
            add_action_alignment: Some(Alignment::End),
            add_between: true,
            reorderable_with_buttons: true,
            requires_delete_confirmation: true,
            compact: true,
            table: vec![RepeaterColumn {
                label: "Title".into(),
                required: true,
                width: Some("12rem".into()),
                ..RepeaterColumn::default()
            }],
            ..Repeater::default()
        }));
        assert_eq!(
            (
                &lines["defaultItems"],
                &lines["itemNumbers"],
                &lines["truncateItemLabel"]
            ),
            (&json!(2), &json!(true), &json!(false))
        );
        assert_eq!(
            (
                &lines["addActionAlignment"],
                &lines["addBetween"],
                &lines["reorderableWithButtons"]
            ),
            (&json!("end"), &json!(true), &json!(true))
        );
        assert_eq!(
            (&lines["requiresDeleteConfirmation"], &lines["compact"]),
            (&json!(true), &json!(true))
        );
        assert_eq!(
            lines["table"],
            json!([{ "label": "Title", "required": true, "width": "12rem" }])
        );
    }
}
