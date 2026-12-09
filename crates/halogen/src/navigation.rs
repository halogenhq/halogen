//! The panel's navigation, in the sidebar or the topbar, with its groups, the resources' and pages'
//! items and the panel's own, nested under their parents, and their badges, the user menu's items,
//! and the breadcrumbs.

use std::any::TypeId;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::future::Future;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::sync::{Arc, LazyLock};

use laravel::auth::Ability;
use laravel::inertia;
use serde_json::Value;

use crate::PanelId;
use crate::action::{MenuAction, UserMenuAction};
use crate::boot::short_name;
use crate::branding::css_length;
use crate::http::PanelUser;
use crate::page::{AnyPage, PanelPage};
use crate::panel::AnyPanel;
use crate::resource::{BoxAbility, BoxFuture};
use crate::schema::{
    self, Color, DatabaseNotificationsPosition, Icon, ScreenSize, SidebarCollapsible, SubNavigationPosition,
    UserMenuPosition,
};
use crate::{HasLabel, Panel, Resource};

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

/// The navigation that [`Panel::navigation_using`] builds for a user.
pub(crate) type BoxNavigationBuilder<U> = Arc<dyn Fn(NavigationBuilder<U>, &U) -> NavigationBuilder<U> + Send + Sync>;

impl<U: PanelUser, I: PanelId> Panel<U, I> {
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

    /// Shows the navigation in the topbar instead of the sidebar, as Filament's `topNavigation()`:
    /// the items without a group lead, as links, and each group is a menu of its items, a child under
    /// its parent. Below the sidebar's [`breakpoint`](Sidebar::breakpoint), the topbar's button opens
    /// the sidebar over the page with the same navigation. The user menu and the bell show in the
    /// topbar. The panel fails to boot when it has no topbar or no navigation.
    pub fn top_navigation(mut self) -> Self {
        self.shell.top_navigation = true;
        self
    }

    /// Leaves out the navigation, as Filament's `navigation(false)`: no sidebar, and no menu in the
    /// topbar, which keeps the brand, the breadcrumbs, the bell and the user menu, as for a panel of a
    /// few pages that link to each other. The pages stay at their URLs, and their policies still
    /// decide who opens them. The panel fails to boot without a topbar.
    pub fn without_navigation(mut self) -> Self {
        self.shell.without_navigation = true;
        self
    }

    /// Leaves out the bar above the pages, as Filament's `topbar(false)`: the breadcrumbs head the
    /// page's content, beside the sidebar's toggle, and the user menu and the bell show at the
    /// sidebar's foot.
    pub fn without_topbar(mut self) -> Self {
        self.shell.without_topbar = true;
        self
    }

    /// Builds the navigation for each user, as Filament's `navigation(fn (NavigationBuilder $builder))`,
    /// in place of the one that the panel builds from its resources, pages, groups and items. It runs
    /// once for each user and their attributes, such as their role, as the panel's own does, and the
    /// browser keeps what it built from page to page.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).navigation_using(|builder, user: &User| {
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
    /// and an item's [`visible`](NavigationItem::visible) still applies. An item that names a
    /// resource or a page that the panel doesn't register fails the request that builds it.
    pub fn navigation_using<F>(mut self, build: F) -> Self
    where
        F: Fn(NavigationBuilder<U>, &U) -> NavigationBuilder<U> + Send + Sync + 'static,
    {
        self.navigation_using = Some(Arc::new(build));
        self
    }
}

/// The navigation that [`Panel::navigation_using`] builds for a user: the items without a group,
/// then the groups, each with its items, in the order the builder adds them.
pub struct NavigationBuilder<U> {
    groups: Vec<NavigationGroup>,
    items: Vec<(Option<String>, NavigationItem<U>)>,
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
    /// [`group`](NavigationItem::group). A group added twice keeps its first settings and takes the
    /// items of both.
    pub fn group(mut self, group: NavigationGroup, items: impl IntoIterator<Item = NavigationItem<U>>) -> Self {
        let label = group.label.clone();
        if self.groups.iter().all(|known| known.label != label) {
            self.groups.push(group);
        }
        self.items
            .extend(items.into_iter().map(|item| (Some(label.clone()), item)));
        self
    }
}

/// The sidebar of [`Panel::sidebar`]: by default, it collapses to a strip of its icons, where each
/// group with an icon is one menu of its items, as Filament's `sidebarCollapsibleOnDesktop()`. The
/// toggle in the header and `Ctrl`/`⌘`+`B` collapse it, and it stays collapsed across the user's
/// visits. On a screen narrower than its [`breakpoint`](Self::breakpoint), it opens over the page.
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

/// A URL for a user, such as a [`NavigationItem`]'s or the panel's home.
pub(crate) type BoxUrl<U> = Arc<dyn Fn(&U) -> laravel::Result<String> + Send + Sync>;

/// A resource or a page by its type, which a [`NavigationItem`] stands for or nests under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Registered {
    id: TypeId,
    name: &'static str,
}

