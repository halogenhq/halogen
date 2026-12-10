use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, FormAction, Responsive, Visibility};

/// A row of actions among a form's components, such as a button under the address fields that fills
/// the venue's place on the map. It writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Actions {
    /// The actions, in order.
    pub actions: Vec<FormAction>,
    /// How many of its parent's grid columns the row spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the row starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the row sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the row is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(Actions);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;
    use crate::{Action, BuiltinComponent, Operation};

    #[test]
    fn round_trips_with_its_actions() {
        let row = round_trip(BuiltinComponent::Actions(Actions {
            actions: vec![FormAction {
                action: Action {
                    name: "locate-on-map".into(),
                    label: "Locate on map".into(),
                    ..Action::default()
                },
                transform: None,
            }],
            visibility: Visibility {
                hidden_on: vec![Operation::View],
                ..Visibility::default()
            },
            ..Actions::default()
        }));
        assert_eq!(
            row,
            json!({
                "component": "Actions",
                "actions": [{ "name": "locate-on-map", "label": "Locate on map", "requiresConfirmation": false }],
                "hiddenOn": ["view"],
            })
        );
    }
}
