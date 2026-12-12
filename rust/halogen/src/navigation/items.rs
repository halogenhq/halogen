//! The panel's own navigation items, with their URLs, parents and badges.

use std::any::TypeId;
use std::borrow::Cow;
use std::fmt::Display;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Ability;

use super::build::{ACTIVITY_PATH, Found, find, page_url, resource_url};
use crate::boot::short_name;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::page::PanelPage;
use crate::panel::AnyPanel;
use crate::resource::{BoxAbility, BoxFuture};
use crate::schema::{self, Color, Icon};
use crate::{Cluster, HasLabel, Resource};

/// A URL for a user, such as a [`NavigationItem`]'s or the panel's home.
pub(crate) type BoxUrl<U> = Arc<dyn Fn(&U) -> laravel::Result<String> + Send + Sync>;

/// A resource, a page or a cluster by its type, which a [`NavigationItem`] stands for or nests under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Registered {
    pub(super) id: TypeId,
    pub(super) name: &'static str,
    /// Whether it is a cluster, which the panel registers through its members.
    pub(super) is_cluster: bool,
}

impl Registered {
    fn of<T: ?Sized + 'static>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            name: short_name::<T>(),
            is_cluster: false,
        }
    }
}

/// The resource or the page whose item another item nests under, with its type erased, as a resource
/// names it with `#[halogen::resource(navigation_parent_item = PostResource)]` and a page with its
/// `NAVIGATION_PARENT_ITEM`:
///
/// ```ignore
/// const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = Some(NavigationParent::of::<PostResource>());
/// ```
#[derive(Clone, Copy)]
pub struct NavigationParent {
    type_id: fn() -> TypeId,
    name: fn() -> &'static str,
}

impl NavigationParent {
    /// The item of `T`, a resource or a page that the panel registers.
    pub const fn of<T: Send + Sync + 'static>() -> Self {
        Self {
            type_id: TypeId::of::<T>,
            name: short_name::<T>,
        }
    }

    /// The parent as the navigation finds it among the panel's resources and pages.
    pub(super) fn registered(self) -> Registered {
        Registered {
            id: (self.type_id)(),
            name: (self.name)(),
            is_cluster: false,
        }
    }
}

impl std::fmt::Debug for NavigationParent {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("NavigationParent").field(&(self.name)()).finish()
    }
}

