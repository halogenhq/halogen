//! The panel's sidebar, with its groups, the resources' and pages' items and the panel's own, and
//! their badges, the user menu's items, and the breadcrumbs.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Ability;

use crate::branding::css_length;
use crate::http::PanelUser;
use crate::resource::{BoxAbility, BoxFuture};
use crate::schema::{self, Color, Icon, SidebarCollapsible};
use crate::{HasLabel, Panel, Resource};

/// The cookie that keeps whether the user collapsed the sidebar, `true` while it is open, which the
/// browser writes as shadcn's sidebar does.
pub(crate) const SIDEBAR_COOKIE: &str = "sidebar_state";

/// How the panel's shell shows around its pages, besides its branding.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shell {
    pub(crate) without_breadcrumbs: bool,
    pub(crate) sidebar: Sidebar,
}

impl<U: PanelUser> Panel<U> {
    /// Leaves out the breadcrumbs above the pages' headings, as Filament's `breadcrumbs(false)` does.
    pub fn without_breadcrumbs(mut self) -> Self {
        self.shell.without_breadcrumbs = true;
        self
    }

    /// How the sidebar collapses on a wide screen, and its widths:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).sidebar(Sidebar::new().fully_collapsible().width("18rem"))
    /// ```
    pub fn sidebar(mut self, sidebar: Sidebar) -> Self {
        self.shell.sidebar = sidebar;
        self
    }
}

/// The sidebar of [`Panel::sidebar`]: by default, it collapses to a strip of its icons, where each
/// group with an icon is one menu of its items, as Filament's `sidebarCollapsibleOnDesktop()`. The
/// toggle in the header and `Ctrl`/`⌘`+`B` collapse it, and it stays collapsed across the user's
/// visits. On a narrow screen, it opens over the page.
#[derive(Debug, Clone, Default)]
pub struct Sidebar {
    collapsible: SidebarCollapsible,
    width: Option<&'static str>,
    collapsed_width: Option<&'static str>,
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
    pub fn width(mut self, width: &'static str) -> Self {
        self.width = Some(css_length(width));
        self
    }

    /// The sidebar's width collapsed to its icons, a CSS length such as `4rem`.
    ///
    /// # Panics
    ///
    /// As [`width`](Self::width) does.
    #[track_caller]
    pub fn collapsed_width(mut self, width: &'static str) -> Self {
        self.collapsed_width = Some(css_length(width));
        self
    }

    /// The sidebar as the user's page receives it, collapsed when its cookie says so.
    pub(crate) fn to_schema(&self, is_collapsed: bool) -> schema::Sidebar {
        schema::Sidebar {
            collapsible: self.collapsible,
            width: self.width.map(Into::into),
            collapsed_width: self.collapsed_width.map(Into::into),
            is_collapsed: is_collapsed && self.collapsible != SidebarCollapsible::None,
        }
    }
}

/// A group of the sidebar, as Filament's navigation groups. The host types its groups, usually as an
/// enum whose [`HasLabel`] names each, which a resource joins with
/// `#[halogen::resource(navigation_group = Desk::Newsroom)]` and a [`NavigationItem`] with
/// [`group`](NavigationItem::group), so that a misspelt group doesn't compile. The groups that
/// [`Panel::navigation_groups`] declares come in its order, with their icons:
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
/// A group with an icon shows it beside its heading instead of its items' icons, and, in a sidebar
/// collapsed to its icons, as one menu of its items, as Filament does.
#[derive(Debug, Clone)]
pub struct NavigationGroup {
    label: String,
    icon: Option<Icon>,
    collapsible: bool,
    collapsed: bool,
}

impl NavigationGroup {
    /// The group `group`, headed by its label.
    pub fn new(group: impl HasLabel) -> Self {
        Self {
            label: group.label(),
            icon: None,
            collapsible: false,
            collapsed: false,
        }
    }

    /// The icon beside the group's heading.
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
}

/// The URL of a [`NavigationItem`] for a user.
type BoxUrl<U> = Arc<dyn Fn(&U) -> laravel::Result<String> + Send + Sync>;

/// Where a [`NavigationItem`] leads.
enum Target<U> {
    None,
    Url(&'static str),
    Using(BoxUrl<U>),
}

impl<U> Clone for Target<U> {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Url(url) => Self::Url(url),
            Self::Using(url) => Self::Using(Arc::clone(url)),
        }
    }
}

