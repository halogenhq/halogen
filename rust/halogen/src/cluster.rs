//! Clusters: resources and pages that share one item of the navigation, a URL prefix, a breadcrumb
//! and a sub-navigation of their own.

use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::inertia::{self, Props};
use laravel::prelude::*;

use crate::Panel;
use crate::PanelId;
use crate::form::FileRules;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::navigation::Badge;
use crate::page::{AnyPage, Navigation};
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;
use crate::schema::{self, Icon};

/// Resources and pages that the navigation shows as one item, as Filament's clusters: the item leads
/// to the first of them that the user may open, each one's pages live under the cluster's path, as
/// `/admin/website/redirects`, start their breadcrumbs with the cluster's, and show the cluster's
/// sub-navigation, an item for each of them that the user may open.
///
/// `#[derive(halogen::Cluster)]` implements it for a unit struct, with its `#[cluster(..)]`, which a
/// resource joins with `#[halogen::resource(cluster = WebsiteCluster)]`, a schema page with
/// `#[halogen::page(cluster = WebsiteCluster)]`, and a custom page or a dashboard with its
/// [`PanelPage::CLUSTER`](crate::PanelPage::CLUSTER):
///
/// ```ignore
/// #[derive(halogen::Cluster)]
/// #[cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
/// pub struct WebsiteCluster;
/// ```
///
/// Its title and its navigation item's settings have the names and types of a page's.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a cluster",
    label = "no `impl halogen::Cluster` for this type",
    note = "derive it on a unit struct, as in `#[derive(halogen::Cluster)] pub struct WebsiteCluster;`"
)]
pub trait Cluster: Send + Sync + 'static {
    /// The cluster's path segment under the panel, which its resources' and pages' paths start with,
    /// such as `website`.
    const SLUG: &'static str;

    /// The cluster's name, such as "Website": words, or a key of a
    /// [`Catalog`](crate::i18n::Catalog), which resolves in the request's locale.
    fn title() -> Label;

    /// The label of its navigation item, its title unless set.
    fn navigation_label() -> Label {
        Self::title()
    }

    /// The breadcrumb that the pages of its resources and pages start with, its title unless set.
    fn breadcrumb() -> Label {
        Self::title()
    }

    /// The icon of its navigation item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as
    /// `Some(Desk::Administration.into())`, matched by its key.
    fn navigation_group() -> Option<Label> {
        None
    }

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;
}

/// The cluster that a resource or a page joins, with its type erased, which
/// [`ResourceIdentity::cluster`](crate::ResourceIdentity::cluster) and
/// [`PanelPage::CLUSTER`](crate::PanelPage::CLUSTER) give.
#[derive(Clone, Copy)]
pub struct ClusterInfo {
    type_id: fn() -> TypeId,
    name: fn() -> &'static str,
    pub(crate) slug: &'static str,
    navigation_label: fn() -> Label,
    breadcrumb: fn() -> Label,
    pub(crate) navigation_icon: Option<Icon>,
    navigation_group: fn() -> Option<Label>,
    pub(crate) navigation_sort: Option<i32>,
}

impl ClusterInfo {
    /// The cluster `C`.
    pub const fn of<C: Cluster>() -> Self {
        Self {
            type_id: TypeId::of::<C>,
            name: std::any::type_name::<C>,
            slug: C::SLUG,
            navigation_label: C::navigation_label,
            breadcrumb: C::breadcrumb,
            navigation_icon: C::NAVIGATION_ICON,
            navigation_group: C::navigation_group,
            navigation_sort: C::NAVIGATION_SORT,
        }
    }

    /// The `TypeId` of the cluster's type.
    pub(crate) fn type_id(&self) -> TypeId {
        (self.type_id)()
    }

    /// The cluster's type's name, which the boot's problems name it by.
    pub(crate) fn name(&self) -> &'static str {
        let name = (self.name)();
        name.rsplit("::").next().unwrap_or(name)
    }

    /// The path of a member at `slug` under the panel: `{cluster}/{slug}`.
    pub(crate) fn path(&self, slug: &str) -> String {
        format!("{}/{slug}", self.slug)
    }

    /// The label of its navigation item, in the request's locale.
    pub(crate) fn navigation_label(&self) -> Label {
        (self.navigation_label)()
    }

    /// The breadcrumb that the pages of its members start with, which leads to the cluster's first
    /// member that the user may open.
    pub(crate) fn breadcrumb<U: PanelUser>(&self, panel: &AnyPanel<U>) -> schema::Breadcrumb {
        schema::Breadcrumb {
            title: (self.breadcrumb)().text(),
            url: Some(panel.url(&format!("/{}", self.slug))),
        }
    }

    /// The breadcrumbs of its member page titled `title`: the cluster's, then the page's own.
    pub(crate) fn breadcrumbs<U: PanelUser>(&self, panel: &AnyPanel<U>, title: &str) -> Vec<schema::Breadcrumb> {
        vec![
            self.breadcrumb(panel),
            schema::Breadcrumb {
                title: title.to_owned(),
                url: None,
            },
        ]
    }
}

