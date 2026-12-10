use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility};
use crate::Color;

/// An icon among a form's components, which writes nothing. With a `label`, assistive technology
/// reads it and a tooltip shows it; without one, it is decorative.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS), ts(rename = "IconPrime"))]
#[serde(rename_all = "camelCase")]
pub struct Icon {
    /// The icon.
    pub icon: crate::Icon,
    /// The icon's color. It defaults to the muted text's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// What the icon says, for assistive technology and in a tooltip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// How many of its parent's grid columns the icon spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the icon starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the icon sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the icon is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(Icon);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let icon = round_trip(BuiltinComponent::Icon(Icon {
            icon: crate::Icon::Clock,
            color: Some(Color::Info),
            label: Some("Sent at 7 am".into()),
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            visibility: Visibility::default(),
        }));
        assert_eq!(
            icon,
            json!({ "component": "Icon", "icon": "clock", "color": "info", "label": "Sent at 7 am" })
        );
    }
}