impl Registered {
    fn of<T: ?Sized + 'static>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            name: short_name::<T>(),
        }
    }
}

/// Where a [`NavigationItem`] leads.
enum Target<U> {
    None,
    Url(Cow<'static, str>),
    Using(BoxUrl<U>),
    /// The list of a resource, or a page, that the panel registers.
    Registered(Registered),
}

impl<U> Clone for Target<U> {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Url(url) => Self::Url(url.clone()),
            Self::Using(url) => Self::Using(Arc::clone(url)),
            Self::Registered(registered) => Self::Registered(*registered),
        }
    }
}

/// The badge of a [`NavigationItem`] for a user.
type BoxBadge<U> = Arc<dyn Fn(U) -> BoxFuture<'static, Option<Badge>> + Send + Sync>;

/// An item of the navigation: a link besides the resources' and pages', such as to a page of the
/// application or a resource's create page, or the item of a resource or a page, nested under
/// another or with an icon of its own while it is active:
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
///     .navigation_item(NavigationItem::resource::<CategoryResource>().parent_item::<PostResource>())
///     .navigation_item(
///         NavigationItem::new("Reports")
///             .url("https://reports.example.com")
///             .open_url_in_new_tab()
///             .visible(AdminPolicy::view_reports),
///     )
/// ```
pub struct NavigationItem<U> {
    label: Cow<'static, str>,
    target: Target<U>,
    icon: Option<Icon>,
    active_icon: Option<Icon>,
    group: Option<String>,
    parent: Option<Registered>,
    sort: Option<i32>,
    visible: Option<BoxAbility<U>>,
    new_tab: bool,
    badge: Option<BoxBadge<U>>,
}

impl<U: PanelUser> NavigationItem<U> {
    /// An item that the panel needs a [`url`](Self::url) or [`url_using`](Self::url_using) for.
    pub fn new(label: impl Into<Cow<'static, str>>) -> Self {
        Self {
            label: label.into(),
            target: Target::None,
            icon: None,
            active_icon: None,
            group: None,
            parent: None,
            sort: None,
            visible: None,
            new_tab: false,
            badge: None,
        }
    }

    /// The item of the resource `R`, which leads to its list: with its navigation label, icon,
    /// group, sort and badge unless the item sets its own, and shown only to the users whom its
    /// policy's `view_any` allows. The panel registers `R` with [`Panel::resource`].
    pub fn resource<R: Resource<U> + 'static>() -> Self {
        Self {
            target: Target::Registered(Registered::of::<R>()),
            ..Self::new("")
        }
    }

    /// The item of the page `P`, a schema page, a custom page or a dashboard: with its navigation
    /// label, icon, group, sort and badge unless the item sets its own, and shown only to the users
    /// whom its policy allows. A page without a navigation item of its own (`navigation = false`)
    /// has none to show.
    pub fn page<P: PanelPage<User = U>>() -> Self {
        Self {
            target: Target::Registered(Registered::of::<P>()),
            ..Self::new("")
        }
    }

    /// Where the item leads, such as `/reports` or another site's `https://` URL.
    pub fn url(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.target = Target::Url(url.into());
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

    /// The icon in place of [`icon`](Self::icon) while the item is active, as Filament's
    /// `activeNavigationIcon`, such as a filled shape of the same picture.
    pub fn active_icon(mut self, icon: Icon) -> Self {
        self.active_icon = Some(icon);
        self
    }

    /// The [`NavigationGroup`] that the item is in. Without one, the item is in the first group,
    /// which has no label, or in its resource's or page's group.
    pub fn group(mut self, group: impl HasLabel) -> Self {
        self.group = Some(group.label());
        self
    }

    /// Nests the item under the item of `T`, a resource or a page that the panel registers, as
    /// Filament's `navigationParentItem`: the navigation shows it below its parent, as one of the
    /// parent's children, which always show. Both items are in the same group, and a child has no
    /// children of its own. A user who doesn't see the parent sees the item in its place.
    pub fn parent_item<T: Send + Sync + 'static>(mut self) -> Self {
        self.parent = Some(Registered::of::<T>());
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

    /// The item's URL for `user`, or for a guest when `user` is `None`, whom a URL built for a user
    /// gives none.
    fn url_for(&self, panel: &AnyPanel<U>, user: Option<&U>) -> laravel::Result<String> {
        match &self.target {
            Target::None => Ok(String::new()),
            Target::Url(url) => Ok(url.to_string()),
            Target::Using(url) => user.map_or_else(|| Ok(String::new()), |user| url(user)),
            Target::Registered(registered) => Ok(match find(panel, registered.id) {
                Some(Found::Resource(resource)) => resource_url(panel, resource),
                Some(Found::Page(page)) => page_url(panel, page),
                None => String::new(),
            }),
        }
    }
}

impl<U> NavigationItem<U> {
    /// The resource or the page that the item stands for, if it does.
    fn registered(&self) -> Option<Registered> {
        match self.target {
            Target::Registered(registered) => Some(registered),
            _ => None,
        }
    }
}

