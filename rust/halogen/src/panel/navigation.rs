//! The panel's navigation: its groups and items, or the host's own per user, the user menu with
//! the user's name and avatar, and the shell around the pages.

use std::sync::Arc;

use super::Panel;
use crate::http::PanelUser;
use crate::navigation::{
    BoxNavigationBuilder, MenuItem, NavigationBuilder, NavigationGroup, NavigationItem, Shell, Sidebar,
};
use crate::panel_id::PanelId;
use crate::schema::{SubNavigationPosition, UserMenuPosition};

/// The name that the panel shows for a user.
pub(crate) type BoxUserName<U> = Arc<dyn Fn(&U) -> String + Send + Sync>;
/// The URL of a user's avatar, if they have one.
pub(crate) type BoxUserAvatar<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;

pub(crate) struct Navigation<U> {
    pub(crate) groups: Vec<NavigationGroup>,
    pub(crate) items: Vec<NavigationItem<U>>,
    /// The navigation that the host builds for each user in place of the panel's.
    pub(crate) builder: Option<BoxNavigationBuilder<U>>,
    /// The user menu's items, in the groups that `user_menu_items` adds.
    pub(crate) user_menu_groups: Vec<Vec<MenuItem<U>>>,
    pub(crate) user_name: Option<BoxUserName<U>>,
    pub(crate) user_avatar: Option<BoxUserAvatar<U>>,
    pub(crate) shell: Shell,
}

impl<U> Default for Navigation<U> {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            items: Vec::new(),
            builder: None,
            user_menu_groups: Vec::new(),
            user_name: None,
            user_avatar: None,
            shell: Shell::default(),
        }
    }
}

