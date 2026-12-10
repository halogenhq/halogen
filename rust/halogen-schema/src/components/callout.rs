use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, FormAction, Responsive, Visibility};
use crate::{Color, Icon, Status};

/// A notice among a form's components, such as a warning about what saving does, with actions of
/// its own. It writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Callout {
    /// The callout's heading.
    pub heading: String,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What kind of notice it is, which gives it its color and icon, and which screen readers
    /// announce before the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// The icon beside the text. It defaults to the status's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The color of the notice. It defaults to the status's, or else to `gray`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// How many of its parent's grid columns the callout spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the callout starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the callout sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the callout is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The form actions under the description.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footer_actions: Vec<FormAction>,
    /// The form actions at the end of the heading's row, such as one that dismisses the notice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub control_actions: Vec<FormAction>,
}

builtin!(Callout);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let warning = round_trip(BuiltinComponent::Callout(Callout {
            heading: "Saving publishes the post".into(),
            description: Some("Readers see it at once.".into()),
            status: Some(Status::Warning),
            ..Callout::default()
        }));
        assert_eq!(
            warning,
            json!({
                "component": "Callout",
                "heading": "Saving publishes the post",
                "description": "Readers see it at once.",
                "status": "warning",
            })
        );
        let custom = round_trip(BuiltinComponent::Callout(Callout {
            heading: "Tip".into(),
            icon: Some(Icon::Info),
            color: Some(Color::Primary),
            ..Callout::default()
        }));
        assert_eq!((&custom["icon"], &custom["color"]), (&json!("info"), &json!("primary")));
    }
}
