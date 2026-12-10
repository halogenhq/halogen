use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};
use crate::{Color, Icon};

/// An on/off switch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Toggle {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The icon in the switch's thumb while it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_icon: Option<Icon>,
    /// The icon in the switch's thumb while it is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_icon: Option<Icon>,
    /// The switch's color while it is on. It defaults to `primary`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_color: Option<Color>,
    /// The switch's color while it is off. It defaults to `gray`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_color: Option<Color>,
    /// Whether the label sits beside the switch, rather than above it as other fields' labels do.
    #[serde(default = "inline", skip_serializing_if = "is_inline")]
    pub inline: bool,
    /// Whether the switch must be on, as Laravel's `accepted` rule checks, such as for agreeing to
    /// terms.
    #[serde(default, skip_serializing_if = "is_false")]
    pub accepted: bool,
}

impl Default for Toggle {
    fn default() -> Self {
        Self {
            field: FieldBase::default(),
            on_icon: None,
            off_icon: None,
            on_color: None,
            off_color: None,
            inline: true,
            accepted: false,
        }
    }
}

fn inline() -> bool {
    true
}

fn is_inline(inline: &bool) -> bool {
    *inline
}

builtin!(Toggle);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let active = round_trip(BuiltinComponent::Toggle(Toggle {
            field: FieldBase {
                default: Some(json!(true)),
                ..field("active")
            },
            on_icon: Some(Icon::Eye),
            on_color: Some(Color::Success),
            ..Toggle::default()
        }));
        assert_eq!(active["component"], json!("Toggle"));
        assert_eq!(active["default"], json!(true));
        assert_eq!(
            (&active["onIcon"], &active["onColor"]),
            (&json!("eye"), &json!("success"))
        );
        for absent in ["offIcon", "offColor", "inline"] {
            assert!(active.get(absent).is_none(), "{absent}");
        }

        let stacked = round_trip(BuiltinComponent::Toggle(Toggle {
            field: field("active"),
            inline: false,
            ..Toggle::default()
        }));
        assert_eq!(stacked["inline"], json!(false));

        let terms = round_trip(BuiltinComponent::Toggle(Toggle {
            field: field("terms"),
            accepted: true,
            ..Toggle::default()
        }));
        assert_eq!(terms["accepted"], json!(true));
    }
}