/// The badge of a [`NavigationItem`] for a user.
type BoxBadge<U> = Arc<dyn Fn(U) -> BoxFuture<'static, Option<Badge>> + Send + Sync>;

/// A link of the sidebar besides the resources' and pages', such as to a page of the application or
/// a resource's create page:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel)
///     .navigation_item(
///         NavigationItem::new("New post")
///             .url_using(|_user| PostResource::url(ResourcePage::Create))
///             .icon(Icon::SquarePen)
///             .group(Desk::Newsroom)
///             .visible(PostPolicy::create),
///     )
///     .navigation_item(
///         NavigationItem::new("Reports")
///             .url("https://reports.example.com")
///             .open_url_in_new_tab()
///             .visible(AdminPolicy::view_reports),
///     )
/// ```
pub struct NavigationItem<U> {
    label: &'static str,
    target: Target<U>,
    icon: Option<Icon>,
    group: Option<String>,
    sort: Option<i32>,
    visible: Option<BoxAbility<U>>,
    new_tab: bool,
    badge: Option<BoxBadge<U>>,
}

impl<U: PanelUser> NavigationItem<U> {
    /// An item that the panel needs a [`url`](Self::url) or [`url_using`](Self::url_using) for.
    pub fn new(label: &'static str) -> Self {
        Self {
            label,
            target: Target::None,
            icon: None,
            group: None,
            sort: None,
            visible: None,
            new_tab: false,
            badge: None,
        }
    }

    /// Where the item leads, such as `/reports` or another site's `https://` URL.
    pub fn url(mut self, url: &'static str) -> Self {
        self.target = Target::Url(url);
        self
    }

    /// Where the item leads for the user, from a typed target such as a resource's page,
    /// `|_user| PostResource::url(ResourcePage::Create)`, or from the user, as a link to their own
    /// records.
    pub fn url_using<F>(mut self, url: F) -> Self
    where
        F: Fn(&U) -> laravel::Result<String> + Send + Sync + 'static,
    {
        self.target = Target::Using(Arc::new(url));
        self
    }

    /// Opens the item's URL in a new tab, as for another site.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.new_tab = true;
        self
    }

    /// The icon before the item's label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The [`NavigationGroup`] that the item is in. Without one, the item is in the first group,
    /// which has no label.
    pub fn group(mut self, group: impl HasLabel) -> Self {
        self.group = Some(group.label());
        self
    }

    /// The item's place in its group, lowest first. The items without one follow.
    pub fn sort(mut self, sort: i32) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Shows the item only to the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_reports`, allows.
    pub fn visible<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.visible = Some(BoxAbility::new(ability));
        self
    }

    /// The item's badge for the user, such as a count, which loads after the page as a resource's
    /// `navigation_badge` does:
    ///
    /// ```ignore
    /// NavigationItem::new("Inbox").url("/inbox").badge(|user: User| async move {
    ///     let unread = Message::query().filter(Message::user_id.eq(user.id)).count().await?;
    ///     Ok((unread > 0).then(|| Badge::new(unread).tooltip("Unread messages")))
    /// })
    /// ```
    pub fn badge<F, Fut>(mut self, badge: F) -> Self
    where
        F: Fn(U) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Option<Badge>>> + Send + 'static,
    {
        self.badge = Some(Arc::new(move |user| Box::pin(badge(user))));
        self
    }

    /// Whether the item has a URL, which the panel requires.
    pub(crate) fn has_url(&self) -> bool {
        !matches!(self.target, Target::None)
    }

    /// The item's URL for `user`.
    fn url_for(&self, user: &U) -> laravel::Result<String> {
        match &self.target {
            Target::None => Ok(String::new()),
            Target::Url(url) => Ok((*url).to_owned()),
            Target::Using(url) => url(user),
        }
    }
}

impl<U> Clone for NavigationItem<U> {
    fn clone(&self) -> Self {
        Self {
            label: self.label,
            target: self.target.clone(),
            icon: self.icon,
            group: self.group.clone(),
            sort: self.sort,
            visible: self.visible.clone(),
            new_tab: self.new_tab,
            badge: self.badge.clone(),
        }
    }
}

