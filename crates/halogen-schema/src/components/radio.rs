use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, SelectOption, is_false};

/// A choice of one option among radio buttons, all shown at once.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Radio {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends when no option is chosen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The options, in the order they are shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
    /// Whether the options are laid out in a row rather than stacked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline: bool,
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
                .map(|(value, label)| SelectOption {
                    value: value.into(),
                    label: label.into(),
                })
                .into(),
            inline: true,
            ..Radio::default()
        }));
        assert_eq!(visibility["component"], json!("Radio"));
        assert_eq!(
            visibility["options"],
            json!([{ "value": "public", "label": "Public" }, { "value": "private", "label": "Private" }])
        );
        assert_eq!(visibility["inline"], json!(true));
        assert!(visibility.get("nullable").is_none());

        let plain = Component::from(Radio {
            field: field("priority"),
            nullable: true,
            ..Radio::default()
        });
        assert_eq!(plain.component, "Radio");
        assert_eq!(plain.props["nullable"], json!(true));
        for absent in ["options", "inline"] {
            assert!(!plain.props.contains_key(absent), "{absent}");
        }
    }
}