impl<U> Clone for NavigationItem<U> {
    fn clone(&self) -> Self {
        Self {
            label: self.label.clone(),
            target: self.target.clone(),
            icon: self.icon,
            active_icon: self.active_icon,
            group: self.group.clone(),
            parent: self.parent,
            sort: self.sort,
            visible: self.visible.clone(),
            new_tab: self.new_tab,
            badge: self.badge.clone(),
        }
    }
}

/// A short text, such as a count, beside an item of the sidebar, which a resource's or a page's
/// `navigation_badge` function returns, or an item's [`badge`](NavigationItem::badge), or on the
/// corner of an action's trigger, as its definition's `count_badge` or `badge_with` sets it:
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
    /// The badge as the schema has it.
    pub(crate) fn into_schema(self) -> schema::NavigationBadge {
        self.0
    }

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
///         MenuItem::new("Billing").url("/billing").icon(Icon::CreditCard).visible(AdminPolicy::view_billing),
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
    pub fn visible<F, M>(mut self, ability: F) -> Self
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

/// What tells this run of the application from the others, so that a deploy, which may change
/// which items a user sees, sends each user's sidebar and user menu again.
static RUN: LazyLock<u64> = LazyLock::new(|| RandomState::new().hash_one("halogen.navigation"));

/// The key under which the browser keeps the sidebar and the user menu of the user whose
/// `attributes` these are, as `once` props, so that a visit from a page that has them computes
/// neither. It changes with the user and any of their attributes, such as their role, with the
/// tenant whose segment the URL names, whose pages the items lead to, with the locale, the panel's
/// messages and the application's run, and the browser then asks for both again.
pub(crate) fn key<U>(panel: &AnyPanel<U>, attributes: &Value, tenant: Option<&str>, locale: &str) -> String {
    let mut hasher = DefaultHasher::new();
    (
        panel.channel_path(),
        attributes.to_string(),
        tenant,
        locale,
        panel.translator.version(),
        *RUN,
    )
        .hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Whether `ability`, an item's visibility, allows `user`, or a guest when `user` is `None`: an item
/// without one shows to everyone.
async fn is_visible<U: PanelUser>(ability: Option<&BoxAbility<U>>, user: Option<&U>) -> laravel::Result<bool> {
    Ok(match ability {
        Some(ability) => ability.check_viewer(user).await?.allowed(),
        None => true,
    })
}

/// An item of the navigation before it joins its group and its parent.
struct Entry {
    group: Option<String>,
    /// The resource or the page whose item it is, which a child names as its parent.
    target: Option<TypeId>,
    parent: Option<TypeId>,
    item: schema::NavigationItem,
}

/// A resource or a page that the panel registers.
enum Found<'a, U> {
    Resource(&'a dyn Resource<U>),
    Page(&'a dyn AnyPage<U>),
}

/// The resource or the page of the type `id`, when the panel registers it.
fn find<U: 'static>(panel: &AnyPanel<U>, id: TypeId) -> Option<Found<'_, U>> {
    if let Some(slug) = panel.resource_slugs.get(&id) {
        return panel
            .resources
            .iter()
            .find(|resource| resource.slug() == slug)
            .map(|resource| Found::Resource(&**resource));
    }
    panel
        .pages
        .iter()
        .find(|page| page.page_type() == id)
        .map(|page| Found::Page(&**page))
}

/// The panel's item that stands for the resource or the page of the type `id`, in place of the one
/// that it adds itself.
fn own_item<U>(panel: &AnyPanel<U>, id: TypeId) -> Option<&NavigationItem<U>> {
    panel
        .navigation_items
        .iter()
        .find(|item| item.registered().is_some_and(|registered| registered.id == id))
}

/// The type of the resource `resource`.
fn resource_type<U>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> Option<TypeId> {
    panel
        .resource_slugs
        .iter()
        .find(|(_, slug)| *slug == resource.slug())
        .map(|(id, _)| *id)
}

/// The item of `resource`, whose type is `id`, as `user` or a guest sees it: `None` when its policy's
/// `view_any` hides it from them.
async fn resource_entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    resource: &dyn Resource<U>,
    id: Option<TypeId>,
) -> laravel::Result<Option<Entry>> {
    if !resource.can_view_any(user).await? {
        return Ok(None);
    }
    let url = resource_url(panel, resource);
    Ok(Some(Entry {
        group: resource.navigation_group(),
        target: id,
        parent: None,
        item: schema::NavigationItem {
            label: resource.navigation_label().into(),
            active_pattern: format!("{url}*"),
            url,
            icon: resource.navigation_icon(),
            sort: resource.navigation_sort(),
            ..schema::NavigationItem::default()
        },
    }))
}

/// The item of `page` as `user` sees it: `None` when the page has no item, or its policy hides it
/// from them, and for a guest, whom pages are closed to. The profile has none, since it leads the
/// user menu instead, and neither have the tenant's profile and the page that registers a tenant,
/// which the tenant menu links to.
async fn page_entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    page: &dyn AnyPage<U>,
) -> laravel::Result<Option<Entry>> {
    let Some(user) = user else {
        return Ok(None);
    };
    let shown = !panel.is_profile(page.page_type()) && !panel.tenancy.is_tenant_page(page.page_type());
    let Some(navigation) = page.navigation().filter(|_| shown) else {
        return Ok(None);
    };
    // A cluster shows to whoever may open one of its members, and is active on each of their pages.
    let allowed = match page.as_cluster() {
        Some(cluster) => !crate::cluster::sub_navigation(panel, user, cluster.slug, None)
            .await?
            .is_empty(),
        None => page.can_access(user).await?,
    };
    if !allowed {
        return Ok(None);
    }
    let url = page_url(panel, page);
    Ok(Some(Entry {
        group: navigation.group.map(HasLabel::label),
        target: Some(page.page_type()),
        parent: None,
        item: schema::NavigationItem {
            label: navigation.label.into(),
            active_pattern: match page.as_cluster() {
                Some(_) => format!("{url}/*"),
                None => url.clone(),
            },
            url,
            icon: navigation.icon,
            sort: navigation.sort,
            ..schema::NavigationItem::default()
        },
    }))
}