/// A short text, such as a count, beside an item of the sidebar, which a resource's or a page's
/// `navigation_badge` function returns, or an item's [`badge`](NavigationItem::badge):
///
/// ```ignore
/// async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
///     let drafts = Post::query().filter(Post::published.eq(false)).count().await?;
///     Ok((drafts > 0).then(|| Badge::new(drafts).color(Color::Warning).tooltip("Drafts")))
/// }
/// ```
///
/// The badges load after the page, so that counting doesn't hold up a visit. A sidebar collapsed to
/// its icons shows a dot for each.
#[derive(Debug, Clone, PartialEq)]
pub struct Badge(schema::NavigationBadge);

impl Badge {
    /// A badge that shows `label`.
    pub fn new(label: impl Display) -> Self {
        Self(schema::NavigationBadge {
            label: label.to_string(),
            ..schema::NavigationBadge::default()
        })
    }

    /// The badge's color, `Color::Primary` unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.0.color = Some(color);
        self
    }

    /// What the badge counts, such as "Meetups this week", which a tooltip shows and assistive
    /// technology reads with the item.
    pub fn tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.0.tooltip = Some(tooltip.into());
        self
    }
}

/// A link of the user menu, above its appearance choice, such as to the user's profile:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).user_menu_items([
///     MenuItem::new("Profile").url("/profile").icon(Icon::CircleUser),
///     MenuItem::new("Billing").url("/billing").visible(AdminPolicy::view_billing),
/// ])
/// ```
pub struct MenuItem<U> {
    label: &'static str,
    url: Option<&'static str>,
    icon: Option<Icon>,
    visible: Option<BoxAbility<U>>,
}

impl<U: PanelUser> MenuItem<U> {
    /// An item that the panel needs a [`url`](Self::url) for.
    pub fn new(label: &'static str) -> Self {
        Self {
            label,
            url: None,
            icon: None,
            visible: None,
        }
    }

    /// Where the item leads, such as `/profile` or another site's `https://` URL.
    pub fn url(mut self, url: &'static str) -> Self {
        self.url = Some(url);
        self
    }

    /// The icon before the item's label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Shows the item only to the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_billing`, allows.
    pub fn visible<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.visible = Some(BoxAbility::new(ability));
        self
    }

    /// The item's URL, which the panel requires.
    pub(crate) fn has_url(&self) -> bool {
        self.url.is_some()
    }
}

impl<U> Clone for MenuItem<U> {
    fn clone(&self) -> Self {
        Self {
            label: self.label,
            url: self.url,
            icon: self.icon,
            visible: self.visible.clone(),
        }
    }
}

/// The user menu's items that `user` may see: the user's [`profile`](Panel::profile) first, then the
/// panel's items.
pub(crate) async fn user_menu<U: PanelUser>(panel: &Panel<U>, user: &U) -> laravel::Result<Vec<schema::MenuItem>> {
    let mut items = Vec::new();
    if let Some(profile) = panel.profile
        && let Some(page) = panel.pages.iter().find(|page| page.page_type() == profile.page)
        && page.can_access(user).await?
    {
        items.push(schema::MenuItem {
            label: profile.label.to_owned(),
            url: format!("{}/{}", panel.path, page.slug()),
            icon: Some(profile.icon),
        });
    }
    for item in &panel.user_menu_items {
        if is_visible(item.visible.as_ref(), user).await? {
            items.push(schema::MenuItem {
                label: item.label.into(),
                url: item.url.unwrap_or_default().into(),
                icon: item.icon,
            });
        }
    }
    Ok(items)
}

/// Whether `ability`, an item's visibility, allows `user`: an item without one shows to everyone.
async fn is_visible<U: PanelUser>(ability: Option<&BoxAbility<U>>, user: &U) -> laravel::Result<bool> {
    Ok(match ability {
        Some(ability) => ability.check(user).await?.allowed(),
        None => true,
    })
}

/// An item of the sidebar before it joins its group.
struct Entry {
    group: Option<String>,
    item: schema::NavigationItem,
}

