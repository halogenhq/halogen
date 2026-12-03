use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, SelectOption, is_false};
use crate::{Color, Icon};

/// A choice among options shown as buttons, each with its own color and icon. On a list column it
/// chooses several.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ToggleButtons {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when no option is chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown. A `boolean` field without options offers `true`
    /// and `false`, which the renderer labels with the catalog's `values.true` and `values.false`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The color of a chosen option's button, keyed by the option's value. It defaults to `primary`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<String, Color>,
    /// The icon on an option's button, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<String, Icon>,
    /// Whether the options are `true` and `false`, which the renderer sends as booleans rather than
    /// as the text of their values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// Whether the user chooses several options, which the renderer sends as a list of their values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub multiple: bool,
    /// Whether the buttons are joined into one control rather than spaced apart.
    #[serde(default, skip_serializing_if = "is_false")]
    pub grouped: bool,
}

builtin!(ToggleButtons);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips_with_colors_and_icons_by_value() {
        let status = round_trip(BuiltinComponent::ToggleButtons(ToggleButtons {
            field: field("status"),
            options: [("draft", "Draft"), ("published", "Published")]
                .map(|(value, label)| SelectOption {
                    value: value.into(),
                    label: label.into(),
                })
                .into(),
            colors: [("published".into(), Color::Success)].into(),
            icons: [("draft".into(), Icon::Pencil)].into(),
            grouped: true,
            ..ToggleButtons::default()
        }));
        assert_eq!(status["component"], json!("ToggleButtons"));
        assert_eq!(status["colors"], json!({ "published": "success" }));
        assert_eq!(status["icons"], json!({ "draft": "pencil" }));
        assert_eq!(status["grouped"], json!(true));
        for absent in ["nullable", "boolean", "multiple"] {
            assert!(status.get(absent).is_none(), "{absent}");
        }

        let tags = round_trip(BuiltinComponent::ToggleButtons(ToggleButtons {
            field: field("tags"),
            multiple: true,
            ..ToggleButtons::default()
        }));
        assert_eq!(tags["multiple"], json!(true));
        for absent in ["options", "colors", "icons", "grouped"] {
            assert!(tags.get(absent).is_none(), "{absent}");
        }
    }
}
