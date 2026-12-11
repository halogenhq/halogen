//! The panel's navigation and layout: its navigation groups and items, the user menu's name and
//! avatar, its density, widths and form defaults.

use std::sync::Arc;

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::Panel;
use crate::form::FormDefaults;
use crate::navigation::{NavigationGroup, NavigationItem};
use crate::panel_id::PanelId;
use crate::schema::{Density, SubNavigationPosition, Width};

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Adds the sidebar's `groups` in order, as [`navigation_group`](Self::navigation_group) adds each.
    pub fn navigation_groups(mut self, groups: impl IntoIterator<Item = NavigationGroup>) -> Self {
        for group in groups {
            crate::navigation::add_group(&mut self.navigation_groups, group);
        }
        self
    }

    /// Adds a group to the sidebar, after those added before, with its icon and whether it collapses,
    /// as Filament's `navigationGroups`. A group of a label added before keeps its place and its
    /// settings, and takes from this one those it leaves unset, so a plugin that adds a group of the
    /// host's keeps the host's icon. A group that a resource or item names but no call adds follows
    /// these, with neither.
    pub fn navigation_group(mut self, group: NavigationGroup) -> Self {
        crate::navigation::add_group(&mut self.navigation_groups, group);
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
        self.navigation_items.push(item);
        self
    }

    /// Where a record's sub-navigation shows beside its pages, its View and Edit pages and those of
    /// its relations, as Filament's `subNavigationPosition`: [`SubNavigationPosition::Start`] unless
    /// set, [`SubNavigationPosition::End`], or [`SubNavigationPosition::Top`], as tabs above the
    /// page's content.
    pub fn sub_navigation_position(mut self, position: SubNavigationPosition) -> Self {
        self.checks.sets("sub_navigation_position");
        self.shell.sub_navigation_position = position;
        self
    }

    /// The name that the user menu shows for a user. It defaults to their `name` attribute, or else
    /// their login.
    pub fn user_name_with<F>(mut self, name: F) -> Self
    where
        F: Fn(&U) -> String + Send + Sync + 'static,
    {
        self.checks.sets("user_name_with");
        self.user_name = Some(Arc::new(name));
        self
    }

    /// The URL of a user's avatar in the user menu, such as `|user: &User| user.avatar_url()`. It
    /// defaults to their `avatar_url` attribute; a user without one shows their initials.
    pub fn user_avatar_with<F>(mut self, avatar: F) -> Self
    where
        F: Fn(&U) -> Option<String> + Send + Sync + 'static,
    {
        self.checks.sets("user_avatar_with");
        self.user_avatar = Some(Arc::new(avatar));
        self
    }

    /// Asks before leaving a form with unsaved changes, for a visit to another page as for closing
    /// or reloading the tab.
    pub fn unsaved_changes_alerts(mut self) -> Self {
        self.unsaved_changes_alerts = true;
        self
    }

    /// Sets how much room the panel's controls, rows and sections take: [`Density::Comfortable`]
    /// unless set or a [`theme_preset`](Self::theme_preset) sets another, or [`Density::Compact`] for a
    /// team that works through long lists and forms, which then show more at once. On a touch screen
    /// every control keeps a hit area of at least 44px whatever the density.
    pub fn density(mut self, density: Density) -> Self {
        self.checks.sets("density");
        self.density = Some(density);
        self
    }

    /// Sets the defaults of the fields of the panel's forms, which a field's own modifiers override,
    /// as in `form_defaults(FormDefaults::new().without_seconds())` for pickers without seconds.
    pub fn form_defaults(mut self, defaults: FormDefaults) -> Self {
        self.checks.sets("form_defaults");
        self.form_defaults = defaults;
        self
    }

    /// How wide the pages' content is at most, as in `max_content_width(Width::Full)` for no bound.
    /// It defaults to 80rem, 1280 px ([`Width::SevenExtraLarge`]): on a wider screen the content keeps
    /// to the middle, while the top bar spans the window. A resource sets its own with
    /// `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument
    /// of `#[halogen::page]`, and a custom page with
    /// [`CustomPage::MAX_CONTENT_WIDTH`](crate::custom::CustomPage::MAX_CONTENT_WIDTH).
    pub fn max_content_width(mut self, width: Width) -> Self {
        self.checks.sets("max_content_width");
        self.max_content_width = Some(width);
        self
    }

    /// How wide the login pages' content is at most: the login, the password reset and the email
    /// verification prompt. It defaults to 24rem ([`Width::Small`]).
    pub fn simple_page_max_content_width(mut self, width: Width) -> Self {
        self.checks.sets("simple_page_max_content_width");
        self.simple_page_max_content_width = Some(width);
        self
    }
}