/// The sidebar as `user` may see it: the items without a group, in a group without a label, then
/// the declared groups in the panel's order, then any other group in the order its first item
/// comes. In each group, the items with a sort come first, lowest first, then the others in the
/// panel's order. A group without an item the user may see is left out.
pub(crate) async fn navigation<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
) -> laravel::Result<Vec<schema::NavigationGroup>> {
    let mut entries = Vec::new();
    for resource in &panel.resources {
        if resource.should_register_navigation() && resource.can_view_any(user).await? {
            let url = resource_url(panel, &**resource);
            entries.push(Entry {
                group: resource.navigation_group(),
                item: schema::NavigationItem {
                    label: resource.navigation_label().into(),
                    active_pattern: format!("{url}*"),
                    url,
                    icon: resource.navigation_icon(),
                    sort: resource.navigation_sort(),
                    ..schema::NavigationItem::default()
                },
            });
        }
    }
    for page in &panel.pages {
        // The profile leads the user menu instead.
        let Some(navigation) = page.navigation().filter(|_| !panel.is_profile(page.page_type())) else {
            continue;
        };
        if page.can_access(user).await? {
            let url = format!("{}/{}", panel.path, page.slug());
            entries.push(Entry {
                group: navigation.group.map(HasLabel::label),
                item: schema::NavigationItem {
                    label: navigation.label.into(),
                    active_pattern: url.clone(),
                    url,
                    icon: navigation.icon,
                    sort: navigation.sort,
                    ..schema::NavigationItem::default()
                },
            });
        }
    }
    for item in &panel.navigation_items {
        if !is_visible(item.visible.as_ref(), user).await? {
            continue;
        }
        let url = item.url_for(user)?;
        entries.push(Entry {
            group: item.group.clone(),
            item: schema::NavigationItem {
                label: item.label.into(),
                // Exact, since a custom URL such as `/` would otherwise be the prefix of every page.
                active_pattern: url.clone(),
                url,
                icon: item.icon,
                sort: item.sort,
                should_open_url_in_new_tab: item.new_tab,
                ..schema::NavigationItem::default()
            },
        });
    }
    Ok(group(&panel.navigation_groups, entries))
}

fn group(declared: &[NavigationGroup], mut entries: Vec<Entry>) -> Vec<schema::NavigationGroup> {
    entries.sort_by_key(|entry| (entry.item.sort.is_none(), entry.item.sort));
    let mut groups: Vec<schema::NavigationGroup> = vec![schema::NavigationGroup::default()];
    groups.extend(declared.iter().map(|group| schema::NavigationGroup {
        label: Some(group.label.clone()),
        icon: group.icon,
        collapsible: group.collapsible,
        collapsed: group.collapsed,
        items: Vec::new(),
    }));
    for Entry { group, item } in entries {
        let index = match groups.iter().position(|known| known.label == group) {
            Some(index) => index,
            None => {
                groups.push(schema::NavigationGroup {
                    label: group,
                    ..schema::NavigationGroup::default()
                });
                groups.len() - 1
            }
        };
        groups[index].items.push(item);
    }
    groups.retain(|group| !group.items.is_empty());
    groups
}

/// The badges of the items that `user` may see, by the items' URLs: the resources', the pages' and
/// the panel's own.
pub(crate) async fn badges<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    for resource in &panel.resources {
        if !resource.should_register_navigation() {
            continue;
        }
        let Some(badge) = resource.navigation_badge(user) else {
            continue;
        };
        if resource.can_view_any(user).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(resource_url(panel, &**resource), badge);
        }
    }
    for page in &panel.pages {
        if page.navigation().is_none() || panel.is_profile(page.page_type()) {
            continue;
        }
        let Some(badge) = page.navigation_badge(user) else {
            continue;
        };
        if page.can_access(user).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(format!("{}/{}", panel.path, page.slug()), badge);
        }
    }
    for item in &panel.navigation_items {
        let Some(badge) = &item.badge else {
            continue;
        };
        if is_visible(item.visible.as_ref(), user).await?
            && let Some(Badge(badge)) = badge(user.clone()).await?
        {
            badges.insert(item.url_for(user)?, badge);
        }
    }
    Ok(badges)
}

/// Whether an item of the panel has a badge, which the pages then load.
pub(crate) fn has_badges<U: PanelUser>(panel: &Panel<U>, user: &U) -> bool {
    panel
        .resources
        .iter()
        .any(|resource| resource.should_register_navigation() && resource.navigation_badge(user).is_some())
        || panel.pages.iter().any(|page| {
            page.navigation().is_some() && !panel.is_profile(page.page_type()) && page.navigation_badge(user).is_some()
        })
        || panel.navigation_items.iter().any(|item| item.badge.is_some())
}

