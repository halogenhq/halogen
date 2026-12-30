use serde::{Deserialize, Serialize};

use super::{ColumnSpan, Responsive, Visibility, is_false};
use crate::{Color, Component, Icon};

/// Tabs that show one of their `Tab`s' components at a time, with the tabs listed above them, or
/// beside them when `vertical`. The page keeps the open tab's `key` in the `tab` query string, and
/// marks each tab whose fields have errors.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tabs {
    /// Whether the tabs read down a list beside their content, rather than across above it. Below
    /// the `md` container size they read across, in a strip that scrolls.
    #[serde(default, skip_serializing_if = "is_false")]
    pub vertical: bool,
    /// The `key` of the tab that opens when the URL names none. It defaults to the first.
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
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    /// The tab's value in the `tab` query string: the slug of its label.
    pub key: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    pub icon: Option<Icon>,
    /// The badge after the tab's text.
    pub badge: Option<String>,
    /// The field whose number of items the badge after the tab's text shows, as the user changes
    /// it.
    pub badge_count: Option<String>,
    /// The badge's color. It defaults to gray.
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
