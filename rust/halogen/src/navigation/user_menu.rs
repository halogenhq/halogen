//! The user menu: its items, the actions it runs, and its props for a request.

use std::borrow::Cow;
use std::sync::Arc;

use laravel::auth::Ability;

use super::build::is_visible;
use crate::action::{MenuAction, UserMenuAction};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::BoxAbility;
use crate::schema::{self, Color, Icon, UserMenuPosition};
use crate::{Panel, PanelId};

/// What a [`MenuItem`] does.
enum MenuTarget<U> {
    None,
    Url { url: Cow<'static, str>, new_tab: bool },
    Action(Arc<MenuAction<U>>),
}

impl<U> Clone for MenuTarget<U> {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Url { url, new_tab } => Self::Url {
                url: url.clone(),
                new_tab: *new_tab,
            },
            Self::Action(action) => Self::Action(Arc::clone(action)),
        }
    }
}

/// An item of the user menu, above its theme choice and logout: a link, such as to the user's profile
/// or another site, or a typed [`UserMenuAction`], which runs for the user, after its modal when it has
/// one, as Filament's user menu actions do:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .user_menu_items([
///         MenuItem::new("Billing").url("/billing").icon(Icon::CreditCard).visible_for(AdminPolicy::view_billing),
///         MenuItem::new("Help").url("https://help.example.com").open_url_in_new_tab(),
///     ])
///     .user_menu_items([MenuItem::action::<ClearMyDrafts>()])
/// ```
pub struct MenuItem<U> {
    label: Cow<'static, str>,
    target: MenuTarget<U>,
    icon: Option<Icon>,
    color: Option<Color>,
    visible: Option<BoxAbility<U>>,
}

impl<U> std::fmt::Debug for MenuItem<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("MenuItem").finish_non_exhaustive()
    }
}

impl<U: PanelUser> MenuItem<U> {
    /// A link that the panel needs a [`url`](Self::url) for.
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            label: label.into(),
            target: MenuTarget::None,
            icon: None,
            color: None,
            visible: None,
        }
    }

    /// The item of the action `A`, which its definition labels, and whose `authorize` decides who sees
    /// it.
    ///
    /// # Panics
    ///
    /// When `A` takes the name of a built-in action, or its modal can't be submitted.
    pub fn action<A: UserMenuAction<U>>() -> Self {
        Self {
            target: MenuTarget::Action(Arc::new(MenuAction::new::<A>())),
            ..Self::new("")
        }
    }

    /// Where the link leads, such as `/profile` or another site's `https://` URL.
    pub fn url(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.target = MenuTarget::Url {
            url: url.into(),
            new_tab: false,
        };
        self
    }

    /// Opens the link's URL in a new tab, as for another site.
    pub fn open_url_in_new_tab(mut self) -> Self {
        if let MenuTarget::Url { new_tab, .. } = &mut self.target {
            *new_tab = true;
        }
        self
    }

    /// The icon before the item's label, or before its action's.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The item's color, such as `Color::Danger` for one that deletes, or its action's.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Shows the item only to the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_billing`, allows.
    pub fn visible_for<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.visible = Some(BoxAbility::new(ability));
        self
    }

    /// Whether the item links somewhere or runs an action, which the panel requires.
    pub(crate) fn has_target(&self) -> bool {
        !matches!(self.target, MenuTarget::None)
    }

    /// The item's action, when it runs one.
    pub(crate) fn menu_action(&self) -> Option<&MenuAction<U>> {
        match &self.target {
            MenuTarget::Action(action) => Some(action),
            _ => None,
        }
    }

    /// The item as `user` sees it, or `None` when it is hidden from them.
    pub(crate) async fn to_schema_for(&self, user: &U) -> laravel::Result<Option<schema::MenuItem>> {
        if !is_visible(self.visible.as_ref(), Some(user)).await? {
            return Ok(None);
        }
        let item = schema::MenuItem {
            label: self.label.to_string(),
            icon: self.icon,
            color: self.color,
            ..schema::MenuItem::default()
        };
        Ok(match &self.target {
            MenuTarget::None => None,
            MenuTarget::Url { url, new_tab } => Some(schema::MenuItem {
                url: Some(url.to_string()),
                should_open_url_in_new_tab: *new_tab,
                ..item
            }),
            MenuTarget::Action(action) => action.to_schema_for(user).await?.map(|action| schema::MenuItem {
                label: action.label.clone(),
                icon: item.icon.or(action.icon),
                color: item.color.or(action.color),
                action: Some(action),
                ..item
            }),
        })
    }
}