fn resource_url<U>(panel: &Panel<U>, resource: &dyn Resource<U>) -> String {
    format!("{}/{}", panel.path, resource.slug())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy)]
    enum Desk {
        Shop,
        Empty,
        Blog,
        Settings,
    }

    impl HasLabel for Desk {
        fn label(&self) -> String {
            match self {
                Self::Shop => "Shop",
                Self::Empty => "Empty",
                Self::Blog => "Blog",
                Self::Settings => "Settings",
            }
            .to_owned()
        }
    }

    fn entry(group: Option<Desk>, label: &str, sort: Option<i32>) -> Entry {
        Entry {
            group: group.map(|group| group.label()),
            item: schema::NavigationItem {
                label: label.into(),
                sort,
                ..schema::NavigationItem::default()
            },
        }
    }

    fn labels(groups: &[schema::NavigationGroup]) -> Vec<(Option<&str>, Vec<&str>)> {
        groups
            .iter()
            .map(|group| {
                let items = group.items.iter().map(|item| item.label.as_str()).collect();
                (group.label.as_deref(), items)
            })
            .collect()
    }

    #[test]
    fn ungrouped_items_lead_then_the_declared_groups_then_the_others() {
        let declared = [
            NavigationGroup::new(Desk::Shop).icon(Icon::ShoppingCart).collapsible(),
            NavigationGroup::new(Desk::Empty),
            NavigationGroup::new(Desk::Blog).collapsed(),
        ];
        let entries = vec![
            entry(Some(Desk::Settings), "Roles", None),
            entry(Some(Desk::Blog), "Posts", None),
            entry(None, "Users", None),
            entry(Some(Desk::Shop), "Orders", None),
        ];
        let groups = group(&declared, entries);
        assert_eq!(
            labels(&groups),
            [
                (None, vec!["Users"]),
                (Some("Shop"), vec!["Orders"]),
                (Some("Blog"), vec!["Posts"]),
                (Some("Settings"), vec!["Roles"]),
            ]
        );
        assert_eq!(groups[1].icon, Some(Icon::ShoppingCart));
        assert!(groups[1].collapsible && !groups[1].collapsed);
        assert!(
            groups[2].collapsible && groups[2].collapsed,
            "a collapsed group is collapsible"
        );
        assert!(!groups[3].collapsible);
    }

    #[test]
    fn sorted_items_come_first_lowest_first() {
        let entries = vec![
            entry(None, "Tags", None),
            entry(None, "Comments", Some(3)),
            entry(None, "Posts", Some(1)),
            entry(None, "Users", None),
        ];
        assert_eq!(
            labels(&group(&[], entries)),
            [(None, vec!["Posts", "Comments", "Tags", "Users"])]
        );
    }

    #[test]
    fn the_sidebar_collapses_to_its_icons_unless_set() {
        let collapsed = Sidebar::new().width("18rem").collapsed_width("4rem").to_schema(true);
        assert_eq!(collapsed.collapsible, SidebarCollapsible::Icon);
        assert_eq!(
            (collapsed.width.as_deref(), collapsed.collapsed_width.as_deref()),
            (Some("18rem"), Some("4rem"))
        );
        assert!(collapsed.is_collapsed);
        assert_eq!(
            Sidebar::new().fully_collapsible().to_schema(false).collapsible,
            SidebarCollapsible::Offcanvas
        );
        let fixed = Sidebar::new().without_collapsing().to_schema(true);
        assert!(!fixed.is_collapsed, "a sidebar that never collapses ignores the cookie");
    }

    #[test]
    #[should_panic(expected = "`18rem;}` isn't a CSS length")]
    fn a_width_cannot_end_the_rule() {
        let _ = Sidebar::new().width("18rem;}");
    }

    #[test]
    fn a_badge_carries_its_tooltip() {
        let Badge(badge) = Badge::new(3).color(Color::Info).tooltip("Meetups this week");
        assert_eq!(badge.label, "3");
        assert_eq!(badge.tooltip.as_deref(), Some("Meetups this week"));
    }
}
