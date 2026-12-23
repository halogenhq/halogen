use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{ColumnBase, ColumnSpan, EntryBase, FieldBase, Responsive, Visibility, is_false};
use crate::{Column, Component, Filter};

/// What a component that the host renders is: a field, an entry, a column, a filter or a layout. The
/// renderer tells a host's field, which the form store holds a value of, from its entry, which shows
/// the record's, and from its layout, which holds other components.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Custom {
    /// A form field, whose value the form store holds.
    #[default]
    Field,
    /// An entry, which shows a value of the record.
    Entry,
    /// A table column, which shows a value of each row.
    Column,
    /// A table filter, which writes its value into the list's query string.
    Filter,
    /// A layout, which holds other components in its slots.
    Layout,
}

/// A form field that a component of the host's asset module renders, by the name it registers,
/// with the field's props and the host's own, typed by the field's `Props`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Always [`Custom::Field`].
    pub custom: Custom,
    /// The host's own props, as the field's `Props` serializes them.
    pub props: Value,
    /// The checks of the files that the field uploads through the panel's upload route, with the
    /// `upload` that the renderer hands its component. None for a field that uploads none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload: Option<CustomFieldUpload>,
}

/// What a host's field takes of each file that it uploads. The value names an upload by the token
/// that the route answers, and the field's own code takes the file as the record saves.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CustomFieldUpload {
    /// The MIME types, such as `application/pdf` or `image/*`, or the extensions, such as `pdf`,
    /// that the file picker offers. The server checks each upload's content against them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepted_file_types: Vec<String>,
    /// Whether the files are images.
    #[serde(default, skip_serializing_if = "is_false")]
    pub image: bool,
    /// The largest file the field takes, in kilobytes of 1,024 bytes.
    pub max_size: Option<u32>,
    /// The smallest file the field takes, in kilobytes of 1,024 bytes.
    pub min_size: Option<u32>,
}

/// An entry that a component of the host's asset module renders, as [`CustomField`] is a field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEntry {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// Always [`Custom::Entry`].
    pub custom: Custom,
    /// The host's own props, as the entry's `Props` serializes them.
    pub props: Value,
}

/// A table column whose cells a component of the host's asset module renders, as [`CustomField`]
/// is a field.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomColumn {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The text shown on hover or focus of each cell.
    pub tooltip: Option<String>,
    /// The record's attribute whose value shows below each cell's, smaller and muted.
    pub description: Option<String>,
    /// Always [`Custom::Column`].
    pub custom: Custom,
    /// The host's own props, as the column's `Props` serializes them.
    pub props: Value,
    /// Whether the value is one that the server loads apart from the record, which the cell shows a
    /// placeholder for until the page's `lazyStates` holds it, and then hands the component.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lazy: bool,
}

/// A table filter whose control a component of the host's asset module renders, as [`CustomField`]
/// is a field. The component writes the filter's value, an object of the fields of the filter's
/// typed input, which the list's query string carries as `filter[name][key]=value`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFilter {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// The filter's key in `filter[name]`.
    pub name: String,
    /// The filter's label, which names the component's control.
    pub label: String,
    /// Whether the filter shows whatever the user chose.
    #[serde(default, skip_serializing_if = "is_false")]
    pub always_on: bool,
    /// Whether the list shows the filter as a button of its own beside its search.
    #[serde(default, skip_serializing_if = "is_false")]
    pub promoted: bool,
    /// Always [`Custom::Filter`].
    pub custom: Custom,
    /// The host's own props, as the filter's `Props` serializes them.
    pub props: Value,
}

/// A layout that a component of the host's asset module renders around its children, each of which
/// the panel draws in a slot that the component places, as [`CustomField`] is a field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomLayout {
    /// The name that the host's asset module registers the component under.
    pub component: String,
    /// How many of its parent's grid columns the layout spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the layout starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the layout sits in its parent's grid's order: before the others below zero, after them
    /// above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the layout is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// Always [`Custom::Layout`].
    pub custom: Custom,
    /// The host's own props, as the layout's `Props` serializes them.
    pub props: Value,
    /// The fields, entries and layouts inside it, one slot each.
    pub children: Vec<Component>,
}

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

impl From<CustomLayout> for Component {
    fn from(layout: CustomLayout) -> Self {
        let (component, props) = open(layout);
        Component { component, props }
    }
}

impl From<CustomFilter> for Filter {
    fn from(filter: CustomFilter) -> Self {
        let Ok(filter) = serde_json::to_value(filter).and_then(serde_json::from_value) else {
            unreachable!("a custom filter serializes to an object with its component, name and label");
        };
        filter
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
            tooltip: Some("Views this week".into()),
            description: None,
            custom: Custom::Column,
            props: json!({ "points": 7 }),
            lazy: false,
        });
        assert_eq!(
            (column.component.as_str(), column.name.as_str()),
            ("Sparkline", "views")
        );
        assert_eq!(column.props["custom"], json!("column"));
        assert_eq!(column.props["props"], json!({ "points": 7 }));
        assert_eq!(column.props["tooltip"], json!("Views this week"));
        assert!(!column.props.contains_key("description"));
        assert!(!column.props.contains_key("lazy"));
    }

    #[test]
    fn a_lazy_custom_column_says_so() {
        let json = round_trip(CustomColumn {
            component: "MediaThumbnails".into(),
            column: column("photos"),
            custom: Custom::Column,
            props: json!(null),
            lazy: true,
            ..CustomColumn::default()
        });
        assert_eq!(json["lazy"], json!(true));
    }

    #[test]
    fn a_custom_filter_is_a_filter_with_its_kind_and_props() {
        let filter = CustomFilter {
            component: "VenueRadius".into(),
            name: "near".into(),
            label: "Near a venue".into(),
            always_on: true,
            promoted: false,
            custom: Custom::Filter,
            props: json!({ "zoom": 12 }),
        };
        let json = round_trip(filter.clone());
        assert_eq!((&json["custom"], &json["alwaysOn"]), (&json!("filter"), &json!(true)));
        let filter = Filter::from(filter);
        assert_eq!(
            (filter.component.as_str(), filter.name.as_str()),
            ("VenueRadius", "near")
        );
        assert_eq!(filter.props["props"], json!({ "zoom": 12 }));
        assert_eq!(filter.props["custom"], json!("filter"));
    }

    #[test]
    fn a_custom_layout_holds_its_children_beside_its_props() {
        let layout = CustomLayout {
            component: "Postcard".into(),
            column_span: 1.into(),
            custom: Custom::Layout,
            props: json!({ "tone": "warm" }),
            children: vec![Component::from(CustomField {
                component: "MapPicker".into(),
                field: field("location"),
                props: json!(null),
                ..CustomField::default()
            })],
            ..CustomLayout::default()
        };
        let json = round_trip(layout.clone());
        assert_eq!(json["custom"], json!("layout"));
        assert_eq!(json["columnSpan"], json!({ "default": 1 }));
        assert!(json.get("hiddenOn").is_none());
        let component = Component::from(layout);
        assert_eq!(component.props["children"][0]["component"], json!("MapPicker"));
    }
}
