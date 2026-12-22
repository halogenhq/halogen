use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};
use crate::{Icon, IconNodes};

/// An icon input: it picks an icon by its drawing and writes its name, such as `newspaper` or
/// `custom:phosphor-icons-house`. The field-options endpoint answers its search as [`IconOptions`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconPicker {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which a button clears the icon to.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
}

builtin!(IconPicker);

/// The icons that an [`IconPicker`] finds for a search, which the field-options endpoint answers a
/// page at a time.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconOptions {
    /// The icons, the closest matches first.
    pub icons: Vec<Icon>,
    /// The drawings of the icons.
    pub icon_nodes: IconNodes,
    /// How many icons the search finds over every page.
    pub total: usize,
    /// Whether another page follows.
    pub has_more: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let icon = round_trip(BuiltinComponent::IconPicker(IconPicker {
            field: field("icon"),
            nullable: true,
        }));
        assert_eq!(
            (&icon["component"], &icon["nullable"]),
            (&json!("IconPicker"), &json!(true))
        );
        let required = round_trip(BuiltinComponent::IconPicker(IconPicker {
            field: field("icon"),
            ..IconPicker::default()
        }));
        assert!(required.get("nullable").is_none());

        let found = round_trip(IconOptions {
            icons: vec![Icon::Mic, Icon::custom("forge-anvil")],
            total: 2,
            ..IconOptions::default()
        });
        assert_eq!(
            found,
            json!({ "icons": ["mic", "custom:forge-anvil"], "iconNodes": {}, "total": 2, "hasMore": false })
        );
    }
}
