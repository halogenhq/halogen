use serde::{Deserialize, Serialize};

use crate::components::is_false;
use crate::{Action, Color, Icon, Live};

/// A group of the panel's sidebar. The items without a group form one group without a label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationGroup {
    /// The group's heading, or none for the items without a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The icon that stands for the group in a sidebar collapsed to its icons, as the one menu of its items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Whether the user can collapse the group.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsible: bool,
    /// Whether the group starts collapsed, until the user opens it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub collapsed: bool,
    /// The links in the group, in order.
    pub items: Vec<NavigationItem>,
}

/// A link of the panel's sidebar, such as a resource's list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationItem {
    /// The link's text.
    pub label: String,
    /// Where the link leads.
    pub url: String,
    /// The icon before the link's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The icon in place of `icon` while the item is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_icon: Option<Icon>,
    /// The item is active on the pages whose URL, path and query string, matches this pattern, in
    /// which `*` matches any run of characters: `/admin/posts*` covers the list and every page under it.
    pub active_pattern: String,
    /// The item's place in its group, lowest first. Items without one follow, in the panel's order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<i32>,
    /// Whether the link opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub should_open_url_in_new_tab: bool,
    /// Refreshes the badge as records change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<Live>,
    /// The items under this one, in order, which the navigation nests below it. A child has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<NavigationItem>,
}

/// A short text, such as a count, beside a navigation item's label or on the corner of an action's
/// trigger. The navigation's badges load after the page, as the optional prop `navigationBadges`,
/// keyed by the items' URLs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationBadge {
    /// The badge's text.
    pub label: String,
    /// The badge's color, `primary` when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// What the badge counts, which a tooltip shows and assistive technology reads with the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sidebar {
    /// How it collapses, to its icons unless set.
    #[serde(default, skip_serializing_if = "SidebarCollapsible::is_icon")]
    pub collapsible: SidebarCollapsible,
    /// Its width, a CSS length such as `18rem`, or the renderer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    /// Its width collapsed to its icons, a CSS length, or the renderer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapsed_width: Option<String>,
    /// Whether the user collapsed it, as the `sidebar_state` cookie keeps it across their visits.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_collapsed: bool,
    /// The breakpoint below which it opens over the page, or the renderer's, `lg`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItem {
    /// The item's text.
    pub label: String,
    /// Where the link leads, for a link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether the link opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub should_open_url_in_new_tab: bool,
    /// The action that the item runs, for an action, with its modal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// The icon before the item's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The item's color, such as `danger` for one that deletes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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

impl ThemeMode {
    pub(crate) fn is_system(&self) -> bool {
        *self == Self::System
    }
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
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Breadcrumb {
    /// The page's name.
    pub title: String,
    /// The page's URL, or none for a page that the user may not open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// An item of a sub-navigation: one of a record's pages that the user may open, such as its View page,
/// its edit page, a page of its own or a page of its related records, or one of a cluster's members
/// that the user may open, a resource's list or a page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubNavigationItem {
    /// The item's text.
    pub label: String,
    /// The icon before the item's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The page's URL.
    pub url: String,
    /// Whether the page is the one that shows.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_active: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn leaves_out_what_an_item_or_group_does_not_set() {
        let group = round_trip(NavigationGroup {
            label: None,
            icon: None,
            collapsible: false,
            collapsed: false,
            items: vec![NavigationItem {
                label: "Posts".into(),
                url: "/admin/posts".into(),
                icon: Some(Icon::Newspaper),
                active_pattern: "/admin/posts*".into(),
                ..NavigationItem::default()
            }],
        });
        assert_eq!(
            group,
            json!({ "items": [{
                "label": "Posts",
                "url": "/admin/posts",
                "icon": "newspaper",
                "activePattern": "/admin/posts*",
            }] })
        );
    }

    #[test]
    fn carries_its_icon_and_its_items_sort() {
        let group = round_trip(NavigationGroup {
            label: Some("Shop".into()),
            icon: Some(Icon::ShoppingCart),
            collapsible: true,
            collapsed: true,
            items: vec![NavigationItem {
                sort: Some(2),
                live: Some(Live { auto: true }),
                should_open_url_in_new_tab: true,
                ..NavigationItem::default()
            }],
        });
        assert_eq!(group["collapsed"], json!(true));
        assert_eq!(group["items"][0]["shouldOpenUrlInNewTab"], json!(true));
        assert_eq!(group["icon"], json!("shopping-cart"));
        assert_eq!(group["collapsible"], json!(true));
        assert_eq!(group["items"][0]["sort"], json!(2));
        assert_eq!(group["items"][0]["live"], json!({ "auto": true }));
    }

    #[test]
    fn an_item_carries_its_active_icon_and_its_children() {
        let child = NavigationItem {
            label: "Categories".into(),
            url: "/admin/categories".into(),
            active_pattern: "/admin/categories*".into(),
            ..NavigationItem::default()
        };
        let item = round_trip(NavigationItem {
            label: "Posts".into(),
            url: "/admin/posts".into(),
            icon: Some(Icon::Newspaper),
            active_icon: Some(Icon::FileText),
            active_pattern: "/admin/posts*".into(),
            children: vec![child],
            ..NavigationItem::default()
        });
        assert_eq!(item["activeIcon"], json!("file-text"));
        assert_eq!(
            item["children"],
            json!([{ "label": "Categories", "url": "/admin/categories", "activePattern": "/admin/categories*" }])
        );
    }

    #[test]
    fn the_sub_navigation_shows_at_the_start_unless_set() {
        assert!(SubNavigationPosition::default().is_start());
        assert_eq!(round_trip(SubNavigationPosition::Top), json!("top"));
    }

    #[test]
    fn the_sidebar_leaves_out_its_defaults() {
        assert_eq!(round_trip(Sidebar::default()), json!({}));
        let sidebar = Sidebar {
            collapsible: SidebarCollapsible::Offcanvas,
            width: Some("18rem".into()),
            collapsed_width: Some("4rem".into()),
            is_collapsed: true,
            breakpoint: Some(ScreenSize::Md),
        };
        assert_eq!(
            round_trip(sidebar),
            json!({
                "collapsible": "offcanvas",
                "width": "18rem",
                "collapsedWidth": "4rem",
                "isCollapsed": true,
                "breakpoint": "md",
            })
        );
    }

    #[test]
    fn a_badge_leaves_out_a_color_it_does_not_set() {
        let badge = NavigationBadge {
            label: "3".into(),
            ..NavigationBadge::default()
        };
        assert_eq!(round_trip(badge), json!({ "label": "3" }));
        let badge = NavigationBadge {
            label: "3".into(),
            color: Some(Color::Warning),
            tooltip: Some("Meetups this week".into()),
        };
        assert_eq!(
            round_trip(badge),
            json!({ "label": "3", "color": "warning", "tooltip": "Meetups this week" })
        );
    }
}
