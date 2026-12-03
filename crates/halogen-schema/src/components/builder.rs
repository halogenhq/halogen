use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::repeater::{allowed, is_allowed};
use super::{Breakpoints, FieldBase, is_false};
use crate::Component;

/// A list of blocks, each of one of its `blocks`' types and filling that block's form. The value is a
/// JSON array of `{ "type": .., "data": .. }` objects, `data` holding the values of the block's
/// fields by name, and a block's errors are keyed by its path, such as `content.0.data.title`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Builder {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The types of block that the list takes, in the order the renderer offers them.
    pub blocks: Vec<BuilderBlock>,
    /// The fewest blocks the list takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u32>,
    /// The most blocks the list takes, past which it can't add one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
    /// The label of the button that adds a block. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_action_label: Option<String>,
    /// Whether the user may add blocks.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub addable: bool,
    /// Whether the user may delete blocks.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub deletable: bool,
    /// Whether the user may move blocks up and down.
    #[serde(default = "allowed", skip_serializing_if = "is_allowed")]
    pub reorderable: bool,
    /// Whether the user may add a copy of a block after it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cloneable: bool,
    /// Whether the user can collapse each block.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether collapsible blocks start collapsed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            field: FieldBase::default(),
            blocks: Vec::new(),
            min_items: None,
            max_items: None,
            add_action_label: None,
            addable: true,
            deletable: true,
            reorderable: true,
            cloneable: false,
            collapsible: false,
            collapsed: false,
        }
    }
}

builtin!(Builder);

/// A type of block of a [`Builder`]: the `type` its blocks carry, and the form of its `children`
/// that their `data` fills, laid out in its `columns`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct BuilderBlock {
    /// The block's type, which each item stores beside its data.
    pub name: String,
    /// The block's name in the menu that adds one, and on its items.
    pub label: String,
    /// The columns that each block lays its children out in.
    pub columns: Breakpoints<u8>,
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
            deletable: false,
            collapsed: true,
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
                    "columns": { "sm": 2 },
                    "children": [{ "component": "TextInput", "name": "content", "label": "Label", "required": false }],
                }],
                "maxItems": 5,
                "addActionLabel": "Add block",
                "deletable": false,
                "collapsed": true,
            })
        );
    }
}