/// `item` as `user` or a guest sees it, over the item of the resource or the page that it stands
/// for: `None` when its `visible`, or the policy of its resource or page, hides it from them, and
/// for a guest when its URL is built for a user.
async fn item_entry<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
    item: &NavigationItem<U>,
) -> laravel::Result<Option<Entry>> {
    if (user.is_none() && matches!(item.target, Target::Using(_))) || !is_visible(item.visible.as_ref(), user).await? {
        return Ok(None);
    }
    let entry = match item.registered() {
        Some(registered) => match find(panel, registered.id) {
            Some(Found::Resource(resource)) => resource_entry(panel, user, resource, Some(registered.id)).await?,
            Some(Found::Page(page)) => page_entry(panel, user, page).await?,
            None => {
                return Err(laravel::Error::msg(format!(
                    "the navigation names `{}`, which the panel doesn't register: add it with `resource` or `page`",
                    registered.name
                )));
            }
        },
        None => {
            let url = item.url_for(panel, user)?;
            Some(Entry {
                group: None,
                target: None,
                parent: None,
                item: schema::NavigationItem {
                    label: item.label.to_string(),
                    // Exact, since a custom URL such as `/` would otherwise be the prefix of every page.
                    active_pattern: url.clone(),
                    url,
                    ..schema::NavigationItem::default()
                },
            })
        }
    };
    Ok(entry.map(|mut entry| {
        entry.group = item.group.clone().or(entry.group);
        entry.parent = item.parent.map(|parent| parent.id);
        entry.item.icon = item.icon.or(entry.item.icon);
        entry.item.active_icon = item.active_icon;
        entry.item.sort = item.sort.or(entry.item.sort);
        entry.item.should_open_url_in_new_tab = item.new_tab;
        entry
    }))
}

/// The navigation as `user` may see it, or a guest when `user` is `None`, empty in a panel
/// `without_navigation`, and in a panel with tenants on a page outside any tenant, whose items would
/// lead into none: the one that the panel's [`navigation_using`](Panel::navigation_using)
/// builds for a user, or else, and for a guest, the panel's own,
/// where the items of the resources and pages come in the panel's order, each in place of the item
/// that the panel adds for it, then the panel's other items. The items without a group lead, in a
/// group without a label, then the declared groups in their order, then any other group in the order
/// its first item comes. In each group, the items with a sort come first, lowest first, then the
/// others in that order, and each child follows under its parent. A group without an item the user
/// may see is left out.
pub(crate) async fn navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: Option<&U>,
) -> laravel::Result<Vec<schema::NavigationGroup>> {
    if panel.shell.without_navigation || panel.is_outside_tenant() {
        return Ok(Vec::new());
    }
    if let (Some(build), Some(user)) = (&panel.navigation_using, user) {
        let builder = build(NavigationBuilder::new(), user);
        let mut entries = Vec::new();
        for (group, item) in &builder.items {
            if let Some(mut entry) = item_entry(panel, Some(user), item).await? {
                entry.group = group.clone();
                entries.push(entry);
            }
        }
        return Ok(group(&builder.groups, entries));
    }
    let mut entries = Vec::new();
    // The members of a cluster show in its sub-navigation rather than here.
    for resource in panel.resources.iter().filter(|resource| resource.cluster().is_none()) {
        let id = resource_type(panel, &**resource);
        let entry = match id.and_then(|id| own_item(panel, id)) {
            Some(item) => item_entry(panel, user, item).await?,
            None if resource.should_register_navigation() => resource_entry(panel, user, &**resource, id).await?,
            None => None,
        };
        entries.extend(entry);
    }
    for page in panel.pages.iter().filter(|page| page.cluster().is_none()) {
        let entry = match own_item(panel, page.page_type()) {
            Some(item) => item_entry(panel, user, item).await?,
            None => page_entry(panel, user, &**page).await?,
        };
        entries.extend(entry);
    }
    for item in panel.navigation_items.iter().filter(|item| item.registered().is_none()) {
        entries.extend(item_entry(panel, user, item).await?);
    }
    entries.extend(activity_entry(panel, user).await?);
    Ok(group(&panel.navigation_groups, entries))
}

