use serde::{Deserialize, Serialize};

use super::{ColumnSpan, LayoutRelationship, Responsive, Visibility, is_false};
use crate::Component;

/// A labelled group of components in a border, laid out in its own columns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fieldset {
    /// The legend, on the border.
    pub label: String,
    /// The columns that the fieldset lays its children out in.
    pub columns: Responsive<u8>,
    /// Whether the fieldset has its border. Without it, the legend still heads its components.
    #[serde(default = "contained", skip_serializing_if = "is_contained")]
    pub contained: bool,
    /// How many of its parent's grid columns the fieldset spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the fieldset starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the fieldset sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the fieldset is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The fields and layouts inside the fieldset.
    pub children: Vec<Component>,
    /// The related record that the fieldset edits, whose fields its children are. The form holds
    /// their values under the relationship's name, as an object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relationship: Option<LayoutRelationship>,
}

impl Default for Fieldset {
    fn default() -> Self {
        Self {
            label: String::new(),
            columns: Responsive::default(),
            contained: true,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            visibility: Visibility::default(),
            inline_label: false,
            children: Vec::new(),
            relationship: None,
        }
    }
}

fn contained() -> bool {
    true
}

fn is_contained(contained: &bool) -> bool {
    *contained
}

builtin!(Fieldset);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Operation};

    #[test]
    fn round_trips() {
        let fieldset = Fieldset {
            label: "Address".into(),
            columns: 2.into(),
            contained: true,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            visibility: Visibility::default(),
            inline_label: false,
            children: Vec::new(),
            relationship: None,
        };
        assert_eq!(
            round_trip(BuiltinComponent::Fieldset(fieldset.clone())),
            json!({ "component": "Fieldset", "label": "Address", "columns": { "default": 2 }, "children": [] })
        );
        let plain = round_trip(BuiltinComponent::Fieldset(Fieldset {
            contained: false,
            visibility: Visibility {
                hidden_on: vec![Operation::View],
                ..Visibility::default()
            },
            ..fieldset
        }));
        assert_eq!(
            (&plain["contained"], &plain["hiddenOn"]),
            (&json!(false), &json!(["view"]))
        );
    }
}