impl std::fmt::Debug for ClusterInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClusterInfo")
            .field("slug", &self.slug)
            .finish_non_exhaustive()
    }
}

/// The key under which the request's context holds the cluster whose prefix its route has.
const CURRENT: &str = "halogen.cluster";

/// Keeps in the request's context that its route is under the prefix of the cluster at `slug`, so
/// that the resource routes under the prefix find the cluster's resources (see [`current`]).
pub(crate) struct InCluster(pub &'static str);

impl laravel::http::Middleware for InCluster {
    async fn handle(&self, request: Request, next: laravel::http::Next) -> laravel::Result<Response> {
        laravel::context::add_hidden(CURRENT, self.0);
        Ok(next.run(request).await)
    }
}

/// The slug of the cluster whose prefix the current request's route has, if any.
pub(crate) fn current() -> Option<String> {
    laravel::context::Context::current().and_then(|_| laravel::context::get_hidden::<String>(CURRENT))
}

/// The cluster's own page, at its path, which leads to the first of its members that the user may
/// open, and which stands for the cluster among the panel's pages: its slug keeps others away from
/// the cluster's path.
pub(crate) struct RegisteredCluster<U> {
    pub(crate) info: ClusterInfo,
    /// Adds its route, as the panel's handler that it was registered with.
    routes: fn(&mut Router, &str),
    user: PhantomData<fn() -> U>,
}

impl<U: PanelUser> RegisteredCluster<U> {
    /// The cluster's page in the panel `I`.
    pub(crate) fn new<I: PanelId>(info: ClusterInfo) -> Self {
        Self {
            info,
            routes: |route, slug| {
                route.get(&format!("/{slug}"), show::<U, I>);
            },
            user: PhantomData,
        }
    }
}

impl<U: PanelUser> AnyPage<U> for RegisteredCluster<U> {
    fn page_type(&self) -> TypeId {
        self.info.type_id()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &str {
        self.info.slug
    }

    fn navigation(&self) -> Option<Navigation> {
        Some(Navigation {
            label: self.info.navigation_label(),
            icon: self.info.navigation_icon,
            group: (self.info.navigation_group)(),
            sort: self.info.navigation_sort,
            parent: None,
            active_icon: None,
        })
    }

    fn navigation_badge<'a>(&'a self, _user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>> {
        None
    }

    fn can_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let panel = crate::panel::current::<U>().await?;
            Ok(!sub_navigation(&panel, user, self.info.slug, None).await?.is_empty())
        })
    }

    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        Box::pin(async move {
            Ok(match self.can_access(user).await? {
                true => Access::allow(),
                false => Access::deny(""),
            })
        })
    }

    fn header_actions(&self) -> &dyn Any {
        &()
    }

    fn upload_rules<'a>(&'a self, _user: &'a U, _action: Option<&'a str>, _path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(async { Err(laravel::abort(404)) })
    }

    fn as_cluster(&self) -> Option<ClusterInfo> {
        Some(self.info)
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(route, self.info.slug);
    }
}

/// The cluster's own page, `GET {panel}/{cluster}`: the first of the cluster's members that the user
/// may open, or a `403` when they may open none.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Redirect> {
    let path = request.uri().path();
    let base = panel.base_path();
    let slug = path.strip_prefix(&*base).unwrap_or(path).trim_matches('/');
    let items = sub_navigation(&panel, &user, slug, None).await?;
    let first = items.into_iter().next().ok_or_else(|| laravel::abort(403))?;
    Ok(Redirect::to(first.url))
}

