use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, EntryBase, FieldBase};
use crate::{Column, Component};

/// What a component that the host renders is: a field, an entry or a column. The renderer tells a
/// host's field, which the form store holds a value of, from its entry, which shows the record's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Custom {
    /// A form field, whose value the form store holds.
    #[default]
    Field,
    /// An entry, which shows a value of the record.
    Entry,
    /// A table column, which shows a value of each row.
    Column,
}

/// A form field that a component of the host's asset module renders, by the name it registers,
/// with the field's props and the host's own, typed by the field's `Props`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Always [`Custom::Field`].
    #[cfg_attr(test, ts(type = "\"field\""))]
    pub custom: Custom,
    /// The host's own props, as the field's `Props` serializes them.
    pub props: Value,
}

/// An entry that a component of the host's asset module renders, as [`CustomField`] is a field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CustomEntry {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// Always [`Custom::Entry`].
    #[cfg_attr(test, ts(type = "\"entry\""))]
    pub custom: Custom,
    /// The host's own props, as the entry's `Props` serializes them.
    pub props: Value,
}

/// A table column whose cells a component of the host's asset module renders, as [`CustomField`]
/// is a field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CustomColumn {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// Always [`Custom::Column`].
    #[cfg_attr(test, ts(type = "\"column\""))]
    pub custom: Custom,
    /// The host's own props, as the column's `Props` serializes them.
    pub props: Value,
}

/// `value`'s keys besides `component`, which names the renderer.
fn open(value: impl Serialize) -> (String, serde_json::Map<String, Value>) {
    let Ok(Value::Object(mut props)) = serde_json::to_value(value) else {
        unreachable!("a custom component serializes to an object with string keys");
    };
    let Some(Value::String(component)) = props.remove("component") else {
        unreachable!("a custom component names its renderer");
    };
    (component, props)
}

impl From<CustomField> for Component {
    fn from(field: CustomField) -> Self {
        let (component, props) = open(field);
        Component { component, props }
    }
}

impl From<CustomEntry> for Component {
    fn from(entry: CustomEntry) -> Self {
        let (component, props) = open(entry);
        Component { component, props }
    }
}

impl From<CustomColumn> for Column {
    fn from(column: CustomColumn) -> Self {
        let Ok(column) = serde_json::to_value(column).and_then(serde_json::from_value) else {
            unreachable!("a custom column serializes to an object with its component and base props");
        };
        column
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::column::column;
    use crate::components::{entry, field};
    use crate::tests::round_trip;

    #[test]
    fn a_custom_field_carries_its_props_apart_from_the_field() {
        let picker = CustomField {
            component: "MapPicker".into(),
            field: field("location"),
            props: json!({ "zoom": 12, "label": "not the field's" }),
            ..CustomField::default()
        };
        let json = round_trip(picker.clone());
        assert_eq!((&json["custom"], &json["label"]), (&json!("field"), &json!("Label")));
        assert_eq!(json["props"], json!({ "zoom": 12, "label": "not the field's" }));
        let component = Component::from(picker);
        assert_eq!(component.component, "MapPicker");
        assert_eq!(component.props["name"], json!("location"));
        assert!(!component.props.contains_key("component"));
    }

    #[test]
    fn custom_entries_and_columns_name_their_kind() {
        let entry = Component::from(CustomEntry {
            component: "Sparkline".into(),
            entry: entry("views"),
            custom: Custom::Entry,
            props: json!(null),
        });
        assert_eq!(entry.props["custom"], json!("entry"));
        let column = Column::from(CustomColumn {
            component: "Sparkline".into(),
            column: column("views"),
            custom: Custom::Column,
            props: json!({ "points": 7 }),
        });
        assert_eq!(
            (column.component.as_str(), column.name.as_str()),
            ("Sparkline", "views")
        );
        assert_eq!(column.props["custom"], json!("column"));
        assert_eq!(column.props["props"], json!({ "points": 7 }));
    }
}