/// The item of the panel's Activity page, for the users whom its ability allows.
async fn activity_entry<U: PanelUser>(panel: &AnyPanel<U>, user: Option<&U>) -> laravel::Result<Option<Entry>> {
    let (Some(ability), Some(user)) = (panel.activity_log.as_ref().and_then(|log| log.page.as_ref()), user) else {
        return Ok(None);
    };
    if !ability.check(user).await?.allowed() {
        return Ok(None);
    }
    let url = panel.url("/activity");
    Ok(Some(Entry {
        group: None,
        target: None,
        parent: None,
        item: schema::NavigationItem {
            label: panel.trans("activity.title", &[]),
            active_pattern: url.clone(),
            url,
            icon: Some(Icon::Activity),
            ..schema::NavigationItem::default()
        },
    }))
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
    for Entry { group, item, .. } in nest(entries) {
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

/// `entries` with each child moved under its parent's item, after the parent's other children: a
/// child whose parent the user doesn't see in the child's group stays in its place.
fn nest(entries: Vec<Entry>) -> Vec<Entry> {
    let parents: Vec<Option<usize>> = entries
        .iter()
        .map(|entry| {
            let parent = entry.parent?;
            entries
                .iter()
                .position(|other| other.parent.is_none() && other.target == Some(parent) && other.group == entry.group)
        })
        .collect();
    let mut nested: Vec<Option<Entry>> = entries.into_iter().map(Some).collect();
    for (index, parent) in parents.into_iter().enumerate() {
        let Some(parent) = parent else { continue };
        // A parent names no parent of its own, so it is never taken as a child.
        if let Some(child) = nested[index].take()
            && let Some(parent) = nested[parent].as_mut()
        {
            parent.item.children.push(child.item);
        }
    }
    nested.into_iter().flatten().collect()
}

/// The badge of `item` for `user`, by the item's URL: its own, or else that of the resource or the
/// page that it stands for. An item hidden from the user has none.
async fn item_badge<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    item: &NavigationItem<U>,
) -> laravel::Result<Option<(String, schema::NavigationBadge)>> {
    if !is_visible(item.visible.as_ref(), Some(user)).await? {
        return Ok(None);
    }
    let badge = match (
        &item.badge,
        item.registered().and_then(|registered| find(panel, registered.id)),
    ) {
        (Some(badge), _) => badge(user.clone()).await?,
        (None, Some(Found::Resource(resource))) => {
            let Some(badge) = resource.navigation_badge(user) else {
                return Ok(None);
            };
            if !resource.can_view_any(Some(user)).await? {
                return Ok(None);
            }
            badge.await?
        }
        (None, Some(Found::Page(page))) => {
            let Some(badge) = page.navigation_badge(user) else {
                return Ok(None);
            };
            if !page.can_access(user).await? {
                return Ok(None);
            }
            badge.await?
        }
        (None, None) => None,
    };
    match badge {
        Some(Badge(badge)) => Ok(Some((item.url_for(panel, Some(user))?, badge))),
        None => Ok(None),
    }
}

/// The badges of the items that `user` may see, by the items' URLs: the resources', the pages' and
/// the panel's own, or those of the items that [`navigation_using`](Panel::navigation_using) builds.
pub(crate) async fn badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    if panel.shell.without_navigation {
        return Ok(badges);
    }
    if let Some(build) = &panel.navigation_using {
        let builder = build(NavigationBuilder::new(), user);
        for (_, item) in &builder.items {
            badges.extend(item_badge(panel, user, item).await?);
        }
        return Ok(badges);
    }
    for resource in &panel.resources {
        if !resource.should_register_navigation()
            || resource.cluster().is_some()
            || resource_type(panel, &**resource).is_some_and(|id| own_item(panel, id).is_some())
        {
            continue;
        }
        let Some(badge) = resource.navigation_badge(user) else {
            continue;
        };
        if resource.can_view_any(Some(user)).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(resource_url(panel, &**resource), badge);
        }
    }
    for page in &panel.pages {
        if page.navigation().is_none()
            || page.cluster().is_some()
            || panel.is_profile(page.page_type())
            || own_item(panel, page.page_type()).is_some()
        {
            continue;
        }
        let Some(badge) = page.navigation_badge(user) else {
            continue;
        };
        if page.can_access(user).await?
            && let Some(Badge(badge)) = badge.await?
        {
            badges.insert(page_url(panel, &**page), badge);
        }
    }
    for item in &panel.navigation_items {
        badges.extend(item_badge(panel, user, item).await?);
    }
    Ok(badges)
}

