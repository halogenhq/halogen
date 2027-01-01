use serde::{Deserialize, Serialize};

use crate::components::is_false;
use crate::{Action, Color, Icon, IconNodes, Live};

/// A group of the panel's sidebar. The items without a group form one group without a label.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationGroup {
    /// The group's heading, or none for the items without a group.
    pub label: Option<String>,
    /// The icon that stands for the group in a sidebar collapsed to its icons, as the one menu of its items.
    pub icon: Option<Icon>,
    /// Whether the user can collapse the group.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether the group starts collapsed, until the user opens it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// The links in the group, in order.
    pub items: Vec<NavigationItem>,
    /// The drawings of the group's icon and of its items'.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// A link of the panel's sidebar, such as a resource's list.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationItem {
    /// The link's text.
    pub label: String,
    /// Where the link leads.
    pub url: String,
    /// The icon before the link's text.
    pub icon: Option<Icon>,
    /// The icon in place of `icon` while the item is active.
    pub active_icon: Option<Icon>,
    /// The item is active on the pages whose path matches this pattern, in which `*` matches any run of
    /// characters, and one that ends the pattern after a segment's name keeps to that segment: `/admin/posts*`
    /// covers the list and every page under it, never `/admin/posts-archive`. A pattern with a query string,
    /// such as `/admin/posts?tab=draft`, matches the page's path and query string.
    pub active_pattern: String,
    /// The item's place in its group, lowest first. Items without one follow, in the panel's order.
    pub sort: Option<i32>,
    /// Whether the link opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_url_in_new_tab: bool,
    /// Whether the link is a cluster's, which opens the first of its members that the user may open.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_cluster: bool,
    /// Refreshes the badge as records change.
    pub live: Option<Live>,
    /// The items under this one, in order, which the navigation nests below it. A child has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<NavigationItem>,
}

/// A short text, such as a count, beside a navigation item's label or on the corner of an action's
/// trigger. The navigation's badges load after the page, as the optional prop `navigationBadges`,
/// keyed by the items' URLs.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationBadge {
    /// The badge's text.
    pub label: String,
    /// The badge's color, `primary` when it has none.
    pub color: Option<Color>,
    /// What the badge counts, which a tooltip shows and assistive technology reads with the item.
    pub tooltip: Option<String>,
}

/// A resource whose records the user may create, which the command palette offers Create for on
/// every page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatableResource {
    /// The name of one of its records, such as `post`.
    pub model_label: String,
    /// Where the user creates one: the resource's create page, or a simple resource's list with its
    /// create modal open.
    pub url: String,
}

/// How the sidebar collapses on a wide screen. On a narrow one, below its breakpoint, it opens over
/// the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidebarCollapsible {
    /// To a strip of its icons, with a menu for each group that has an icon.
    #[default]
    Icon,
    /// Out of the page entirely.
    Offcanvas,
    /// Never.
    None,
}

/// One of Tailwind's breakpoints, a width of the window: the shell alone lays out by it, while what
/// the pages hold follows the width of its own container (see [`ContainerSize`](crate::ContainerSize)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenSize {
    /// `sm`, 40rem.
    Sm,
    /// `md`, 48rem.
    Md,
    /// `lg`, 64rem.
    Lg,
    /// `xl`, 80rem.
    Xl,
}

/// The panel's sidebar: how it collapses, its widths and breakpoint, and whether it is collapsed for
/// this user.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sidebar {
    /// How it collapses, to its icons unless set.
    #[serde(default, skip_serializing_if = "SidebarCollapsible::is_icon")]
    pub collapsible: SidebarCollapsible,
    /// Its width, a CSS length such as `18rem`, or the renderer's.
    pub width: Option<String>,
    /// Its width collapsed to its icons, a CSS length, or the renderer's.
    pub collapsed_width: Option<String>,
    /// Whether the user keeps it collapsed or open, as the `sidebar_state` cookie holds it across
    /// their visits. Without it the user has chosen neither: a sidebar that collapses to its icons
    /// starts as them below `xl`, and any other starts open.
    pub is_collapsed: Option<bool>,
    /// The breakpoint below which it opens over the page, or the renderer's, `lg`.
    pub breakpoint: Option<ScreenSize>,
}

impl SidebarCollapsible {
    fn is_icon(&self) -> bool {
        *self == Self::Icon
    }
}

/// Where a sub-navigation shows beside its pages: a record's View and Edit pages, its relation pages
/// and its custom pages, and the pages of a cluster's members.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubNavigationPosition {
    /// At the start of the page's content, beside it.
    #[default]
    Start,
    /// At the end of the page's content, beside it.
    End,
    /// Above the page's content, as tabs.
    Top,
}

impl SubNavigationPosition {
    pub(crate) fn is_start(&self) -> bool {
        *self == Self::Start
    }
}

/// The user menu of the logged-in user: where it shows, and its items in groups, which its theme
/// choice and logout follow.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMenu {
    /// Where the menu shows, at the end of the bar above the page unless set.
    #[serde(default, skip_serializing_if = "UserMenuPosition::is_topbar")]
    pub position: UserMenuPosition,
    /// The items that the user may see, in groups that dividers part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Vec<MenuItem>>,
    /// The drawings of the items' icons.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// Where the user menu shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserMenuPosition {
    /// At the foot of the sidebar.
    Sidebar,
    /// At the end of the bar above the page, as the user's avatar.
    #[default]
    Topbar,
}

impl UserMenuPosition {
    fn is_topbar(&self) -> bool {
        *self == Self::Topbar
    }
}

/// An item of the user menu: a link, such as to the user's profile, or an action that runs for the
/// user, such as clearing their drafts, which posts to `{panel}/user-menu/actions/{name}`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    /// The item's text.
    pub label: String,
    /// Where the link leads, for a link.
    pub url: Option<String>,
    /// Whether the link opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_url_in_new_tab: bool,
    /// The action that the item runs, for an action, with its modal.
    pub action: Option<Action>,
    /// The icon before the item's text.
    pub icon: Option<Icon>,
    /// The item's color, such as `danger` for one that deletes.
    pub color: Option<Color>,
}

/// The theme of the panel's pages, which the user menu's theme choice picks among.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    /// Light.
    Light,
    /// Dark.
    Dark,
    /// The system's color scheme.
    #[default]
    System,
}

/// How much room the panel's controls, rows and sections take, as one set of the design system's
/// tokens. Whatever the density, a control on a touch screen keeps a hit area of at least 44px.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    /// Controls, rows and gaps at their full size, the default.
    #[default]
    Comfortable,
    /// Smaller controls, rows and gaps, which show more of a list or a form at once.
    Compact,
}

/// A link of a page's breadcrumbs: the page above it that it names, such as a record's list.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Breadcrumb {
    /// The page's name.
    pub title: String,
    /// The page's URL, or none for a page that the user may not open.
    pub url: Option<String>,
}

/// An item of a sub-navigation: one of a record's pages that the user may open, such as its View page,
/// its edit page, a page of its own or a page of its related records, or one of a cluster's members
/// that the user may open, a resource's list or a page.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubNavigationItem {
    /// The item's text.
    pub label: String,
    /// The icon before the item's text.
    pub icon: Option<Icon>,
    /// The page's URL.
    pub url: String,
    /// Whether the page is the one that shows.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_active: bool,
}
