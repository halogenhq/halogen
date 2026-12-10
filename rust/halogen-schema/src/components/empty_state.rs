use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility};
use crate::Icon;

/// A placeholder among a form's or an infolist's components for something that has nothing to show
/// yet, with an icon, a heading and a description. It writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EmptyState {
    /// What has nothing to show, as in "No sponsors yet".
    pub heading: String,
    /// The text under the heading, such as what to do next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The icon above the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// How many of its parent's grid columns the placeholder spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the placeholder starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the placeholder sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the placeholder is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(EmptyState);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let empty = round_trip(BuiltinComponent::EmptyState(EmptyState {
            heading: "No sponsors yet".into(),
            description: Some("Add a sponsor block to the issue.".into()),
            icon: Some(Icon::Megaphone),
            ..EmptyState::default()
        }));
        assert_eq!(
            empty,
            json!({
                "component": "EmptyState",
                "heading": "No sponsors yet",
                "description": "Add a sponsor block to the issue.",
                "icon": "megaphone",
            })
        );
    }
}