/// The `navigationBadges` prop of `user`, a user who may be shown a badge: the badges load once the
/// page shows and asks for them, and in a panel that broadcasts, a write of a record of a resource
/// whose badge the user may see reloads them, throttled, in place of the next page's reload. The page's
/// channels are those of the tenant whose segment is `tenant`, which the route names before
/// `IdentifyTenant` runs.
pub(crate) async fn badges_prop<U: PanelUser>(
    panel: Arc<AnyPanel<U>>,
    user: U,
    tenant: Option<&str>,
) -> laravel::Result<inertia::Prop> {
    let mut listeners = Vec::new();
    if crate::broadcast::is_connected(&panel) {
        for resource in &panel.resources {
            if resource.should_register_navigation()
                && resource.navigation_badge(&user).is_some()
                && resource.can_view_any(Some(&user)).await?
            {
                listeners.extend(crate::broadcast::records_listeners(
                    &panel.channel_path(),
                    tenant,
                    resource.slug(),
                )?);
            }
        }
    }
    let prop = inertia::optional(async move || badges(&panel, &user).await);
    Ok(match listeners.is_empty() {
        true => prop,
        false => crate::broadcast::live(prop, &listeners),
    })
}

/// Whether an item that `user` may be shown has a badge, which the pages then load: none in a panel
/// with tenants on a page outside any tenant, `in_tenant` false, whose navigation is empty.
pub(crate) fn has_badges<U: PanelUser>(panel: &AnyPanel<U>, user: &U, in_tenant: bool) -> bool {
    if panel.shell.without_navigation || (panel.tenancy.is_enabled() && !in_tenant) {
        return false;
    }
    let has_badge = |item: &NavigationItem<U>| {
        item.badge.is_some()
            || match item.registered().and_then(|registered| find(panel, registered.id)) {
                Some(Found::Resource(resource)) => resource.navigation_badge(user).is_some(),
                Some(Found::Page(page)) => page.navigation_badge(user).is_some(),
                None => false,
            }
    };
    if let Some(build) = &panel.navigation_using {
        return build(NavigationBuilder::new(), user)
            .items
            .iter()
            .any(|(_, item)| has_badge(item));
    }
    panel.resources.iter().any(|resource| {
        resource.should_register_navigation()
            && resource.cluster().is_none()
            && resource.navigation_badge(user).is_some()
    }) || panel.pages.iter().any(|page| {
        page.navigation().is_some()
            && page.cluster().is_none()
            && !panel.is_profile(page.page_type())
            && !panel.tenancy.is_tenant_page(page.page_type())
            && page.navigation_badge(user).is_some()
    }) || panel.navigation_items.iter().any(has_badge)
}

/// What keeps the panel's navigation from showing as set: a shell whose parts leave each other no
/// room, and an item that names a resource or a page that the panel doesn't register, or one that
/// another item names, or a parent that isn't an item of the panel in the item's group, or that is
/// itself under another (see [`Panel::navigation_item`]).
pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = panel.shell.problems();
    let items = &panel.navigation_items;
    for (index, item) in items.iter().enumerate() {
        if let Some(registered) = item.registered() {
            if find(panel, registered.id).is_none() {
                problems.push(format!(
                    "a navigation item names `{}`, which the panel doesn't register: add it with `resource` or `page`",
                    registered.name
                ));
            }
            if items[..index]
                .iter()
                .any(|other| other.registered() == Some(registered))
            {
                problems.push(format!("two navigation items name `{}`: keep one", registered.name));
            }
        }
        let Some(parent) = item.parent else {
            continue;
        };
        let name = item
            .registered()
            .map_or_else(|| item.label.to_string(), |registered| registered.name.to_owned());
        if item.registered().is_some_and(|registered| registered.id == parent.id) {
            problems.push(format!("the navigation item `{name}` is its own parent"));
            continue;
        }
        let Some(found) = find(panel, parent.id) else {
            problems.push(format!(
                "the parent of the navigation item `{name}`, `{}`, isn't a resource or a page that the panel registers",
                parent.name
            ));
            continue;
        };
        let parent_item = own_item(panel, parent.id);
        if group_of(panel, Some(item)) != group_of(panel, parent_item).or_else(|| found_group(&found)) {
            problems.push(format!(
                "the navigation item `{name}` is in another group than its parent `{}`: put it in its parent's group",
                parent.name
            ));
        }
        if parent_item.is_some_and(|parent| parent.parent.is_some()) {
            problems.push(format!(
                "the parent of the navigation item `{name}`, `{}`, is itself under another item: the navigation \
                 nests one level",
                parent.name
            ));
        }
    }
    problems
}

/// The group of `item`, its own or else that of the resource or the page that it stands for.
fn group_of<U: 'static>(panel: &AnyPanel<U>, item: Option<&NavigationItem<U>>) -> Option<String> {
    let item = item?;
    item.group.clone().or_else(|| {
        let registered = item.registered()?;
        found_group(&find(panel, registered.id)?)
    })
}

