use serde::{Deserialize, Serialize};

use super::{ColumnSpan, Responsive, is_false};
use crate::{Component, Expr, Operation};

/// Lays out components in its own columns, without any chrome: one unless `columns` sets more.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// The number of columns at each size of their container, one below the first size that sets them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// How many of its parent's grid columns the group spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the group starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the group sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the group is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// `false` when the group keeps the fixed width of an aside in its `Flex` row, rather than
    /// taking the room that the row leaves.
    pub grow: Option<bool>,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The fields and layouts inside the group.
    pub children: Vec<Component>,
    /// The related record that the group edits, whose fields its children are. The form holds their
    /// values under the relationship's name, as an object.
    pub relationship: Option<LayoutRelationship>,
}

builtin!(Group);

/// The one related record that a layout of a form edits, of a has-one or a belongs-to relationship.
/// The form takes the layout as one field, named for the relationship, which the layout's conditions
/// hide or show whole. Its children are named within it, so an error of one is at `customer.email`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutRelationship {
    /// The relationship's name, such as `customer`.
    pub name: String,
    /// The name of the related record's key, such as `id`, under which the values of a record that
    /// exists hold it. A save writes no other record than the one that the values name. Empty for a
    /// relation manager's join row, which the owner record and the related record name.
    pub key: String,
    /// What the panel calls the record where it names the form's fields, as in a conflict of two
    /// saves.
    pub label: String,
}

/// Where a component that writes nothing itself, such as a layout, is shown: the pages that hide
/// it, and the expressions over the form's values that show or hide it. Its fields carry them too, so
/// that a field it hides submits nothing. A layout whose every component hides hides too.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Visibility {
    /// The pages that leave the layout out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    /// Shows the component only while the expression holds.
    pub visible_when: Option<Expr>,
    /// Hides the component while the expression holds.
    pub hidden_when: Option<Expr>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_without_what_it_leaves_unset() {
        let group = round_trip(BuiltinComponent::Group(Group {
            columns: 2.into(),
            visibility: Visibility {
                hidden_on: vec![Operation::Create],
                visible_when: Some(Expr::IsTrue {
                    field: "published".into(),
                }),
                hidden_when: None,
            },
            children: vec![
                TextInput {
                    field: field("title"),
                    ..TextInput::default()
                }
                .into(),
            ],
            ..Group::default()
        }));
        assert_eq!(group["component"], json!("Group"));
        assert_eq!(group["columns"], json!({ "default": 2 }));
        assert_eq!(group["hiddenOn"], json!(["create"]));
        assert_eq!(group["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        assert_eq!(group["children"][0]["name"], json!("title"));
        for absent in ["columnSpan", "columnStart", "hiddenWhen"] {
            assert!(group.get(absent).is_none(), "{absent}");
        }
        assert_eq!(
            round_trip(BuiltinComponent::Group(Group::default())),
            json!({ "component": "Group", "children": [] })
        );
        let related = round_trip(BuiltinComponent::Group(Group {
            relationship: Some(LayoutRelationship {
                name: "customer".into(),
                key: "id".into(),
                label: "Customer".into(),
            }),
            ..Group::default()
        }));
        assert_eq!(
            related["relationship"],
            json!({ "name": "customer", "key": "id", "label": "Customer" })
        );
    }
}
