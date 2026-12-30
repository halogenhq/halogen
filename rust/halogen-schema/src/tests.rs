use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::*;
use crate::components::entry;

pub(crate) fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: T) -> Value {
    let json = serde_json::to_value(&value).unwrap();
    assert_eq!(serde_json::from_value::<T>(json.clone()).unwrap(), value);
    json
}

fn props(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!(),
    }
}

pub(crate) fn resource() -> Resource {
    Resource {
        v: Version,
        slug: "users".into(),
        lens: None,
        model_label: "user".into(),
        plural_model_label: "users".into(),
        navigation_label: "Users".into(),
        record_route_key_name: "id".into(),
        record_title_attribute: Some("name".into()),
        form: Form {
            columns: Columns::from(2).into(),
            max_width: None,
            table_of_contents: false,
            locked: false,
            locales: None,
            save_buttons: Vec::new(),
            components: vec![Component {
                component: "TextInput".into(),
                props: props(json!({
                    "name": "password",
                    "label": "Password",
                    "required": true,
                    "hiddenOn": ["edit"],
                    "visibleWhen": { "op": "filled", "field": "email" },
                })),
            }],
        },
        infolist: Some(Infolist {
            columns: Columns::from(2).into(),
            components: vec![
                TextEntry {
                    entry: entry("email"),
                    ..TextEntry::default()
                }
                .into(),
            ],
            locales: None,
        }),
        table: Table {
            columns: vec![Column {
                component: "TextColumn".into(),
                name: "created_at".into(),
                label: "Created at".into(),
                sortable: true,
                searchable: false,
                toggleable: true,
                props: props(json!({ "format": "since" })),
                ..Column::default()
            }],
            filters: vec![Filter {
                component: "TernaryFilter".into(),
                name: "verified".into(),
                label: "Email verified".into(),
                props: Map::new(),
            }],
            record_actions: vec![ActionItem::from(Action {
                name: "publish".into(),
                label: "Publish".into(),
                color: Some(Color::Success),
                requires_confirmation: true,
                ..Action::default()
            })],
            toolbar_actions: vec![],
            header_actions: vec![],
            live: None,
            default_sort: Some(DefaultSort {
                column: "created_at".into(),
                descending: true,
            }),
            create_another: true,
            searchable: true,
            importer: Some(Importer {
                columns: vec![ImportColumn {
                    name: "email".into(),
                    label: "Email".into(),
                    required_mapping: true,
                    ..ImportColumn::default()
                }],
                max_rows: 10_000,
                ..Importer::default()
            }),
            exporter: None,
            pagination_page_options: vec![10, 25, 50],
            default_pagination_page_option: 25,
            max_selectable_records: 1000,
            select_current_page_only: true,
            selectable: true,
            without_query_persistence: true,
            density: Some(TableDensity::Comfortable),
            tabs: vec![TableTab {
                name: "verified".into(),
                label: "Verified".into(),
                icon: None,
                badge_count: true,
                badge_color: None,
            }],
            filters_layout: FiltersLayout::AboveContent,
            filters_form_columns: Responsive::default().from(ContainerSize::Sm, 2),
            empty_state_heading: Some("No users".into()),
            empty_state_description: None,
            empty_state_icon: Some(Icon::Users),
            polling_interval: Some(5000),
            record_actions_position: Some(RecordActionsPosition::BeforeCells),
            heading: Some("Members".into()),
            record_click: Some(RecordClick::Select),
            expand_single: true,
            ..Table::default()
        },
        max_content_width: Some(Width::Full),
        form_actions_are_sticky: true,
        without_record_navigation: true,
        autosave: Some(3000),
        breadcrumbs: vec![Breadcrumb {
            title: "Teams".into(),
            url: Some("/admin/teams".into()),
        }],
        open_to_ai: true,
        icon_nodes: IconNodes::new(),
    }
}

#[test]
fn rejects_other_versions_and_missing_versions() {
    let mut json = serde_json::to_value(resource()).unwrap();
    json["v"] = json!(2);
    let error = serde_json::from_value::<Resource>(json.clone()).unwrap_err();
    assert!(error.to_string().contains("unsupported schema version 2"));
    json.as_object_mut().unwrap().remove("v");
    assert!(serde_json::from_value::<Resource>(json).is_err());
}

#[test]
fn an_infolist_lists_its_lazy_sections_once_each() {
    let infolist: Infolist = serde_json::from_value(json!({
        "columns": { "default": 2 },
        "components": [
            { "component": "Section", "heading": "Activity", "lazy": "activity", "children": [
                { "component": "Section", "heading": "Totals", "lazy": "totals", "children": [] },
            ] },
            { "component": "Section", "heading": "Details", "children": [] },
            { "component": "Tabs", "children": [
                { "component": "Tab", "key": "more", "label": "More", "children": [
                    { "component": "Section", "heading": "Activity", "lazy": "activity", "children": [] },
                ] },
            ] },
        ],
    }))
    .unwrap();
    assert_eq!(infolist.lazy_sections(), ["activity", "totals"]);
}
