use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::*;
use crate::components::{entry, field};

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
            column_manager_layout: Some(ColumnManagerLayout::Modal),
            column_manager_columns: Some(2),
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
        icon_nodes: IconNodes::new(),
    }
}

#[test]
fn resource_round_trips_with_camel_case_keys() {
    let json = round_trip(resource());
    assert_eq!(json["v"], json!(1));
    assert_eq!(json["pluralModelLabel"], json!("users"));
    assert_eq!(json["recordTitleAttribute"], json!("name"));
    assert_eq!(json["formActionsAreSticky"], json!(true));
    assert_eq!(json["withoutRecordNavigation"], json!(true));
    assert_eq!(json["autosave"], json!(3000));
    assert_eq!(
        json["breadcrumbs"],
        json!([{ "title": "Teams", "url": "/admin/teams" }])
    );
    assert_eq!(json["form"]["columns"], json!({ "default": 1, "md": 2 }));
    assert_eq!(json["form"]["components"][0]["component"], json!("TextInput"));
    assert_eq!(json["form"]["components"][0]["hiddenOn"], json!(["edit"]));
    assert_eq!(json["infolist"]["components"][0]["component"], json!("TextEntry"));
    assert_eq!(json["table"]["columns"][0]["format"], json!("since"));
    assert_eq!(json["table"]["recordActions"][0]["requiresConfirmation"], json!(true));
    assert_eq!(json["table"]["recordActions"][0]["color"], json!("success"));
    assert_eq!(json["table"]["toolbarActions"], json!([]));
    assert_eq!(json["table"]["headerActions"], json!([]));
    assert!(json["table"]["recordActions"][0].get("icon").is_none());
    assert!(json["table"].get("live").is_none());
    assert_eq!(
        json["table"]["defaultSort"],
        json!({ "column": "created_at", "descending": true })
    );
    assert_eq!(json["table"]["createAnother"], json!(true));
    assert_eq!(json["table"]["searchable"], json!(true));
    assert_eq!(
        json["table"]["importer"],
        json!({ "columns": [{ "name": "email", "label": "Email", "requiredMapping": true }], "maxRows": 10_000 })
    );
    assert_eq!(json["table"]["paginationPageOptions"], json!([10, 25, 50]));
    assert_eq!(json["table"]["defaultPaginationPageOption"], json!(25));
    assert_eq!(json["table"]["maxSelectableRecords"], json!(1000));
    assert_eq!(json["table"]["selectCurrentPageOnly"], json!(true));
    assert_eq!(json["table"]["selectable"], json!(true));
    assert_eq!(json["table"]["withoutQueryPersistence"], json!(true));
    assert_eq!(json["table"]["density"], json!("comfortable"));
    assert_eq!(json["table"]["columnManagerLayout"], json!("modal"));
    assert_eq!(json["table"]["columnManagerColumns"], json!(2));
    assert_eq!(
        json["table"]["tabs"],
        json!([{ "name": "verified", "label": "Verified", "badgeCount": true }])
    );
    assert_eq!(json["table"]["filtersLayout"], json!("aboveContent"));
    assert_eq!(json["table"]["emptyStateHeading"], json!("No users"));
    assert!(json["table"].get("emptyStateDescription").is_none());
    assert_eq!(json["table"]["emptyStateIcon"], json!("users"));
    assert_eq!(json["table"]["pollingInterval"], json!(5000));
    assert_eq!(json["maxContentWidth"], json!("full"));
    assert!(
        serde_json::to_value(Table::default())
            .unwrap()
            .get("searchable")
            .is_none()
    );
    assert!(json.get("navigationIcon").is_none());
}

#[test]
fn every_resource_payload_carries_the_version() {
    assert_eq!(serde_json::to_value(Resource::default()).unwrap()["v"], json!(VERSION));
    assert_eq!(round_trip(resource())["v"], json!(VERSION));
}