/// Where a [`NavigationItem`] leads.
pub(super) enum Target<U> {
    None,
    Url(Cow<'static, str>),
    Callback(BoxUrl<U>),
    /// The list of a resource, or a page, that the panel registers.
    Registered(Registered),
    /// The panel's Activity page.
    Activity,
}

impl<U> Clone for Target<U> {
    fn clone(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Url(url) => Self::Url(url.clone()),
            Self::Callback(url) => Self::Callback(Arc::clone(url)),
            Self::Registered(registered) => Self::Registered(*registered),
            Self::Activity => Self::Activity,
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
///             .url_with(|_user| PostResource::url(ResourcePage::Create))
///             .icon(Icon::SquarePen)
///             .group(Desk::Newsroom)
///             .visible_for(PostPolicy::create),
///     )
///     .navigation_item(NavigationItem::resource::<CategoryResource>().parent_item::<PostResource>())
///     .navigation_item(
///         NavigationItem::new("Reports")
///             .url("https://reports.example.com")
///             .open_url_in_new_tab()
///             .visible_for(AdminPolicy::view_reports),
///     )
/// ```
pub struct NavigationItem<U> {
    pub(super) label: Label,
    pub(super) target: Target<U>,
    pub(super) icon: Option<Icon>,
    pub(super) active_icon: Option<Icon>,
    pub(super) group: Option<String>,
    pub(super) parent: Option<Registered>,
    pub(super) sort: Option<i32>,
    pub(super) visible: Option<BoxAbility<U>>,
    pub(super) new_tab: bool,
    pub(super) badge: Option<BoxBadge<U>>,
}

impl<U> std::fmt::Debug for NavigationItem<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NavigationItem")
            .field("group", &self.group)
            .field("new_tab", &self.new_tab)
            .finish_non_exhaustive()
    }
}

impl<U: PanelUser> NavigationItem<U> {
    /// An item that the panel needs a [`url`](Self::url) or [`url_with`](Self::url_with) for, with
    /// `label`: words, or a key of a [`Catalog`](crate::i18n::Catalog), which resolves in the
    /// request's locale.
    pub fn new(label: impl Into<Label>) -> Self {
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
    ///
    /// [`Panel::resource`]: crate::Panel::resource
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

    /// The item of the cluster `C`, which leads to the first of its members that the user may open,
    /// as Filament places a cluster with `...Settings::getNavigationItems()`: with the cluster's
    /// navigation label, icon, group and sort unless the item sets its own, shown to the users who
    /// may open one of its members, and active on each of their pages. It is how
    /// [`Panel::navigation_with`](crate::Panel::navigation_with) places a cluster, and how the cluster's
    /// item gets a badge of its own:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).navigation_item(
    ///     NavigationItem::cluster::<WebsiteCluster>().badge_with(|user: User| async move {
    ///         let broken = Redirect::query().filter(Redirect::is_broken.eq(true)).count().await?;
    ///         Ok((broken > 0).then(|| Badge::new(broken).color(Color::Danger).tooltip("Broken redirects")))
    ///     }),
    /// )
    /// ```
    ///
    /// The panel registers the cluster when one of its resources or pages joins it.
    pub fn cluster<C: Cluster>() -> Self {
        Self {
            target: Target::Registered(Registered {
                is_cluster: true,
                ..Registered::of::<C>()
            }),
            ..Self::new("")
        }
    }

    /// The item of the panel's Activity page, which [`Panel::activity_log_page`] opens: with the
    /// page's label and icon unless the item sets its own, in the item's group and at its sort, and
    /// shown only to the users whom the page's ability allows. Without one, the page's item follows
    /// the panel's other items, in the group without a label.
    ///
    /// [`Panel::activity_log_page`]: crate::Panel::activity_log_page
    pub fn activity() -> Self {
        Self {
            target: Target::Activity,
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
    pub fn url_with<F>(mut self, url: F) -> Self
    where
        F: Fn(&U) -> laravel::Result<String> + Send + Sync + 'static,
    {
        self.target = Target::Callback(Arc::new(url));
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
    /// `activeNavigationIcon`, such as a filled shape of the same picture: in place of the one that
    /// its resource or page declares with `navigation_active_icon`.
    pub fn active_icon(mut self, icon: Icon) -> Self {
        self.active_icon = Some(icon);
        self
    }

    /// The [`NavigationGroup`] that the item is in. Without one, the item is in the first group,
    /// which has no label, or in its resource's or page's group.
    ///
    /// [`NavigationGroup`]: super::NavigationGroup
    pub fn group(mut self, group: impl HasLabel) -> Self {
        self.group = Some(group.label());
        self
    }

    /// Nests the item under the item of `T`, a resource or a page that the panel registers, as
    /// Filament's `navigationParentItem`, in place of the parent that its resource or page declares
    /// with `navigation_parent_item`: the navigation shows it below its parent, as one of the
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
    pub fn visible_for<F, M>(mut self, ability: F) -> Self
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
    /// NavigationItem::new("Inbox").url("/inbox").badge_with(|user: User| async move {
    ///     let unread = Message::query().filter(Message::user_id.eq(user.id)).count().await?;
    ///     Ok((unread > 0).then(|| Badge::new(unread).tooltip("Unread messages")))
    /// })
    /// ```
    pub fn badge_with<F, Fut>(mut self, badge: F) -> Self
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
    pub(super) fn url_for(&self, panel: &AnyPanel<U>, user: Option<&U>) -> laravel::Result<String> {
        match &self.target {
            Target::None => Ok(String::new()),
            Target::Url(url) => Ok(url.to_string()),
            Target::Callback(url) => user.map_or_else(|| Ok(String::new()), |user| url(user)),
            Target::Registered(registered) => Ok(match find(panel, registered.id) {
                Some(Found::Resource(resource)) => resource_url(panel, resource),
                Some(Found::Page(page)) => page_url(panel, page),
                None => String::new(),
            }),
            Target::Activity => Ok(panel.url(ACTIVITY_PATH)),
        }
    }
}

impl<U> NavigationItem<U> {
    /// The resource or the page that the item stands for, if it does.
    pub(super) fn registered(&self) -> Option<Registered> {
        match self.target {
            Target::Registered(registered) => Some(registered),
            _ => None,
        }
    }

    /// Whether the item leads to the panel's Activity page.
    pub(super) fn is_activity(&self) -> bool {
        matches!(self.target, Target::Activity)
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
/// `navigation_badge` function returns, or an item's [`badge_with`](NavigationItem::badge_with), or on the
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
pub struct Badge(pub(super) schema::NavigationBadge);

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
    /// technology reads with the item: words, or a key of a [`Catalog`](crate::i18n::Catalog) in the
    /// request's locale.
    pub fn tooltip(mut self, tooltip: impl Into<Label>) -> Self {
        self.0.tooltip = Some(tooltip.into().text());
        self
    }
}
