//! The panel's navigation, in the sidebar or the topbar, with its groups, the resources' and pages'
//! items and the panel's own, nested under their parents, and their badges, the user menu's items,
//! and the breadcrumbs.

mod badges;
mod build;
mod items;
mod tenants;
#[cfg(test)]
mod tests;
mod user_menu;

use std::borrow::Cow;
use std::sync::Arc;

pub(crate) use self::badges::{badges_prop, has_badges};
pub(crate) use self::build::{creatable_resources, key, navigation, problems};
pub(crate) use self::items::BoxUrl;
pub use self::items::{Badge, NavigationItem, NavigationParent};
pub(crate) use self::tenants::{tenant, tenants};
pub use self::user_menu::MenuItem;
pub(crate) use self::user_menu::user_menu;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::panel::css_length;
use crate::schema::{
    self, DatabaseNotificationsPosition, Icon, ScreenSize, SidebarCollapsible, SubNavigationPosition, UserMenuPosition,
};

/// The cookie that keeps whether the user collapsed the sidebar, `true` while it is open, which the
/// browser writes as shadcn's sidebar does.
pub(crate) const SIDEBAR_COOKIE: &str = "sidebar_state";

/// How the panel's shell shows around its pages, besides its branding.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shell {
    pub(crate) without_breadcrumbs: bool,
    pub(crate) sidebar: Sidebar,
    pub(crate) user_menu_position: UserMenuPosition,
    pub(crate) without_user_menu: bool,
    pub(crate) top_navigation: bool,
    pub(crate) without_navigation: bool,
    pub(crate) without_topbar: bool,
    pub(crate) sub_navigation_position: SubNavigationPosition,
}

impl Shell {
    /// Whether the user menu or the bell, which the panel puts in the topbar when `topbar`, shows
    /// there: always when no sidebar holds the navigation on a wide screen, never without a topbar.
    fn is_in_topbar(&self, topbar: bool) -> bool {
        !self.without_topbar && (topbar || self.top_navigation || self.without_navigation)
    }

    /// Where the user menu shows.
    pub(crate) fn user_menu_position(&self) -> UserMenuPosition {
        match self.is_in_topbar(self.user_menu_position == UserMenuPosition::Topbar) {
            true => UserMenuPosition::Topbar,
            false => UserMenuPosition::Sidebar,
        }
    }

    /// Where the bell shows, which the panel puts at `position`.
    pub(crate) fn bell_position(&self, position: DatabaseNotificationsPosition) -> DatabaseNotificationsPosition {
        match self.is_in_topbar(position == DatabaseNotificationsPosition::Topbar) {
            true => DatabaseNotificationsPosition::Topbar,
            false => DatabaseNotificationsPosition::Sidebar,
        }
    }

    /// What keeps the shell from showing as set: a part that another leaves no room for.
    fn problems(&self) -> Vec<String> {
        let conflicts = [
            (
                self.top_navigation && self.without_topbar,
                "it has `top_navigation` and `without_topbar`, but the top navigation shows in the topbar",
            ),
            (
                self.top_navigation && self.without_navigation,
                "it has `top_navigation` and `without_navigation`: drop one of them",
            ),
            (
                self.without_navigation && self.without_topbar,
                "it has `without_navigation` and `without_topbar`, which leave its user menu no place: keep one of \
                 the sidebar and the topbar",
            ),
        ];
        conflicts
            .into_iter()
            .filter(|(conflict, _)| *conflict)
            .map(|(_, problem)| problem.to_owned())
            .collect()
    }
}

/// The navigation that [`Panel::navigation_with`](crate::Panel::navigation_with) builds for a user.
pub(crate) type BoxNavigationBuilder<U> = Arc<dyn Fn(NavigationBuilder<U>, &U) -> NavigationBuilder<U> + Send + Sync>;

/// The navigation that [`Panel::navigation_with`](crate::Panel::navigation_with) builds for a
/// user: the items without a group, then the groups, each with its items, in the order the builder
/// adds them.
pub struct NavigationBuilder<U> {
    groups: Vec<NavigationGroup>,
    items: Vec<(Option<Label>, NavigationItem<U>)>,
}

impl<U> std::fmt::Debug for NavigationBuilder<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("NavigationBuilder").finish_non_exhaustive()
    }
}