#[test]
fn the_panel_shares_its_brand_name_and_navigation() {
    let panel = round_trip(Panel {
        path: "/admin".into(),
        brand_name: "Halogen".into(),
        brand_logo: Some("/logo.svg".into()),
        login_field: "email".into(),
        locale: "pt-BR".into(),
        timezone: "Asia/Ho_Chi_Minh".into(),
        formatting_locale: "vi-VN".into(),
        navigation: vec![NavigationGroup {
            items: vec![NavigationItem {
                label: "Users".into(),
                url: "/admin/users".into(),
                icon: Some(Icon::Users),
                active_pattern: "/admin/users*".into(),
                ..NavigationItem::default()
            }],
            ..NavigationGroup::default()
        }],
        ..Panel::default()
    });
    assert_eq!(panel["brandName"], json!("Halogen"));
    assert_eq!(panel["brandLogo"], json!("/logo.svg"));
    assert!(panel.get("darkModeBrandLogo").is_none() && panel.get("brandLogoHeight").is_none());
    assert_eq!(panel["loginField"], json!("email"));
    assert_eq!(panel["locale"], json!("pt-BR"));
    assert_eq!(panel["timezone"], json!("Asia/Ho_Chi_Minh"));
    assert_eq!(panel["formattingLocale"], json!("vi-VN"));
    assert_eq!(panel["navigation"][0]["items"][0]["icon"], json!("users"));
    assert!(panel.get("userMenu").is_none() && panel.get("withoutUnsavedChangesAlerts").is_none());
    assert!(panel.get("defaultThemeMode").is_none() && panel.get("withoutThemeSwitcher").is_none());
    assert!(panel.get("hasNavigationBadges").is_none() && panel.get("creatableResources").is_none());
    assert_eq!(panel["density"], json!("comfortable"));
}

#[test]
fn the_panel_shares_its_user_menu_and_what_it_leaves_out() {
    let panel = round_trip(Panel {
        user_menu: Some(UserMenu {
            position: UserMenuPosition::Sidebar,
            groups: vec![vec![MenuItem {
                label: "Profile".into(),
                url: Some("/profile".into()),
                icon: Some(Icon::User),
                ..MenuItem::default()
            }]],
            ..UserMenu::default()
        }),
        default_theme_mode: ThemeMode::Dark,
        density: Density::Compact,
        without_theme_switcher: true,
        without_unsaved_changes_alerts: true,
        ..Panel::default()
    });
    assert_eq!(panel["density"], json!("compact"));
    assert_eq!(
        panel["userMenu"],
        json!({
            "position": "sidebar",
            "groups": [[{ "label": "Profile", "url": "/profile", "icon": "user" }]],
        })
    );
    assert_eq!(panel["defaultThemeMode"], json!("dark"));
    assert_eq!(panel["withoutThemeSwitcher"], json!(true));
    assert_eq!(panel["withoutUnsavedChangesAlerts"], json!(true));
}

#[test]
fn the_panel_shares_how_it_polls_the_database_notifications_and_where_the_bell_sits() {
    let panel = |polling_interval, position| {
        round_trip(Panel {
            database_notifications: Some(DatabaseNotifications {
                polling_interval,
                position,
            }),
            ..Panel::default()
        })
    };
    assert_eq!(
        panel(Some(30_000), DatabaseNotificationsPosition::Topbar)["databaseNotifications"],
        json!({ "pollingInterval": 30_000 })
    );
    assert_eq!(
        panel(None, DatabaseNotificationsPosition::Sidebar)["databaseNotifications"],
        json!({ "position": "sidebar" })
    );
    assert!(round_trip(Panel::default()).get("databaseNotifications").is_none());
}

#[test]
fn the_panel_shares_where_its_toasts_show_and_whether_passwords_reveal() {
    let panel = round_trip(Panel {
        notifications_position: NotificationsPosition::TopCenter,
        without_revealable_passwords: true,
        ..Panel::default()
    });
    assert_eq!(panel["notificationsPosition"], json!("top-center"));
    assert_eq!(panel["withoutRevealablePasswords"], json!(true));
    let default = round_trip(Panel::default());
    assert!(default.get("notificationsPosition").is_none() && default.get("withoutRevealablePasswords").is_none());
}