/// The group that a resource or a page puts its own item in.
fn found_group<U: 'static>(found: &Found<'_, U>) -> Option<String> {
    match found {
        Found::Resource(resource) => resource.navigation_group(),
        Found::Page(page) => page.navigation()?.group.map(HasLabel::label),
    }
}

fn resource_url<U: PanelUser>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> String {
    format!("{}/{}", panel.base_path(), resource.slug())
}

fn page_url<U: PanelUser>(panel: &AnyPanel<U>, page: &dyn AnyPage<U>) -> String {
    format!("{}/{}", panel.base_path(), page.slug())
}

/// The request's tenant as `user` sees it, heading the tenant menu: its name, avatar, label and home,
/// and unless the panel is `without_tenant_menu`, the menu's items that `user` may see, the link to
/// the tenant's billing when the panel has a billing provider, and the links to the tenant's profile
/// and to the page that registers a tenant when its policy lets `user` open it. None outside a
/// tenant.
pub(crate) async fn tenant<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
) -> laravel::Result<Option<schema::PanelTenant>> {
    let Some(current) = crate::tenancy::current().filter(|_| !panel.is_outside_tenant()) else {
        return Ok(None);
    };
    let menu = match panel.tenancy.has_menu {
        true => Some(tenant_menu(panel, user).await?),
        false => None,
    };
    Ok(Some(schema::PanelTenant {
        name: current.name,
        avatar_url: current.avatar_url,
        label: current.label,
        url: panel.url(""),
        menu,
    }))
}

/// The tenant menu as `user` sees it, under the request's tenant.
async fn tenant_menu<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<schema::TenantMenu> {
    let mut items = Vec::new();
    for item in &panel.tenancy.menu_items {
        items.extend(item.to_schema_for(user).await?);
    }
    // The page that registers a tenant answers outside any tenant, and the tenant's profile under it.
    let link = async |tenant_page: Option<crate::tenancy::TenantPage>, outside_tenant: bool| {
        let Some(tenant_page) = tenant_page else {
            return Ok(None);
        };
        let Some(page) = panel.pages.iter().find(|page| page.page_type() == tenant_page.page) else {
            return Ok(None);
        };
        if !page.can_access(user).await? {
            return Ok(None);
        }
        Ok::<_, laravel::Error>(Some(schema::MenuItem {
            label: tenant_page.label.to_owned(),
            url: Some(match outside_tenant {
                true => panel.root_url(&format!("/{}", page.slug())),
                false => panel.url(&format!("/{}", page.slug())),
            }),
            icon: tenant_page.icon,
            ..schema::MenuItem::default()
        }))
    };
    Ok(schema::TenantMenu {
        without_switcher: !panel.tenancy.has_switcher,
        items,
        profile: link(panel.tenancy.profile, false).await?,
        billing: panel.tenancy.billing_path().map(|path| schema::MenuItem {
            label: panel.trans("tenancy.menu.billing", &[]),
            url: Some(panel.url(&path)),
            icon: Some(Icon::CreditCard),
            ..schema::MenuItem::default()
        }),
        registration: link(panel.tenancy.registration, true).await?,
    })
}