/// A member of a cluster: one of the panel's resources or pages that joins it.
enum Member<'a, U> {
    Resource(&'a dyn crate::Resource<U>),
    Page(&'a dyn AnyPage<U>),
}

impl<'a, U: PanelUser> Member<'a, U> {
    /// The members of the cluster at `slug`, in the panel's order, resources before pages.
    fn of(panel: &'a AnyPanel<U>, slug: &'a str) -> impl Iterator<Item = Self> + 'a {
        let resources = panel
            .resources
            .iter()
            .filter(move |resource| {
                resource
                    .identity()
                    .cluster()
                    .is_some_and(|cluster| cluster.slug == slug)
            })
            .map(|resource| Self::Resource(&**resource));
        let pages = panel
            .pages
            .iter()
            .filter(move |page| page.cluster().is_some_and(|cluster| cluster.slug == slug))
            .map(|page| Self::Page(&**page));
        resources.chain(pages)
    }

    /// The member's item of the sub-navigation for `user`, with its sort: none when it has no
    /// navigation item, or when `user` may neither list the resource nor open the page. The item is
    /// the current page when the member's path is `active`.
    async fn item(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
        active: Option<&str>,
    ) -> laravel::Result<Option<(Option<i32>, schema::SubNavigationItem)>> {
        Ok(match self {
            Self::Resource(resource) => {
                if !resource.navigation().should_register_navigation()
                    || !resource.authorization().can_view_any(Some(user)).await?
                {
                    return Ok(None);
                }
                let path = resource.identity().slug();
                Some((
                    resource.navigation().navigation_sort(),
                    schema::SubNavigationItem {
                        label: resource.navigation().navigation_label(),
                        icon: resource.navigation().navigation_icon(),
                        url: panel.url(&format!("/{path}")),
                        is_active: active == Some(path),
                    },
                ))
            }
            Self::Page(page) => {
                let Some(navigation) = page.navigation() else {
                    return Ok(None);
                };
                if !page.can_access(user).await? {
                    return Ok(None);
                }
                let path = page.slug();
                Some((
                    navigation.sort,
                    schema::SubNavigationItem {
                        label: navigation.label.text(),
                        icon: navigation.icon,
                        url: panel.url(&format!("/{path}")),
                        is_active: active == Some(path),
                    },
                ))
            }
        })
    }

    /// The badge of the member's navigation item for `user`, when it has a `navigation_badge`.
    fn badge<'b>(&'b self, user: &'b U) -> Option<BoxFuture<'b, Option<Badge>>> {
        match self {
            Self::Resource(resource) if resource.navigation().should_register_navigation() => {
                resource.navigation().navigation_badge(user)
            }
            Self::Resource(_) => None,
            Self::Page(page) => page.navigation().and_then(|_| page.navigation_badge(user)),
        }
    }
}

/// The items of the sub-navigation of the cluster at `slug` that `user` may open: an item for each
/// resource that they may list and each page that they may open, of those that have a navigation
/// item, the lowest sort first, then in the panel's order, resources before pages. The item of the
/// member whose path is `active` is the current page.
pub(crate) async fn sub_navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
    active: Option<&str>,
) -> laravel::Result<Vec<schema::SubNavigationItem>> {
    let mut items = Vec::new();
    for member in Member::of(panel, slug) {
        items.extend(member.item(panel, user, active).await?);
    }
    items.sort_by_key(|(sort, _)| (sort.is_none(), *sort));
    Ok(items.into_iter().map(|(_, item)| item).collect())
}

/// The badges of the items of the sub-navigation of the cluster at `slug` that `user` may open, by
/// the items' URLs: each member's `navigation_badge`, as the panel's navigation would show it.
pub(crate) async fn sub_navigation_badges<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
) -> laravel::Result<BTreeMap<String, schema::NavigationBadge>> {
    let mut badges = BTreeMap::new();
    for member in Member::of(panel, slug) {
        let Some(badge) = member.badge(user) else {
            continue;
        };
        if let Some((_, item)) = member.item(panel, user, None).await?
            && let Some(badge) = badge.await?
        {
            badges.insert(item.url, badge.into_schema());
        }
    }
    Ok(badges)
}

/// The cluster's props on the page of its member at `path`: its sub-navigation, and the badges of
/// its items as the deferred `subNavigationBadges` when one of its members has a badge for `user`,
/// which the page loads after it shows, so that counting doesn't hold up the visit. In a panel that
/// broadcasts, a write of the records of a member resource that `user` may list reloads them, as it
/// reloads the navigation's badges.
pub(crate) async fn member_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    cluster: ClusterInfo,
    path: &str,
) -> laravel::Result<Props> {
    let (items_panel, items_user, items_path) = (panel.clone(), user.clone(), path.to_owned());
    let mut props = Props::new().with(
        "subNavigation",
        inertia::lazy(async move || sub_navigation(&items_panel, &items_user, cluster.slug, Some(&items_path)).await),
    );
    if Member::of(panel, cluster.slug).any(|member| member.badge(user).is_some()) {
        let listeners = badge_listeners(panel, user, cluster.slug).await?;
        let (panel, user) = (panel.clone(), user.clone());
        let badges = inertia::defer(async move || sub_navigation_badges(&panel, &user, cluster.slug).await);
        props.insert(
            "subNavigationBadges",
            match listeners.is_empty() {
                true => badges,
                false => crate::broadcast::live(badges, &listeners),
            },
        );
    }
    Ok(props)
}