impl<U: PanelUser> NavigationBuilder<U> {
    fn new() -> Self {
        Self {
            groups: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Adds items without a group, which lead the navigation. An item's own
    /// [`group`](NavigationItem::group) is set aside.
    pub fn items(mut self, items: impl IntoIterator<Item = NavigationItem<U>>) -> Self {
        self.items.extend(items.into_iter().map(|item| (None, item)));
        self
    }

    /// Adds `group`, with its heading, icon and folding, and its `items`, in place of their own
    /// [`group`](NavigationItem::group). A group added twice keeps its first place and settings, takes
    /// from the second those the first leaves unset, and takes the items of both.
    pub fn group(mut self, group: NavigationGroup, items: impl IntoIterator<Item = NavigationItem<U>>) -> Self {
        let label = group.label.clone();
        add_group(&mut self.groups, group);
        self.items
            .extend(items.into_iter().map(|item| (Some(label.clone()), item)));
        self
    }
}

/// The sidebar of [`Panel::sidebar`](crate::Panel::sidebar): by default, it collapses to a strip
/// of its icons, where each group with an icon is one menu of its items, as Filament's
/// `sidebarCollapsibleOnDesktop()`. The toggle in the header and `Ctrl`/`⌘`+`B` collapse it, and
/// it stays collapsed across the user's visits. On a screen narrower than its
/// [`breakpoint`](Self::breakpoint), it opens over the page.
#[derive(Debug, Clone, Default)]
pub struct Sidebar {
    collapsible: SidebarCollapsible,
    width: Option<Cow<'static, str>>,
    collapsed_width: Option<Cow<'static, str>>,
    breakpoint: Option<ScreenSize>,
}

impl Sidebar {
    /// A sidebar that collapses to its icons, at the renderer's widths.
    pub fn new() -> Self {
        Self::default()
    }

    /// Collapses the sidebar out of the page entirely, as Filament's
    /// `sidebarFullyCollapsibleOnDesktop()`.
    pub fn fully_collapsible(mut self) -> Self {
        self.collapsible = SidebarCollapsible::Offcanvas;
        self
    }

    /// Keeps the sidebar open on a wide screen, without its toggle.
    pub fn without_collapsing(mut self) -> Self {
        self.collapsible = SidebarCollapsible::None;
        self
    }

    /// The sidebar's width, a CSS length such as `18rem`.
    ///
    /// # Panics
    ///
    /// When `width` is empty or holds `;`, `{`, `}`, `<` or `>`, which no CSS length has.
    #[track_caller]
    pub fn width(mut self, width: impl Into<Cow<'static, str>>) -> Self {
        self.width = Some(css_length(width.into()));
        self
    }

    /// The sidebar's width collapsed to its icons, a CSS length such as `4rem`.
    ///
    /// # Panics
    ///
    /// As [`width`](Self::width) does.
    #[track_caller]
    pub fn collapsed_width(mut self, width: impl Into<Cow<'static, str>>) -> Self {
        self.collapsed_width = Some(css_length(width.into()));
        self
    }

    /// The breakpoint below which the sidebar opens over the page, from its toggle, rather than beside
    /// it, as in `breakpoint(ScreenSize::Md)` with [`halogen::ScreenSize`](crate::ScreenSize).
    /// It defaults to [`ScreenSize::Lg`], 64rem (1024 px), which leaves a portrait tablet the whole
    /// width for the page. Below it the sidebar opens over the page even when it never collapses
    /// ([`without_collapsing`](Self::without_collapsing)). A renderer whose sidebar docks only from a
    /// wider breakpoint keeps it over the page up to that one: the bundled renderer docks it from
    /// [`ScreenSize::Md`] at the least.
    pub fn breakpoint(mut self, breakpoint: ScreenSize) -> Self {
        self.breakpoint = Some(breakpoint);
        self
    }

    /// The sidebar as the user's page receives it, collapsed when its cookie says so.
    pub(crate) fn to_schema(&self, is_collapsed: bool) -> schema::Sidebar {
        schema::Sidebar {
            collapsible: self.collapsible,
            width: self.width.as_deref().map(Into::into),
            collapsed_width: self.collapsed_width.as_deref().map(Into::into),
            is_collapsed: is_collapsed && self.collapsible != SidebarCollapsible::None,
            breakpoint: self.breakpoint,
        }
    }
}

/// A group of the sidebar, as Filament's navigation groups. A group is its label, and the panel
/// matches groups by the label's key: a catalog's key, or the words themselves, as Filament keys an
/// enum's group by its case rather than its text. The host types its groups, usually as an enum that
/// derives [`HasLabel`](crate::HasLabel), which turns each value into its label, and which a resource
/// joins with `#[halogen::resource(navigation_group = Desk::Newsroom)]` and a [`NavigationItem`] with
/// [`group`](NavigationItem::group), so that a misspelt group doesn't compile. The heading follows the
/// request's locale. The groups that [`Panel::navigation_groups`](crate::Panel::navigation_groups)
/// and [`Panel::navigation_group`](crate::Panel::navigation_group) add come in their order, with their
/// icons:
///
/// ```ignore
/// #[derive(Clone, Copy, halogen::HasLabel)]
/// pub enum Desk {
///     Newsroom,
///     Shop,
/// }
///
/// Panel::new(AdminPolicy::view_panel).navigation_groups([
///     NavigationGroup::new(Desk::Shop).icon(Icon::ShoppingCart).collapsible(),
///     NavigationGroup::new(Desk::Newsroom),
/// ])
/// ```
///
/// A group with an icon is one menu of its items in a sidebar collapsed to its icons, as Filament's
/// is. Expanded, each item shows its own icon and the group's heading none.
#[derive(Debug, Clone)]
pub struct NavigationGroup {
    label: Label,
    icon: Option<Icon>,
    collapsible: bool,
    collapsed: bool,
}

impl NavigationGroup {
    /// The group `group`, a value of the host's type of groups or a label, headed by its label.
    pub fn new(group: impl Into<Label>) -> Self {
        Self {
            label: group.into(),
            icon: None,
            collapsible: false,
            collapsed: false,
        }
    }

    /// The icon that stands for the group in a sidebar collapsed to its icons.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Lets the user collapse the group to its heading. The browser keeps which groups the user
    /// collapsed.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Starts the group collapsed until the user opens it, and lets them collapse it.
    pub fn collapsed(mut self) -> Self {
        self.collapsible = true;
        self.collapsed = true;
        self
    }

    /// Takes from `later`, a group of the same key added after this one, the settings that this one
    /// leaves unset.
    fn merge(&mut self, later: NavigationGroup) {
        self.icon = self.icon.or(later.icon);
        self.collapsible |= later.collapsible;
        self.collapsed |= later.collapsed;
    }
}

/// Adds `group` after `groups`, or merges it into the one of its key that `groups` has.
pub(crate) fn add_group(groups: &mut Vec<NavigationGroup>, group: NavigationGroup) {
    match groups.iter_mut().find(|known| known.label.matches(&group.label)) {
        Some(known) => known.merge(group),
        None => groups.push(group),
    }
}