#[test]
fn the_panel_shares_its_error_notifications_by_status_and_its_opt_outs() {
    let panel = round_trip(Panel {
        login_url: Some("/admin/login".into()),
        error_notifications: BTreeMap::from([(
            413,
            ErrorNotification {
                title: "Too large".into(),
                body: None,
            },
        )]),
        without_breadcrumbs: true,
        without_error_notifications: true,
        ..Panel::default()
    });
    assert_eq!(panel["loginUrl"], json!("/admin/login"));
    assert_eq!(panel["errorNotifications"], json!({ "413": { "title": "Too large" } }));
    assert_eq!(panel["withoutBreadcrumbs"], json!(true));
    assert_eq!(panel["withoutErrorNotifications"], json!(true));
    let default = round_trip(Panel::default());
    assert!(default.get("errorNotifications").is_none() && default.get("withoutBreadcrumbs").is_none());
}

#[test]
fn the_panel_shares_its_global_search_with_the_palette_s_key_bindings() {
    let panel = round_trip(Panel {
        global_search: Some(GlobalSearch {
            debounce: 500,
            key_bindings: vec![KeyBinding::primary(Key::K), KeyBinding::new(Key::Slash)],
        }),
        ..Panel::default()
    });
    assert_eq!(
        panel["globalSearch"],
        json!({ "debounce": 500, "keyBindings": "mod+k /" })
    );
    assert!(round_trip(Panel::default()).get("globalSearch").is_none());
}

#[test]
fn the_panel_shares_its_content_widths_by_tailwind_size() {
    let panel = round_trip(Panel {
        max_content_width: Some(Width::Full),
        simple_page_max_content_width: Some(Width::Large),
        ..Panel::default()
    });
    assert_eq!(panel["maxContentWidth"], json!("full"));
    assert_eq!(panel["simplePageMaxContentWidth"], json!("lg"));
    let default = round_trip(Panel::default());
    assert!(default.get("maxContentWidth").is_none() && default.get("simplePageMaxContentWidth").is_none());
}

#[test]
fn operations_are_lowercase() {
    for operation in [Operation::Create, Operation::Edit, Operation::View] {
        assert_eq!(round_trip(operation), json!(operation.as_str()));
    }
}

#[test]
fn a_live_table_refreshes_on_request_unless_auto() {
    assert_eq!(round_trip(Live::default()), json!({}));
    assert_eq!(round_trip(Live { auto: true }), json!({ "auto": true }));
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
fn components_and_expressions_round_trip() {
    let component = Component {
        component: "Plugin\\ColorPicker".into(),
        props: props(json!({ "swatches": 8 })),
    };
    assert_eq!(
        round_trip(component),
        json!({ "component": "Plugin\\ColorPicker", "swatches": 8 })
    );
    let expr = Expr::And {
        exprs: vec![
            Expr::IsTrue {
                field: "published".into(),
            },
            Expr::Not {
                expr: Box::new(Expr::IsIn {
                    field: "status".into(),
                    values: vec![json!("draft"), json!(2)],
                }),
            },
        ],
    };
    assert_eq!(
        round_trip(expr),
        json!({ "op": "and", "exprs": [
            { "op": "isTrue", "field": "published" },
            { "op": "not", "expr": { "op": "isIn", "field": "status", "values": ["draft", 2] } },
        ] })
    );
    let featured = round_trip(BuiltinComponent::Toggle(Toggle {
        field: FieldBase {
            visible_when: Some(Expr::Filled { field: "title".into() }),
            disabled_when: Some(Expr::Eq {
                field: "status".into(),
                value: json!("archived"),
            }),
            ..field("featured")
        },
        ..Toggle::default()
    }));
    assert_eq!(featured["visibleWhen"], json!({ "op": "filled", "field": "title" }));
    assert_eq!(
        featured["disabledWhen"],
        json!({ "op": "eq", "field": "status", "value": "archived" })
    );
    assert!(featured.get("hiddenWhen").is_none() && featured.get("requiredWhen").is_none());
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