impl<U> Clone for Navigation<U> {
    fn clone(&self) -> Self {
        Self {
            groups: self.groups.clone(),
            items: self.items.clone(),
            builder: self.builder.clone(),
            user_menu_groups: self.user_menu_groups.clone(),
            user_name: self.user_name.clone(),
            user_avatar: self.user_avatar.clone(),
            shell: self.shell.clone(),
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Adds the sidebar's `groups` in order, as [`navigation_group`](Self::navigation_group) adds each.
    pub fn navigation_groups(mut self, groups: impl IntoIterator<Item = NavigationGroup>) -> Self {
        for group in groups {
            crate::navigation::add_group(&mut self.navigation.groups, group);
        }
        self
    }

    /// Adds a group to the sidebar, after those added before, with its icon and whether it collapses,
    /// as Filament's `navigationGroups`. A group of a label added before keeps its place and its
    /// settings, and takes from this one those it leaves unset, so a plugin that adds a group of the
    /// host's keeps the host's icon. A group that a resource or item names but no call adds follows
    /// these, with neither.
    pub fn navigation_group(mut self, group: NavigationGroup) -> Self {
        crate::navigation::add_group(&mut self.navigation.groups, group);
        self
    }

    /// Adds a link to the sidebar besides the resources', such as to a page of the application, or the
    /// item of a resource, a page or the Activity page, [`NavigationItem::resource`],
    /// [`NavigationItem::page`] or [`NavigationItem::activity`], in place of the one that it adds
    /// itself, as to nest it under another with [`parent_item`](NavigationItem::parent_item) or put it
    /// in a group. The panel fails to boot when the item has no [`url`](NavigationItem::url), when it
    /// names a resource or a page that the panel doesn't register, or one that another item names,
    /// when its parent isn't an item of the panel in the same group, or is itself under another, and
    /// when it leads to an Activity page that the panel doesn't have, or that another item leads to.
    pub fn navigation_item(mut self, item: NavigationItem<U>) -> Self {
        if !item.has_url() {
            self.checks.problem(
                "a navigation item has no URL: give it one, as in `NavigationItem::new(\"Reports\").url(\"/reports\")`"
                    .to_owned(),
            );
        }
        self.navigation.items.push(item);
        self
    }

    /// Builds the navigation for each user, as Filament's `navigation(fn (NavigationBuilder $builder))`,
    /// in place of the one that the panel builds from its resources, pages, groups and items. It runs
    /// once for each user and their attributes, such as their role, as the panel's own does, and the
    /// browser keeps what it built from page to page.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).navigation_with(|builder, user: &User| {
    ///     let builder = builder.items([NavigationItem::resource::<PostResource>()]);
    ///     match user.role {
    ///         Role::Admin => builder.group(
    ///             NavigationGroup::new(Desk::Administration),
    ///             [NavigationItem::resource::<StaffResource>(), NavigationItem::page::<SettingsPage>()],
    ///         ),
    ///         _ => builder,
    ///     }
    /// })
    /// ```
    ///
    /// An item of a resource or a page still shows only to the users whom its policy lets open it,
    /// and an item's [`visible`](NavigationItem::visible_for) still applies. An item that names a
    /// resource or a page that the panel doesn't register fails the request that builds it.
    pub fn navigation_with<F>(mut self, build: F) -> Self
    where
        F: Fn(NavigationBuilder<U>, &U) -> NavigationBuilder<U> + Send + Sync + 'static,
    {
        self.checks.sets("navigation_with");
        self.navigation.builder = Some(Arc::new(build));
        self
    }

    /// Leaves out the breadcrumbs above the pages' headings, as Filament's `breadcrumbs(false)` does.
    pub fn without_breadcrumbs(mut self) -> Self {
        self.navigation.shell.without_breadcrumbs = true;
        self
    }

    /// How the sidebar collapses on a wide screen, and its widths:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).sidebar(Sidebar::new().fully_collapsible().width("18rem"))
    /// ```
    pub fn sidebar(mut self, sidebar: Sidebar) -> Self {
        self.checks.sets("sidebar");
        self.navigation.shell.sidebar = sidebar;
        self
    }

    /// Shows the navigation in the topbar instead of the sidebar, as Filament's `topNavigation()`:
    /// the items without a group lead, as links, and each group is a menu of its items, a child under
    /// its parent. Below the sidebar's [`breakpoint`](Sidebar::breakpoint), the topbar's button opens
    /// the sidebar over the page with the same navigation. The user menu and the bell show in the
    /// topbar. The panel fails to boot when it has no topbar or no navigation.
    pub fn top_navigation(mut self) -> Self {
        self.navigation.shell.top_navigation = true;
        self
    }

    /// Leaves out the navigation, as Filament's `navigation(false)`: no sidebar, and no menu in the
    /// topbar, which keeps the brand, the breadcrumbs, the bell and the user menu, as for a panel of a
    /// few pages that link to each other. The pages stay at their URLs, and their policies still
    /// decide who opens them. The panel fails to boot without a topbar.
    pub fn without_navigation(mut self) -> Self {
        self.navigation.shell.without_navigation = true;
        self
    }

    /// Leaves out the bar above the pages, as Filament's `topbar(false)`: the breadcrumbs head the
    /// page's content, beside the sidebar's toggle, and the user menu and the bell show at the
    /// sidebar's foot.
    pub fn without_topbar(mut self) -> Self {
        self.navigation.shell.without_topbar = true;
        self
    }

    /// Where a record's sub-navigation shows beside its pages, its View and Edit pages and those of
    /// its relations, as Filament's `subNavigationPosition`: [`SubNavigationPosition::Start`] unless
    /// set, [`SubNavigationPosition::End`], or [`SubNavigationPosition::Top`], as tabs above the
    /// page's content.
    pub fn sub_navigation_position(mut self, position: SubNavigationPosition) -> Self {
        self.checks.sets("sub_navigation_position");
        self.navigation.shell.sub_navigation_position = position;
        self
    }

    /// Adds a group of items to the user menu, above its theme choice and logout: each call is a group
    /// of its own, which a divider parts from the others. The panel fails to boot when a link has no
    /// [`url`](MenuItem::url), or two actions share a name.
    pub fn user_menu_items(mut self, items: impl IntoIterator<Item = MenuItem<U>>) -> Self {
        self.navigation.user_menu_groups.push(Vec::new());
        for item in items {
            if !item.has_target() {
                self.checks.problem(
                    "a user menu item has no URL: give it one, as in `MenuItem::new(\"Billing\").url(\"/billing\")`"
                        .to_owned(),
                );
            }
            if let Some(action) = item.menu_action()
                && self.user_menu_action(action.name()).is_some()
            {
                self.checks
                    .problem(format!("the user menu has the action `{}` twice", action.name()));
            }
            if let Some(group) = self.navigation.user_menu_groups.last_mut() {
                group.push(item);
            }
        }
        self
    }

    /// Where the user menu shows: [`UserMenuPosition::Topbar`], as the user's avatar at the end of
    /// the bar above the page, unless set, or [`UserMenuPosition::Sidebar`], at the sidebar's foot.
    /// A panel [`without_topbar`](Self::without_topbar) shows it at the sidebar's foot.
    pub fn user_menu_position(mut self, position: UserMenuPosition) -> Self {
        self.navigation.shell.user_menu_position = position;
        self
    }

    /// Leaves out the user menu, its items, theme choice and logout with it, as Filament's
    /// `userMenu(false)` does.
    pub fn without_user_menu(mut self) -> Self {
        self.navigation.shell.without_user_menu = true;
        self
    }

    /// The name that the user menu shows for a user. It defaults to their `name` attribute, or else
    /// their login.
    pub fn user_name_with<F>(mut self, name: F) -> Self
    where
        F: Fn(&U) -> String + Send + Sync + 'static,
    {
        self.checks.sets("user_name_with");
        self.navigation.user_name = Some(Arc::new(name));
        self
    }

    /// The URL of a user's avatar in the user menu, such as `|user: &User| user.avatar_url()`. It
    /// defaults to their `avatar_url` attribute; a user without one shows their initials.
    pub fn user_avatar_with<F>(mut self, avatar: F) -> Self
    where
        F: Fn(&U) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("user_avatar_with");
        self.navigation.user_avatar = Some(Arc::new(avatar));
        self
    }
}
