use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility, is_false};
use crate::{Color, Component, Icon};

/// Tabs that show one of their `Tab`s' components at a time, with the tabs listed above them, or
/// beside them when `vertical`. The page keeps the open tab's `key` in the `tab` query string, and
/// marks each tab whose fields have errors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Tabs {
    /// Whether the tabs read down a list beside their content, rather than across above it. Below
    /// the `md` container size they read across, in a strip that scrolls.
    #[serde(default, skip_serializing_if = "is_false")]
    pub vertical: bool,
    /// The `key` of the tab that opens when the URL names none. It defaults to the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_tab: Option<String>,
    /// Whether the tabs and their content sit in a box of their own.
    #[serde(default = "contained", skip_serializing_if = "is_contained")]
    pub contained: bool,
    /// Whether the browser remembers the tab that the user opened, which opens on their next visit
    /// when the URL names none.
    #[serde(default, skip_serializing_if = "is_false")]
    pub persist_tab: bool,
    /// How many of its parent's grid columns the tabs span. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the tabs start at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the tabs sit in their parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the tabs are hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The tabs: `Tab` components.
    pub children: Vec<Component>,
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            vertical: false,
            active_tab: None,
            contained: true,
            persist_tab: false,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            visibility: Visibility::default(),
            inline_label: false,
            children: Vec::new(),
        }
    }
}

fn contained() -> bool {
    true
}

fn is_contained(contained: &bool) -> bool {
    *contained
}

builtin!(Tabs);

/// One tab of [`Tabs`], whose components are laid out in its own `columns`, or else like the
/// form's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    /// The tab's value in the `tab` query string: the slug of its label.
    pub key: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The badge after the tab's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    /// The field whose number of items the badge after the tab's text shows, as the user changes
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_count: Option<String>,
    /// The badge's color. It defaults to gray.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_color: Option<Color>,
    /// The columns that the tab lays its components out in. Without them, it lays them out in its
    /// form's.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// When the tab is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The fields, entries and layouts of the tab.
    pub children: Vec<Component>,
}

builtin!(Tab);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, Operation, TextInput};

    #[test]
    fn round_trips_with_its_tabs() {
        let tabs = BuiltinComponent::Tabs(Tabs {
            vertical: true,
            column_span: Responsive::all(ColumnSpan::Columns(2)),
            inline_label: true,
            children: vec![
                Tab {
                    key: "details".into(),
                    label: "Details".into(),
                    icon: Some(Icon::Info),
                    children: vec![
                        TextInput {
                            field: field("title"),
                            ..TextInput::default()
                        }
                        .into(),
                    ],
                    ..Tab::default()
                }
                .into(),
                Tab {
                    key: "seo".into(),
                    label: "SEO".into(),
                    ..Tab::default()
                }
                .into(),
            ],
            ..Tabs::default()
        });
        let json = round_trip(tabs.clone());
        assert_eq!(
            json,
            json!({
                "component": "Tabs",
                "vertical": true,
                "columnSpan": { "default": 2 },
                "inlineLabel": true,
                "children": [
                    {
                        "component": "Tab",
                        "key": "details",
                        "label": "Details",
                        "icon": "info",
                        "children": [{ "component": "TextInput", "name": "title", "label": "Label", "required": false }],
                    },
                    { "component": "Tab", "key": "seo", "label": "SEO", "children": [] },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(tabs)).unwrap(), json);
        assert_eq!(
            round_trip(BuiltinComponent::Tabs(Tabs::default())),
            json!({ "component": "Tabs", "children": [] })
        );
    }

    #[test]
    fn round_trips_with_its_options_and_badges() {
        let tabs = round_trip(BuiltinComponent::Tabs(Tabs {
            active_tab: Some("beats".into()),
            contained: false,
            persist_tab: true,
            visibility: Visibility {
                hidden_on: vec![Operation::View],
                ..Visibility::default()
            },
            children: vec![
                Tab {
                    key: "beats".into(),
                    label: "Beats".into(),
                    badge: Some("New".into()),
                    badge_count: Some("categories".into()),
                    badge_color: Some(Color::Primary),
                    columns: 2.into(),
                    visibility: Visibility {
                        hidden_on: vec![Operation::Create],
                        ..Visibility::default()
                    },
                    ..Tab::default()
                }
                .into(),
            ],
            ..Tabs::default()
        }));
        assert_eq!(
            (&tabs["activeTab"], &tabs["contained"], &tabs["persistTab"]),
            (&json!("beats"), &json!(false), &json!(true))
        );
        assert_eq!(tabs["hiddenOn"], json!(["view"]));
        let tab = &tabs["children"][0];
        assert_eq!(
            (&tab["badge"], &tab["badgeCount"], &tab["badgeColor"]),
            (&json!("New"), &json!("categories"), &json!("primary"))
        );
        assert_eq!(tab["columns"], json!({ "default": 2 }));
        assert_eq!(tab["hiddenOn"], json!(["create"]));
    }
}
