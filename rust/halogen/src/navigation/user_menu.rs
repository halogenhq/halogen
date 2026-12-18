use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::auth::Ability;

use super::build::is_visible;
use crate::PanelUser;
use crate::action::{AnyPanelAction, PanelAction};
use crate::i18n::Label;
use crate::icon_nodes;
use crate::panel::{AbilityList, AnyPanel};
use crate::resource::BoxAbility;
use crate::schema::{self, Color, Icon};

enum MenuTarget<U> {
    None,
    Url { url: Cow<'static, str>, new_tab: bool },
    Action(Arc<AnyPanelAction<U>>),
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
/// or another site, or a typed [`PanelAction`], which runs for the user, after its modal when it has
/// one:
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
    label: Label,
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
    pub(crate) fn abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        list.ability(self.visible.as_ref());
        if let MenuTarget::Action(action) = &self.target {
            action.abilities(list);
        }
    }

    /// A link that the panel needs a [`url`](Self::url) for, labelled in words, or by a catalog's key,
    /// which reads in the request's locale.
    pub fn new(label: impl Into<Label>) -> Self {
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
    pub fn action<A: PanelAction<U>>() -> Self {
        Self {
            target: MenuTarget::Action(Arc::new(AnyPanelAction::new::<A>())),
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

    pub(crate) fn has_target(&self) -> bool {
        !matches!(self.target, MenuTarget::None)
    }

    pub(crate) fn menu_action(&self) -> Option<&AnyPanelAction<U>> {
        match &self.target {
            MenuTarget::Action(action) => Some(action),
            _ => None,
        }
    }

    pub(crate) async fn to_schema_for(&self, user: &U) -> laravel::Result<Option<schema::MenuItem>> {
        if !is_visible(self.visible.as_ref(), Some(user)).await? {
            return Ok(None);
        }
        let item = schema::MenuItem {
            label: self.label.text(),
            icon: self.icon,
            color: self.color,
            ..schema::MenuItem::default()
        };
        Ok(match &self.target {
            MenuTarget::None => None,
            MenuTarget::Url { url, new_tab } => Some(schema::MenuItem {
                url: Some(url.to_string()),
                open_url_in_new_tab: *new_tab,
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

impl<U: PanelUser> AnyPanel<U> {
    pub(crate) fn user_menu_actions(&self) -> impl Iterator<Item = &AnyPanelAction<U>> {
        self.navigation
            .user_menu_groups
            .iter()
            .flatten()
            .filter_map(MenuItem::menu_action)
    }

    pub(crate) fn user_menu_action(&self, name: &str) -> Option<&AnyPanelAction<U>> {
        self.user_menu_actions().find(|action| action.name() == name)
    }

    pub(crate) fn tenant_menu_actions(&self) -> impl Iterator<Item = &AnyPanelAction<U>> {
        self.tenancy.menu_items.iter().filter_map(MenuItem::menu_action)
    }

    pub(crate) fn tenant_menu_action(&self, name: &str) -> Option<&AnyPanelAction<U>> {
        self.tenant_menu_actions().find(|action| action.name() == name)
    }

    // The name and the label of each action whose run names no resource and no page: the menus', the interfaces', the
    // factor providers' and those of the home dashboard, which has no path.
    pub(crate) fn own_action_labels(&self) -> BTreeMap<String, String> {
        let hosted = self
            .auth
            .multi_factor_authentication
            .iter()
            .flat_map(|factors| &factors.hosted);
        let home = self.pages.iter().filter(|page| page.slug().is_empty());
        self.user_menu_actions()
            .chain(self.tenant_menu_actions())
            .chain(self.actions.iter().map(|action| &**action))
            .chain(hosted.flat_map(|provider| provider.actions.iter()))
            .map(|action| (action.name().to_owned(), action.label()))
            .chain(home.flat_map(|page| page.action_labels()))
            .collect()
    }
}

pub(super) async fn user_menu<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Option<schema::UserMenu>> {
    if panel.navigation.shell.without_user_menu {
        return Ok(None);
    }
    let mut groups = Vec::new();
    for items in &panel.navigation.user_menu_groups {
        let mut group = Vec::new();
        for item in items {
            group.extend(item.to_schema_for(user).await?);
        }
        groups.push(group);
    }
    if let Some(profile) = panel.auth.profile
        && !panel.is_outside_tenant()
        && let Some(page) = panel.pages.iter().find(|page| page.page_type() == profile.page)
        && page.can_access(user).await?
    {
        let item = schema::MenuItem {
            label: (profile.label)().text(),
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
        position: panel.navigation.shell.user_menu_position(),
        icon_nodes: icon_nodes::of(&groups),
        groups,
    }))
}
