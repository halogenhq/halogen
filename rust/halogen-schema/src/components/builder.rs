use serde::{Deserialize, Serialize};

use super::{FieldBase, Responsive, is_false};
use crate::{Component, Icon};

/// A list of blocks, each of one of its `blocks`' types and filling that block's form. The value is a
/// JSON array of `{ "type": .., "data": .. }` objects, `data` holding the values of the block's
/// fields by name, and a block's errors are keyed by its path, such as `content.0.data.title`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Builder {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The types of block that the list takes, in the order the renderer offers them.
    pub blocks: Vec<BuilderBlock>,
    /// The fewest blocks the list takes.
    pub min_items: Option<u32>,
    /// The most blocks the list takes, past which it can't add one.
    pub max_items: Option<u32>,
    /// The label of the button that adds a block. The renderer's default is the catalog's.
    pub add_action_label: Option<String>,
    /// Whether a button between two blocks adds one there.
    #[serde(default, skip_serializing_if = "is_false")]
    pub add_between: bool,
    /// Prevents adding to the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_adding: bool,
    /// Prevents deleting from the list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_deleting: bool,
    /// Keeps the list in its original order.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_reordering: bool,
    /// Whether the handle alone moves a block, without the buttons that move it up and down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_reordering_buttons: bool,
    /// Whether deleting a block asks the user to confirm first.
    #[serde(default, skip_serializing_if = "is_false")]
    pub requires_delete_confirmation: bool,
    /// Whether the user may add a copy of a block after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cloneable: bool,
    /// Whether the user can collapse each block.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether collapsible blocks start collapsed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// Whether the picker filters the types of block by label as the user types.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable: bool,
    /// Whether each block's heading carries its type's icon, which the picker shows anyway.
    #[serde(default, skip_serializing_if = "is_false")]
    pub block_icons: bool,
    /// Whether each block shows its values as a View page would, and its form only once the user
    /// edits it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub block_previews: bool,
}

builtin!(Builder);

/// A type of block of a [`Builder`]: the `type` its blocks carry, and the form of its `children`
/// that their `data` fills, laid out in its `columns`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuilderBlock {
    /// The block's type, which each item stores beside its data.
    pub name: String,
    /// The block's name in the menu that adds one, and on its items.
    pub label: String,
    /// The icon beside the block's name in the picker, and with `blockIcons`, on its items.
    pub icon: Option<Icon>,
    /// The heading of the picker's group that offers the block, none for the blocks that the picker
    /// offers first, under no heading.
    pub group: Option<String>,
    /// The most blocks of this type the list takes, past which the picker no longer offers it.
    pub max_items: Option<u32>,
    /// The columns that each block lays its children out in.
    pub columns: Responsive<u8>,
    /// The fields and layouts of each block of this type.
    pub children: Vec<Component>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_with_its_blocks() {
        let content = round_trip(BuiltinComponent::Builder(Builder {
            field: field("content"),
            blocks: vec![BuilderBlock {
                name: "heading".into(),
                label: "Heading".into(),
                icon: Some(Icon::Heading2),
                group: Some("Text".into()),
                max_items: Some(1),
                columns: 2.into(),
                children: vec![
                    TextInput {
                        field: field("content"),
                        ..TextInput::default()
                    }
                    .into(),
                ],
            }],
            max_items: Some(5),
            add_action_label: Some("Add block".into()),
            without_deleting: true,
            collapsed: true,
            searchable: true,
            block_icons: true,
            block_previews: true,
            ..Builder::default()
        }));
        assert_eq!(
            content,
            json!({
                "component": "Builder",
                "name": "content",
                "label": "Label",
                "required": false,
                "blocks": [{
                    "name": "heading",
                    "label": "Heading",
                    "icon": "heading-2",
                    "group": "Text",
                    "maxItems": 1,
                    "columns": { "default": 2 },
                    "children": [{ "component": "TextInput", "name": "content", "label": "Label", "required": false }],
                }],
                "maxItems": 5,
                "addActionLabel": "Add block",
                "withoutDeleting": true,
                "collapsed": true,
                "searchable": true,
                "blockIcons": true,
                "blockPreviews": true,
            })
        );

        let plain = round_trip(BuiltinComponent::Builder(Builder {
            field: field("content"),
            ..Builder::default()
        }));
        for absent in ["searchable", "blockIcons", "blockPreviews"] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }
}