/// The listeners that reload the badges of the sub-navigation of the cluster at `slug` in a panel
/// that broadcasts: the channels of each member resource with a badge whose records `user` may list.
async fn badge_listeners<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
) -> laravel::Result<Vec<inertia::LiveListener>> {
    let mut listeners = Vec::new();
    if !crate::broadcast::is_connected(panel) {
        return Ok(listeners);
    }
    let tenant = crate::tenancy::current_segment();
    for member in Member::of(panel, slug) {
        if let Member::Resource(resource) = &member
            && member.badge(user).is_some()
            && resource.authorization().can_view_any(Some(user)).await?
        {
            listeners.extend(crate::broadcast::resource_listeners(
                &panel.channel_path(),
                tenant.as_deref(),
                *resource,
            )?);
        }
    }
    Ok(listeners)
}

/// The cluster's props on its member page at `path`, titled `title`: its breadcrumbs, the cluster's
/// then the page's, and the [`member_props`].
pub(crate) async fn page_props<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    cluster: ClusterInfo,
    path: &str,
    title: &str,
) -> laravel::Result<Props> {
    Ok(member_props(panel, user, cluster, path)
        .await?
        .with("breadcrumbs", cluster.breadcrumbs(panel, title)))
}

/// What keeps the panel's clusters from booting: two cluster types at one slug, a resource of a
/// cluster whose path isn't under the cluster's, a nested resource in a cluster, whose pages live
/// under its parent record, a member of a cluster with a navigation group, which the cluster's own
/// item has, and an empty label.
pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<ClusterInfo> = Vec::new();
    let clusters = panel
        .resources
        .iter()
        .filter_map(|resource| resource.identity().cluster())
        .chain(panel.pages.iter().filter_map(|page| page.cluster()));
    for cluster in clusters {
        match seen.iter().find(|other| other.slug == cluster.slug) {
            Some(other) if other.type_id() != cluster.type_id() => problems.push(format!(
                "the clusters `{}` and `{}` share the slug `{}`: give one another",
                other.name(),
                cluster.name(),
                cluster.slug
            )),
            Some(_) => {}
            None => {
                let blank = |label: fn() -> Label| label().text().trim().is_empty();
                if blank(cluster.navigation_label) || blank(cluster.breadcrumb) {
                    problems.push(format!(
                        "the cluster `{}` has an empty label: give it a title",
                        cluster.name()
                    ));
                }
                seen.push(cluster);
            }
        }
    }
    for resource in &panel.resources {
        let Some(cluster) = resource.identity().cluster() else {
            continue;
        };
        if let Some(group) = resource.navigation().navigation_group() {
            problems.push(format!(
                "the resource `{}` joins the cluster `{}` and the navigation group `{}`: a member of a \
                 cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give \
                 the group to the cluster instead",
                resource.identity().slug(),
                cluster.name(),
                group.text()
            ));
        }
        if resource.identity().parent_model().is_some() {
            problems.push(format!(
                "the resource `{}` is nested under a parent's records and joins the cluster `{}`: its pages \
                 live under its parent record, so let its parent join the cluster instead",
                resource.identity().slug(),
                cluster.name()
            ));
        } else if resource
            .identity()
            .slug()
            .split_once('/')
            .is_none_or(|(prefix, _)| prefix != cluster.slug)
        {
            problems.push(format!(
                "the resource `{}` joins the cluster `{}`, whose resources' slugs start with `{}/`",
                resource.identity().slug(),
                cluster.name(),
                cluster.slug
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    struct WebsiteCluster;

    impl Cluster for WebsiteCluster {
        const SLUG: &'static str = "website";

        fn title() -> Label {
            "Website".into()
        }

        fn breadcrumb() -> Label {
            "Site".into()
        }
    }

    #[test]
    fn a_cluster_lends_its_members_its_path_and_its_name() {
        let cluster = ClusterInfo::of::<WebsiteCluster>();
        assert_eq!(cluster.path("redirects"), "website/redirects");
        assert_eq!(cluster.name(), "WebsiteCluster");
        assert_eq!(cluster.navigation_label().text(), "Website");
        assert_eq!((cluster.breadcrumb)().text(), "Site");
        assert_eq!(cluster.type_id(), TypeId::of::<WebsiteCluster>());
    }
}
