use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, Relationship, is_false};

/// A choice of a record of a related model whose records nest, such as a category under its parent,
/// shown as a tree. The field-options endpoint serves every option with the `parent` it sits under.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TreeSelect {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when the choice is cleared.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The relationship whose related records are the tree's items.
    pub relationship: Relationship,
    /// Whether every branch starts expanded, rather than only those above the chosen record.
    #[serde(default, skip_serializing_if = "is_false")]
    pub expanded: bool,
}

builtin!(TreeSelect);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips_with_its_relationship() {
        let parent = round_trip(BuiltinComponent::TreeSelect(TreeSelect {
            field: field("parent_id"),
            nullable: true,
            relationship: Relationship {
                title_attribute: "name".into(),
                ignore_record: true,
                ..Relationship::default()
            },
            expanded: false,
        }));
        assert_eq!(parent["component"], "TreeSelect");
        assert_eq!(
            parent["relationship"],
            json!({ "titleAttribute": "name", "ignoreRecord": true })
        );
        assert!(parent.get("expanded").is_none());
    }
}
