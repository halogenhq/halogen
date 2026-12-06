use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, FieldBase, GridDirection, SelectOption, is_false};
use crate::{ActionSize, Color, Icon};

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
    /// How many columns the buttons are laid out in at each breakpoint. Without any, they sit in a
    /// row that wraps.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub columns: Breakpoints<u8>,
    /// The order the buttons fill the columns in. It defaults to across, row by row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid_direction: Option<GridDirection>,
    /// The values of the options whose buttons show but can't be pressed, which the server refuses
    /// too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
    /// The tooltip of an option's button, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tooltips: BTreeMap<String, String>,
    /// The buttons' size. It defaults to a form control's, `md`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<ActionSize>,
    /// Whether the buttons show their icons alone, each named by its label and explained by its
    /// tooltip.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_button_labels: bool,
    /// Whether the buttons stretch to fill the field's width.
    #[serde(default, skip_serializing_if = "is_false")]
    pub full_width: bool,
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
        for absent in [
            "options",
            "colors",
            "icons",
            "grouped",
            "columns",
            "gridDirection",
            "disabledOptions",
            "tooltips",
            "size",
            "hiddenButtonLabels",
            "fullWidth",
        ] {
            assert!(tags.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn round_trips_its_layout_tooltips_and_disabled_options() {
        let amenities = round_trip(BuiltinComponent::ToggleButtons(ToggleButtons {
            field: field("amenities"),
            columns: 2.into(),
            grid_direction: Some(GridDirection::Row),
            disabled_options: vec!["parking".into()],
            tooltips: [("wifi".into(), "Wi-Fi".into())].into(),
            size: Some(ActionSize::Small),
            hidden_button_labels: true,
            full_width: true,
            ..ToggleButtons::default()
        }));
        assert_eq!(
            (
                &amenities["columns"],
                &amenities["gridDirection"],
                &amenities["disabledOptions"]
            ),
            (&json!({ "sm": 2 }), &json!("row"), &json!(["parking"]))
        );
        assert_eq!(
            (
                &amenities["tooltips"],
                &amenities["size"],
                &amenities["hiddenButtonLabels"],
                &amenities["fullWidth"]
            ),
            (&json!({ "wifi": "Wi-Fi" }), &json!("sm"), &json!(true), &json!(true))
        );
    }
}