/// The user's tenants other than the request's, as the tenant menu lists them once it opens, each
/// leading to `switch_path` under it: the page that the user is on, without its record.
pub(crate) async fn tenants<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    switch_path: &str,
) -> laravel::Result<Vec<schema::props::TenantItem>> {
    let Some(members) = panel.tenancy.members() else {
        return Ok(Vec::new());
    };
    let current = crate::tenancy::current().map(|current| current.segment);
    Ok(members
        .memberships(user, panel.tenancy.attribute())
        .await?
        .into_iter()
        .filter(|membership| current.as_ref() != Some(&membership.segment))
        .filter_map(|membership| {
            Some(schema::props::TenantItem {
                url: panel.tenant_url(&membership.segment, switch_path)?,
                name: membership.name,
                avatar_url: membership.avatar_url,
            })
        })
        .collect())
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
            target: None,
            parent: None,
            item: schema::NavigationItem {
                label: label.into(),
                sort,
                ..schema::NavigationItem::default()
            },
        }
    }

    struct Posts;
    struct Categories;
    struct Tags;

    /// The entry of the resource `T`, under the resource `P` when given.
    fn typed<T: 'static>(group: Option<Desk>, label: &str, parent: Option<TypeId>) -> Entry {
        Entry {
            target: Some(TypeId::of::<T>()),
            parent,
            ..entry(group, label, None)
        }
    }

    #[test]
    fn a_child_follows_under_its_parent_in_its_group() {
        let posts = Some(TypeId::of::<Posts>());
        let entries = vec![
            typed::<Categories>(Some(Desk::Blog), "Categories", posts),
            typed::<Posts>(Some(Desk::Blog), "Posts", None),
            typed::<Tags>(Some(Desk::Blog), "Tags", posts),
            entry(Some(Desk::Blog), "Comments", None),
        ];
        let groups = group(&[], entries);
        assert_eq!(labels(&groups), [(Some("Blog"), vec!["Posts", "Comments"])]);
        let children: Vec<_> = groups[0].items[0]
            .children
            .iter()
            .map(|item| item.label.as_str())
            .collect();
        assert_eq!(children, ["Categories", "Tags"], "the children keep their order");
    }

    #[test]
    fn a_child_whose_parent_the_user_does_not_see_in_its_group_stays_in_its_place() {
        let posts = Some(TypeId::of::<Posts>());
        let hidden_parent = vec![typed::<Categories>(Some(Desk::Blog), "Categories", posts)];
        assert_eq!(labels(&group(&[], hidden_parent)), [(Some("Blog"), vec!["Categories"])]);
        let elsewhere = vec![
            typed::<Posts>(Some(Desk::Blog), "Posts", None),
            typed::<Categories>(Some(Desk::Shop), "Categories", posts),
        ];
        let groups = group(&[], elsewhere);
        assert_eq!(
            labels(&groups),
            [(Some("Blog"), vec!["Posts"]), (Some("Shop"), vec!["Categories"])]
        );
        assert!(groups[0].items[0].children.is_empty());
    }

    #[test]
    fn the_user_menu_and_the_bell_follow_the_navigation_and_the_topbar() {
        let configured = Shell::default();
        assert_eq!(configured.user_menu_position(), UserMenuPosition::Topbar);
        let footed = Shell {
            user_menu_position: UserMenuPosition::Sidebar,
            ..Shell::default()
        };
        assert_eq!(footed.user_menu_position(), UserMenuPosition::Sidebar);
        assert_eq!(
            configured.bell_position(DatabaseNotificationsPosition::Topbar),
            DatabaseNotificationsPosition::Topbar
        );
        let top = Shell {
            top_navigation: true,
            ..Shell::default()
        };
        assert_eq!(top.user_menu_position(), UserMenuPosition::Topbar);
        let bare = Shell {
            without_navigation: true,
            ..Shell::default()
        };
        assert_eq!(
            bare.bell_position(DatabaseNotificationsPosition::Sidebar),
            DatabaseNotificationsPosition::Topbar
        );
        let without_topbar = Shell {
            without_topbar: true,
            user_menu_position: UserMenuPosition::Topbar,
            ..Shell::default()
        };
        assert_eq!(without_topbar.user_menu_position(), UserMenuPosition::Sidebar);
        assert_eq!(
            without_topbar.bell_position(DatabaseNotificationsPosition::Topbar),
            DatabaseNotificationsPosition::Sidebar
        );
    }

    #[test]
    fn a_shell_whose_parts_leave_each_other_no_room_is_a_problem() {
        assert!(Shell::default().problems().is_empty());
        let shell = |top_navigation, without_navigation, without_topbar| Shell {
            top_navigation,
            without_navigation,
            without_topbar,
            ..Shell::default()
        };
        assert_eq!(shell(true, false, true).problems().len(), 1);
        assert_eq!(shell(true, true, false).problems().len(), 1);
        assert_eq!(shell(false, true, true).problems().len(), 1);
        assert!(shell(false, false, true).problems().is_empty());
    }

    #[derive(Clone, serde::Serialize)]
    struct User;

    impl laravel::auth::Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[test]
    fn an_item_under_a_parent_that_the_panel_does_not_register_is_a_problem() {
        let panel = Panel::new(crate::any_user::<User>)
            .navigation_item(NavigationItem::new("Reports").url("/reports").parent_item::<Posts>());
        let problems = problems(&panel);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("`Posts`, isn't a resource or a page that the panel registers"));
    }

    #[test]
    fn a_builder_group_added_twice_keeps_its_first_settings_and_both_items() {
        let builder = NavigationBuilder::<User>::new()
            .group(
                NavigationGroup::new(Desk::Blog).icon(Icon::Newspaper),
                [NavigationItem::new("Posts").url("/admin/posts")],
            )
            .items([NavigationItem::new("Home").url("/").group(Desk::Shop)])
            .group(
                NavigationGroup::new(Desk::Blog),
                [NavigationItem::new("Tags").url("/admin/tags")],
            );
        assert_eq!(builder.groups.len(), 1);
        assert_eq!(builder.groups[0].icon, Some(Icon::Newspaper));
        let groups: Vec<_> = builder.items.iter().map(|(group, _)| group.as_deref()).collect();
        assert_eq!(groups, [Some("Blog"), None, Some("Blog")]);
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
    fn the_sidebar_opens_over_the_page_below_the_renderers_breakpoint_unless_set() {
        assert_eq!(Sidebar::new().to_schema(false).breakpoint, None);
        assert_eq!(
            Sidebar::new().breakpoint(ScreenSize::Md).to_schema(false).breakpoint,
            Some(ScreenSize::Md)
        );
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
