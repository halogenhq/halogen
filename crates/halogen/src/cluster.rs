//! Clusters: resources and pages that share one item of the navigation, a URL prefix, a breadcrumb
//! and a sub-navigation of their own.

use std::any::{Any, TypeId};
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::prelude::*;

use crate::PanelId;
use crate::form::FileRules;
use crate::http::PanelUser;
use crate::navigation::Badge;
use crate::page::{AnyPage, Navigation};
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;
use crate::schema::{self, Icon};
use crate::{HasLabel, Panel};

/// Resources and pages that the navigation shows as one item, as Filament's clusters: the item leads
/// to the first of them that the user may open, each one's pages live under the cluster's path, as
/// `/admin/website/redirects`, start their breadcrumbs with the cluster's, and show the cluster's
/// sub-navigation, an item for each of them that the user may open.
///
/// `#[halogen::cluster]` implements it for a unit struct, which a resource joins with
/// `#[halogen::resource(cluster = WebsiteCluster)]` and a page with
/// `#[halogen::page(cluster = WebsiteCluster)]`:
///
/// ```ignore
/// #[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
/// pub struct WebsiteCluster;
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a cluster",
    label = "no `impl halogen::Cluster` for this type",
    note = "add `#[halogen::cluster]` to a unit struct, as in `#[halogen::cluster] pub struct WebsiteCluster;`"
)]
pub trait Cluster: Send + Sync + 'static {
    /// The cluster's path segment under the panel, which its resources' and pages' paths start with,
    /// such as `website`.
    const SLUG: &'static str;

    /// The cluster's name, such as "Website".
    const TITLE: &'static str;

    /// The label of its navigation item, its title unless set.
    const NAVIGATION_LABEL: &'static str = Self::TITLE;

    /// The icon of its navigation item, if any.
    const NAVIGATION_ICON: Option<Icon> = None;

    /// The [`NavigationGroup`](crate::NavigationGroup) of its item, such as `Some(&Desk::Administration)`.
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = None;

    /// Its item's place in its group, lowest first.
    const NAVIGATION_SORT: Option<i32> = None;

    /// The breadcrumb that the pages of its resources and pages start with, its title unless set.
    const BREADCRUMB: &'static str = Self::TITLE;
}

/// The cluster that a resource or a page joins, with its type erased, which
/// [`ResourceIdentity::cluster`](crate::ResourceIdentity::cluster) and
/// [`PanelPage::CLUSTER`](crate::PanelPage::CLUSTER) give.
#[derive(Clone, Copy)]
pub struct ClusterInfo {
    type_id: fn() -> TypeId,
    name: fn() -> &'static str,
    pub(crate) slug: &'static str,
    pub(crate) navigation_label: &'static str,
    pub(crate) navigation_icon: Option<Icon>,
    pub(crate) navigation_group: Option<&'static (dyn HasLabel + Sync)>,
    pub(crate) navigation_sort: Option<i32>,
    pub(crate) breadcrumb: &'static str,
}

impl ClusterInfo {
    /// The cluster `C`.
    pub const fn of<C: Cluster>() -> Self {
        Self {
            type_id: TypeId::of::<C>,
            name: std::any::type_name::<C>,
            slug: C::SLUG,
            navigation_label: C::NAVIGATION_LABEL,
            navigation_icon: C::NAVIGATION_ICON,
            navigation_group: C::NAVIGATION_GROUP,
            navigation_sort: C::NAVIGATION_SORT,
            breadcrumb: C::BREADCRUMB,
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

    /// The breadcrumb that the pages of its members start with, which leads to the cluster's first
    /// member that the user may open.
    pub(crate) fn breadcrumb<U: PanelUser>(&self, panel: &AnyPanel<U>) -> schema::Breadcrumb {
        schema::Breadcrumb {
            title: self.breadcrumb.to_owned(),
            url: Some(panel.url(&format!("/{}", self.slug))),
        }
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
            label: self.info.navigation_label,
            icon: self.info.navigation_icon,
            group: self.info.navigation_group,
            sort: self.info.navigation_sort,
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
    let resources = panel
        .resources
        .iter()
        .filter(|resource| {
            resource
                .identity()
                .cluster()
                .is_some_and(|cluster| cluster.slug == slug)
        })
        .map(|resource| Member::Resource(&**resource));
    let pages = panel
        .pages
        .iter()
        .filter(|page| page.cluster().is_some_and(|cluster| cluster.slug == slug))
        .map(|page| Member::Page(&**page));
    let mut items = Vec::new();
    for member in resources.chain(pages) {
        let item = match member {
            Member::Resource(resource) => {
                if !resource.navigation().should_register_navigation()
                    || !resource.authorization().can_view_any(Some(user)).await?
                {
                    continue;
                }
                let path = resource.identity().slug();
                (
                    resource.navigation().navigation_sort(),
                    schema::SubNavigationItem {
                        label: resource.navigation().navigation_label().to_owned(),
                        icon: resource.navigation().navigation_icon(),
                        url: panel.url(&format!("/{path}")),
                        is_active: active == Some(path),
                    },
                )
            }
            Member::Page(page) => {
                let Some(navigation) = page.navigation() else { continue };
                if !page.can_access(user).await? {
                    continue;
                }
                let path = page.slug();
                (
                    navigation.sort,
                    schema::SubNavigationItem {
                        label: navigation.label.to_owned(),
                        icon: navigation.icon,
                        url: panel.url(&format!("/{path}")),
                        is_active: active == Some(path),
                    },
                )
            }
        };
        items.push(item);
    }
    items.sort_by_key(|(sort, _)| (sort.is_none(), *sort));
    Ok(items.into_iter().map(|(_, item)| item).collect())
}

/// The cluster's sub-navigation on a page of its member at `path`, as [`sub_navigation`] gives it,
/// or none for a page outside a cluster.
pub(crate) async fn member_sub_navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    cluster: Option<ClusterInfo>,
    path: &str,
) -> laravel::Result<Vec<schema::SubNavigationItem>> {
    match cluster {
        Some(cluster) => sub_navigation(panel, user, cluster.slug, Some(path)).await,
        None => Ok(Vec::new()),
    }
}

/// What keeps the panel's clusters from booting: two cluster types at one slug, a resource of a
/// cluster whose path isn't under the cluster's, a nested resource in a cluster, whose pages live
/// under its parent record, and an empty label.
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
                if cluster.navigation_label.trim().is_empty() || cluster.breadcrumb.trim().is_empty() {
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
        const TITLE: &'static str = "Website";
        const BREADCRUMB: &'static str = "Site";
    }

    #[test]
    fn a_cluster_lends_its_members_its_path_and_its_name() {
        let cluster = ClusterInfo::of::<WebsiteCluster>();
        assert_eq!(cluster.path("redirects"), "website/redirects");
        assert_eq!(cluster.name(), "WebsiteCluster");
        assert_eq!(cluster.navigation_label, "Website");
        assert_eq!(cluster.breadcrumb, "Site");
        assert_eq!(cluster.type_id(), TypeId::of::<WebsiteCluster>());
    }
}
