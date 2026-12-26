use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{FieldBase, GridDirection, Responsive, SelectOption, is_false};
use crate::Icon;

/// A choice of one option among radio buttons, all shown at once.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Radio {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when no option is chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown. A `boolean` radio without options offers `true`
    /// and `false`, which the renderer labels with the catalog's `values.true` and `values.false`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// The text shown under an option's label, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub descriptions: BTreeMap<String, String>,
    /// Whether each option is drawn as a card, with its icon beside its label and its description under it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cards: bool,
    /// The icon on an option's card, keyed by the option's value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<String, Icon>,
    /// Whether the options are `true` and `false`, which the renderer sends as booleans rather than
    /// as the text of their values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub boolean: bool,
    /// Whether the options are laid out in a row rather than stacked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline: bool,
    /// How many columns the options are laid out in at each size of their container. One below the first.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// The order the options fill the columns in. It defaults to across, row by row.
    pub grid_direction: Option<GridDirection>,
    /// The values of the options that show but can't be chosen, which the server refuses too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_options: Vec<String>,
}

builtin!(Radio);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Component};

    #[test]
    fn round_trips_and_converts_into_an_open_component() {
        let visibility = round_trip(BuiltinComponent::Radio(Radio {
            field: FieldBase {
                default: Some(json!("public")),
                ..field("visibility")
            },
            options: [("public", "Public"), ("private", "Private")]
                .map(|(value, label)| SelectOption::new(value, label))
                .into(),
            descriptions: [("private".into(), "Only you can see it.".into())].into(),
            inline: true,
            ..Radio::default()
        }));
        assert_eq!(visibility["component"], json!("Radio"));
        assert_eq!(
            visibility["options"],
            json!([{ "value": "public", "label": "Public" }, { "value": "private", "label": "Private" }])
        );
        assert_eq!(visibility["descriptions"], json!({ "private": "Only you can see it." }));
        assert_eq!(visibility["inline"], json!(true));
        assert!(visibility.get("nullable").is_none());
        assert!(visibility.get("boolean").is_none());

        let comments = round_trip(BuiltinComponent::Radio(Radio {
            options: [("true", "Yes"), ("false", "No")]
                .map(|(value, label)| SelectOption::new(value, label))
                .into(),
            boolean: true,
            ..Radio::default()
        }));
        assert_eq!(comments["boolean"], json!(true));

        let plain = Component::from(Radio {
            field: field("priority"),
            nullable: true,
            ..Radio::default()
        });
        assert_eq!(plain.component, "Radio");
        assert_eq!(plain.props["nullable"], json!(true));
        for absent in [
            "options",
            "descriptions",
            "boolean",
            "inline",
            "columns",
            "gridDirection",
            "disabledOptions",
        ] {
            assert!(!plain.props.contains_key(absent), "{absent}");
        }
    }

    #[test]
    fn round_trips_its_columns_and_disabled_options() {
        let status = round_trip(BuiltinComponent::Radio(Radio {
            field: field("status"),
            columns: 3.into(),
            grid_direction: Some(GridDirection::Column),
            disabled_options: vec!["sent".into()],
            ..Radio::default()
        }));
        assert_eq!(
            (&status["columns"], &status["gridDirection"], &status["disabledOptions"]),
            (&json!({ "default": 3 }), &json!("column"), &json!(["sent"]))
        );
    }
}