impl<U> Clone for MenuItem<U> {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            target: self.target.clone(),
            icon: self.icon,
            color: self.color,
            visible: self.visible.clone(),
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Adds a group of items to the user menu, above its theme choice and logout: each call is a group
    /// of its own, which a divider parts from the others. The panel fails to boot when a link has no
    /// [`url`](MenuItem::url), or two actions share a name.
    pub fn user_menu_items(mut self, items: impl IntoIterator<Item = MenuItem<U>>) -> Self {
        self.user_menu_groups.push(Vec::new());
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
            if let Some(group) = self.user_menu_groups.last_mut() {
                group.push(item);
            }
        }
        self
    }

    /// Where the user menu shows: [`UserMenuPosition::Topbar`], as the user's avatar at the end of
    /// the bar above the page, unless set, or [`UserMenuPosition::Sidebar`], at the sidebar's foot.
    /// A panel [`without_topbar`](Self::without_topbar) shows it at the sidebar's foot.
    pub fn user_menu_position(mut self, position: UserMenuPosition) -> Self {
        self.shell.user_menu_position = position;
        self
    }

    /// Leaves out the user menu, its items, theme choice and logout with it, as Filament's
    /// `userMenu(false)` does.
    pub fn without_user_menu(mut self) -> Self {
        self.shell.without_user_menu = true;
        self
    }
}

impl<U: PanelUser> AnyPanel<U> {
    /// The user menu's action named `name`.
    pub(crate) fn user_menu_action(&self, name: &str) -> Option<&MenuAction<U>> {
        self.user_menu_groups
            .iter()
            .flatten()
            .filter_map(MenuItem::menu_action)
            .find(|action| action.name() == name)
    }

    /// The tenant menu's action named `name`.
    pub(crate) fn tenant_menu_action(&self, name: &str) -> Option<&MenuAction<U>> {
        self.tenancy
            .menu_items
            .iter()
            .filter_map(MenuItem::menu_action)
            .find(|action| action.name() == name)
    }
}

/// The user menu as `user` may see it: the user's [`profile`](Panel::profile) leads the first group,
/// then the panel's items, in their groups. A group without an item the user may see is left out.
pub(crate) async fn user_menu<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Option<schema::UserMenu>> {
    if panel.shell.without_user_menu {
        return Ok(None);
    }
    let mut groups = Vec::new();
    for items in &panel.user_menu_groups {
        let mut group = Vec::new();
        for item in items {
            group.extend(item.to_schema_for(user).await?);
        }
        groups.push(group);
    }
    if let Some(profile) = panel.profile
        && !panel.is_outside_tenant()
        && let Some(page) = panel.pages.iter().find(|page| page.page_type() == profile.page)
        && page.can_access(user).await?
    {
        let item = schema::MenuItem {
            label: profile.label.to_owned(),
            url: Some(format!("{}/{}", panel.base_path(), page.slug())),
            icon: Some(profile.icon),
            ..schema::MenuItem::default()
        };
        match groups.first_mut() {
            Some(first) => first.insert(0, item),
            None => groups.push(vec![item]),
        }
    }
    groups.retain(|group: &Vec<schema::MenuItem>| !group.is_empty());
    Ok(Some(schema::UserMenu {
        position: panel.shell.user_menu_position(),
        groups,
    }))
}
