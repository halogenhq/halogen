//! Tenancy, as Filament's: a panel whose users each belong to several tenants, such as the
//! publications that a magazine's staff write for, and switch between them. The panel's pages and
//! resources answer under `{panel}/{tenant}`, where the panel finds the tenant and checks that the
//! user belongs to it, and the request's code reads it back with [`key`].

use std::any::{TypeId, type_name};
use std::borrow::Cow;
use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::context::{self, Context};
use laravel::http::{MiddlewareGroup, Request};
use laravel::routing::RouteModel;
use laravel::url::RouteParam;
use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::http::PanelUser;
use crate::model_column::HasKey;
use crate::navigation::MenuItem;
use crate::page::Page;
use crate::resource::{BoxFuture, key_segment};
use crate::schema::Icon;

pub(crate) mod ownership;

pub use ownership::{OwnedBy, TenantOwnership, TenantType};

/// A tenant of a panel, such as a publication, which [`Panel::tenant`](crate::Panel::tenant) names:
/// a model with a `halogen::columns!` line, found by its route key or the
/// [`tenant_slug_attribute`](crate::Panel::tenant_slug_attribute), which the tenant menu shows by
/// its name, its avatar and its label, as Filament's `HasName`, `HasAvatar` and
/// `HasCurrentTenantLabel`.
///
/// ```ignore
/// impl halogen::Tenant for Publication {
///     fn name(&self) -> String {
///         self.name.clone()
///     }
///
///     fn avatar_url(&self) -> Option<String> {
///         self.logo.as_deref().map(|logo| laravel::url::asset(logo))
///     }
/// }
/// ```
pub trait Tenant:
    RouteModel + RouteParam + Serialize + HasKey<Key: Serialize + DeserializeOwned + Clone + Send + Sync>
{
    /// The tenant's name, such as "The Forge".
    fn name(&self) -> String;

    /// The URL of the tenant's avatar, such as its logo, or none for its initials.
    fn avatar_url(&self) -> Option<String> {
        None
    }

    /// The line above the current tenant's name in the tenant menu, such as "Current publication".
    fn current_tenant_label(&self) -> Option<String> {
        None
    }
}

/// A user who belongs to tenants of the type `T`, which a panel with
/// [`tenant::<T>()`](crate::Panel::tenant) requires of its users, as Filament's `HasTenants` and
/// `HasDefaultTenant`:
///
/// ```ignore
/// impl HasTenants<Publication> for User {
///     async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
///         self.publications().get().await
///     }
///
///     async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
///         self.publications().where_key(publication.id).exists().await
///     }
/// }
/// ```
pub trait HasTenants<T: Tenant>: Send + Sync {
    /// The tenants that the user belongs to, which the tenant menu lists, in its order.
    fn tenants(&self) -> impl Future<Output = laravel::Result<Vec<T>>> + Send;

    /// Whether the user may open the panel under `tenant`: a request under another tenant is a
    /// `404`, as if the tenant didn't exist.
    fn can_access_tenant(&self, tenant: &T) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// The tenant that the panel's own path and the login lead to: the first of
    /// [`tenants`](Self::tenants) unless the user chose another.
    fn default_tenant(&self) -> impl Future<Output = laravel::Result<Option<T>>> + Send {
        async move { Ok(self.tenants().await?.into_iter().next()) }
    }
}

/// The hidden context value of the request's tenant's key, which [`key`] reads, and which the jobs
/// that the request dispatches inherit.
pub(crate) const KEY: &str = "halogen.tenant";

/// The hidden context value of the request's tenant as the panel shows it: [`Current`].
const CURRENT: &str = "halogen.tenant_current";

/// The hidden context value of how the request's panel routes its tenants: [`Routing`].
const ROUTING: &str = "halogen.tenant_routing";

/// The key of the tenant that the request's URL named, or of the request that dispatched the job,
/// such as `halogen::tenancy::key::<Publication>()?` in a resource's hook, an action's handler or a
/// queued job, for the host's own queries outside the panel's.
///
/// # Errors
///
/// Fails when no tenant was identified, as outside a panel's request or under a panel without
/// tenants, and when the request's tenant isn't a `T`.
pub fn key<T: Tenant>() -> laravel::Result<<T as HasKey>::Key> {
    current()
        .filter(|current| current.model == type_name::<T>())
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "no `{}` tenant was identified: `halogen::tenancy::key` reads the tenant of a panel's request under \
                 `{{panel}}/{{tenant}}`, or of the job that it dispatched",
                crate::boot::short_name::<T>()
            ))
        })?;
    context::get_hidden::<<T as HasKey>::Key>(KEY)
        .ok_or_else(|| laravel::Error::msg("the request's tenant has no key of its model's type"))
}

/// The absolute URL of `tenant`'s home in the request's panel, `{panel}/{tenant}`, such as where a
/// page that registers a tenant leads once it saved it.
///
/// # Errors
///
/// Fails outside a request of a panel with tenants, and when the tenant's slug attribute isn't a
/// string or a number.
pub fn url<T: Tenant>(tenant: &T) -> laravel::Result<String> {
    let routing = routing().ok_or_else(|| {
        laravel::Error::msg("`halogen::tenancy::url` builds a URL in a request of a panel with tenants")
    })?;
    let segment = segment(tenant, routing.attribute.as_deref())?;
    Ok(format!(
        "{}{}",
        routing.root.trim_end_matches('/'),
        routing.path(&segment)
    ))
}

/// Whether `slug` is one of the paths of a panel with tenants, such as `new`, `login` or `logout`,
/// whose routes would shadow a tenant with that slug under `{panel}/{tenant}`: the page that
/// registers a tenant refuses it.
pub fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_SLUGS
        .iter()
        .chain(&crate::boot::RESERVED_SLUGS)
        .any(|reserved| reserved.eq_ignore_ascii_case(slug))
}

/// The paths at the root of a panel with tenants besides the resources' and pages' own, which
/// [`crate::boot::RESERVED_SLUGS`] lists: the login pages' default slugs, the page that registers a
/// tenant, the confirmation of a password, the user menu, the broadcasts' authorization and the
/// probes.
const RESERVED_SLUGS: [&str; 12] = [
    "new",
    "login",
    "register",
    "forgot-password",
    "reset-password",
    "confirm-password",
    "user-menu",
    "tenant-menu",
    "broadcasting",
    "manifest.webmanifest",
    "ready",
    "csp-reports",
];

/// The request's tenant as the panel shows it, which [`IdentifyTenant`] keeps in the request's hidden
/// context once it found the tenant.
///
/// [`IdentifyTenant`]: crate::http::middleware::IdentifyTenant
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Current {
    /// The tenant's model's type, which [`key`] checks.
    pub(crate) model: String,
    /// The tenant's path segment, its slug.
    pub(crate) segment: String,
    pub(crate) name: String,
    pub(crate) avatar_url: Option<String>,
    pub(crate) label: Option<String>,
}

/// How the request's panel routes its tenants, which a request of a panel with tenants keeps in its
/// hidden context, so that [`url`] builds a tenant's URL without the panel's type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Routing {
    /// The panel's own URL, on its domain when it has one.
    root: String,
    prefix: Option<String>,
    attribute: Option<String>,
}

impl Routing {
    /// The path under the panel's of the tenant whose segment is `segment`: `/{segment}`, or
    /// `/{prefix}/{segment}` with a route prefix.
    fn path(&self, segment: &str) -> String {
        tenant_path(self.prefix.as_deref(), segment)
    }
}

/// The request's tenant, when [`IdentifyTenant`](crate::http::middleware::IdentifyTenant) found one,
/// or the tenant of the request that dispatched the job.
pub(crate) fn current() -> Option<Current> {
    Context::current().and_then(|_| context::get_hidden::<Current>(CURRENT))
}

/// How the request's panel routes its tenants, in a request of a panel with tenants.
fn routing() -> Option<Routing> {
    Context::current().and_then(|_| context::get_hidden::<Routing>(ROUTING))
}

/// The request's tenant's path under its panel's, `/{tenant}` or `/{prefix}/{tenant}`, or of the
/// request that dispatched the job, when it has one.
pub(crate) fn current_path() -> Option<String> {
    Some(routing()?.path(&current()?.segment))
}

/// The request's tenant's path under the panel `P`'s, when `P` serves the request and identified a
/// tenant.
pub(crate) fn current_path_in<P: crate::PanelId>() -> Option<String> {
    crate::is_panel::<P>().then(current_path).flatten()
}

/// The path under a panel's of the tenant whose segment is `segment`, after the route `prefix`.
pub(crate) fn tenant_path(prefix: Option<&str>, segment: &str) -> String {
    match prefix {
        Some(prefix) => format!("/{prefix}/{}", key_segment(segment)),
        None => format!("/{}", key_segment(segment)),
    }
}

/// `tenant`'s path segment: the value of the slug `attribute`, or its route key.
fn segment<T: Tenant>(tenant: &T, attribute: Option<&str>) -> laravel::Result<String> {
    let Some(attribute) = attribute else {
        return Ok(tenant.to_route_param());
    };
    match serde_json::to_value(tenant)?.get(attribute) {
        Some(Value::String(slug)) => Ok(slug.clone()),
        Some(Value::Number(slug)) => Ok(slug.to_string()),
        _ => Err(laravel::Error::msg(format!(
            "the tenant's slug attribute `{attribute}` isn't a string or a number of `{}`",
            crate::boot::short_name::<T>()
        ))),
    }
}

/// The route parameters that the request's tenant fills, `[("tenant", slug)]`, for a URL of a route
/// under `{panel}/{tenant}` in the panel `P`, or none outside a tenant of `P`.
pub(crate) fn route_params_in<P: crate::PanelId>() -> Vec<(&'static str, String)> {
    match crate::is_panel::<P>() {
        true => route_params(),
        false => Vec::new(),
    }
}

/// The route parameters that the request's tenant fills, `[("tenant", slug)]`, or none outside a
/// tenant, as the named parameters of a URL of a route under `{panel}/{tenant}`.
pub(crate) fn route_params() -> Vec<(&'static str, String)> {
    current()
        .map(|current| ("tenant", current.segment))
        .into_iter()
        .collect()
}

/// `params`, the named parameters of a URL of a route of the request's panel, after the request's
/// tenant's, which a route under `{panel}/{tenant}` takes first.
pub(crate) fn with_tenant(params: impl IntoIterator<Item = (&'static str, String)>) -> Vec<(&'static str, String)> {
    route_params().into_iter().chain(params).collect()
}

/// The path that the tenant menu's other tenants lead to: the page that the request's route, whose
/// pattern is `uri`, shows at `path`, without the tenant's segment and up to its first parameter that
/// names a record, as `/posts` for a post's edit page, so that the other tenant shows its counterpart.
pub(crate) fn switch_path(uri: &str, path: &str) -> String {
    let pattern: Vec<&str> = uri.split('/').collect();
    let segments: Vec<&str> = path.split('/').collect();
    let Some(tenant) = pattern.iter().position(|part| part.starts_with("{tenant")) else {
        return String::new();
    };
    let mut kept = String::new();
    for (part, segment) in pattern.iter().zip(&segments).skip(tenant + 1) {
        if part.is_empty() || (part.starts_with('{') && *part != "{resource}") {
            break;
        }
        kept.push('/');
        kept.push_str(segment);
    }
    kept
}

/// A handler's route parameters, read past the tenant's: `Params<Segments<(String, String)>>` reads
/// `/{resource}/{key}` alike under a panel's path and under `{panel}/{tenant}`, where the route's
/// parameters start with the tenant's segment, which [`IdentifyTenant`] identified.
///
/// [`IdentifyTenant`]: crate::http::middleware::IdentifyTenant
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Segments<T>(pub(crate) T);

/// The five segments of the deepest routes, as `/{resource}/{key}/{page}/{record}/actions/{action}`.
pub(crate) type FiveSegments = (String, String, String, String, String);

impl<'de, T: DeserializeOwned> Deserialize<'de> for Segments<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(SegmentsVisitor(PhantomData))
    }
}

struct SegmentsVisitor<T>(PhantomData<fn() -> T>);

impl<'de, T: DeserializeOwned> Visitor<'de> for SegmentsVisitor<T> {
    type Value = Segments<T>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the route's parameters")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut values = Vec::new();
        while let Some((name, value)) = map.next_entry::<String, String>()? {
            if name != "tenant" {
                values.push(Value::String(value));
            }
        }
        let value = match values.len() {
            1 => values.remove(0),
            _ => Value::Array(values),
        };
        serde_json::from_value(value)
            .map(Segments)
            .map_err(serde::de::Error::custom)
    }
}

/// The page that registers a tenant or edits the current one, which the tenant menu links to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TenantPage {
    pub(crate) page: TypeId,
    pub(crate) label: &'static str,
    pub(crate) icon: Option<Icon>,
}

impl TenantPage {
    pub(crate) fn of<P: Page>() -> Self {
        Self {
            page: TypeId::of::<P>(),
            label: P::NAVIGATION_LABEL,
            icon: P::NAVIGATION_ICON,
        }
    }
}

/// The slug attribute that [`Panel::tenant_slug_attribute`](crate::Panel::tenant_slug_attribute)
/// names: the column, of the model whose type it is.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SlugAttribute {
    pub(crate) model: TypeId,
    pub(crate) model_name: &'static str,
    pub(crate) column: &'static str,
}

/// A panel's tenancy, which the panel's `tenant*` methods configure: none until
/// [`Panel::tenant`](crate::Panel::tenant) names the tenants' model.
pub(crate) struct Tenancy<U> {
    members: Option<Arc<dyn Members<U>>>,
    pub(crate) slug_attribute: Option<SlugAttribute>,
    pub(crate) route_prefix: Option<Cow<'static, str>>,
    pub(crate) middleware: MiddlewareGroup,
    pub(crate) menu_items: Vec<MenuItem<U>>,
    pub(crate) has_switcher: bool,
    pub(crate) has_menu: bool,
    pub(crate) registration: Option<TenantPage>,
    pub(crate) profile: Option<TenantPage>,
}

impl<U> Default for Tenancy<U> {
    fn default() -> Self {
        Self {
            members: None,
            slug_attribute: None,
            route_prefix: None,
            middleware: MiddlewareGroup::new(),
            menu_items: Vec::new(),
            has_switcher: true,
            has_menu: true,
            registration: None,
            profile: None,
        }
    }
}

impl<U> Clone for Tenancy<U> {
    fn clone(&self) -> Self {
        Self {
            members: self.members.clone(),
            slug_attribute: self.slug_attribute,
            route_prefix: self.route_prefix.clone(),
            middleware: self.middleware.clone(),
            menu_items: self.menu_items.clone(),
            has_switcher: self.has_switcher,
            has_menu: self.has_menu,
            registration: self.registration,
            profile: self.profile,
        }
    }
}

impl<U: PanelUser> Tenancy<U> {
    /// Makes `T` the panel's tenants.
    pub(crate) fn set<T: Tenant>(&mut self)
    where
        U: HasTenants<T>,
    {
        self.members = Some(Arc::new(TenantsOf::<T>(PhantomData)));
    }
}

impl<U> Tenancy<U> {
    /// Whether the panel has tenants.
    pub(crate) fn is_enabled(&self) -> bool {
        self.members.is_some()
    }

    /// The tenants' model, by its type and its name, when the panel has tenants.
    pub(crate) fn model(&self) -> Option<(TypeId, &'static str)> {
        self.members.as_ref().map(|members| members.model())
    }

    /// The route parameter of the tenant's segment, `{tenant}`, or `{tenant:slug}` with a slug
    /// attribute, after the route prefix.
    pub(crate) fn route_path(&self) -> String {
        let parameter = match self.slug_attribute {
            Some(attribute) => format!("{{tenant:{}}}", attribute.column),
            None => "{tenant}".to_owned(),
        };
        match &self.route_prefix {
            Some(prefix) => format!("/{prefix}/{parameter}"),
            None => format!("/{parameter}"),
        }
    }

    /// Whether `page` is the page that registers a tenant or edits the current one, which the tenant
    /// menu links to rather than the sidebar.
    pub(crate) fn is_tenant_page(&self, page: TypeId) -> bool {
        [self.registration, self.profile]
            .into_iter()
            .flatten()
            .any(|tenant_page| tenant_page.page == page)
    }

    /// Keeps how the panel at `root`, its own URL, routes its tenants in the request's hidden context.
    pub(crate) fn share_routing(&self, root: String) {
        context::add_hidden(
            ROUTING,
            Routing {
                root,
                prefix: self.route_prefix.as_deref().map(str::to_owned),
                attribute: self.slug_attribute.map(|attribute| attribute.column.to_owned()),
            },
        );
    }

    /// The members' side of the tenancy, when the panel has tenants.
    pub(crate) fn members(&self) -> Option<&dyn Members<U>> {
        self.members.as_deref()
    }

    /// The slug attribute's column, when the panel has one.
    pub(crate) fn attribute(&self) -> Option<&'static str> {
        self.slug_attribute.map(|attribute| attribute.column)
    }
}

/// One of a user's tenants as the tenant menu lists it.
pub(crate) struct Membership {
    pub(crate) segment: String,
    pub(crate) name: String,
    pub(crate) avatar_url: Option<String>,
}

/// What a panel asks of its tenants and of a user's memberships, whatever the tenants' type.
pub(crate) trait Members<U>: Send + Sync {
    /// The tenants' model, by its type and its name.
    fn model(&self) -> (TypeId, &'static str);

    /// Finds the tenant that the request's `tenant` parameter names, by the slug `attribute` or its
    /// route key, and checks that `user` belongs to it, or answers `404`; then keeps its key and its
    /// [`Current`] in the request's hidden context, and the tenant in the request's extensions.
    fn identify<'a>(&'a self, request: &'a mut Request, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, ()>;

    /// The segment of `user`'s default tenant, when they have one that they may open.
    fn default_segment<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Option<String>>;

    /// The tenants that `user` belongs to, in their order.
    fn memberships<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Vec<Membership>>;
}

/// The tenants of the type `T`, whose users implement [`HasTenants<T>`].
struct TenantsOf<T>(PhantomData<fn() -> T>);

impl<U: PanelUser + HasTenants<T>, T: Tenant> Members<U> for TenantsOf<T> {
    fn model(&self) -> (TypeId, &'static str) {
        (TypeId::of::<T>(), crate::boot::short_name::<T>())
    }

    fn identify<'a>(&'a self, request: &'a mut Request, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let tenant: T = request.model("tenant").await?;
            if !user.can_access_tenant(&tenant).await? {
                return Err(laravel::abort(404));
            }
            let key = serde_json::to_value(&tenant)?
                .get(<T as HasKey>::KEY_COLUMN)
                .cloned()
                .ok_or_else(|| {
                    laravel::Error::msg(format!(
                        "the tenant `{}` serializes without its key, `{}`",
                        crate::boot::short_name::<T>(),
                        <T as HasKey>::KEY_COLUMN
                    ))
                })?;
            context::add_hidden(KEY, key);
            context::add_hidden(
                CURRENT,
                Current {
                    model: type_name::<T>().to_owned(),
                    segment: segment(&tenant, attribute)?,
                    name: tenant.name(),
                    avatar_url: tenant.avatar_url(),
                    label: tenant.current_tenant_label(),
                },
            );
            request.extensions_mut().insert(tenant);
            Ok(())
        })
    }

    fn default_segment<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            match user.default_tenant().await? {
                Some(tenant) if user.can_access_tenant(&tenant).await? => Ok(Some(segment(&tenant, attribute)?)),
                _ => Ok(None),
            }
        })
    }

    fn memberships<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Vec<Membership>> {
        Box::pin(async move {
            user.tenants()
                .await?
                .iter()
                .map(|tenant| {
                    Ok(Membership {
                        segment: segment(tenant, attribute)?,
                        name: tenant.name(),
                        avatar_url: tenant.avatar_url(),
                    })
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switcher_keeps_the_page_up_to_its_record() {
        let path = |uri, path| switch_path(uri, path);
        assert_eq!(path("/admin/{tenant}/{resource}", "/admin/forge/posts"), "/posts");
        assert_eq!(
            path("/admin/{tenant}/{resource}/{key}/edit", "/admin/forge/posts/12/edit"),
            "/posts"
        );
        assert_eq!(path("/admin/{tenant}/settings", "/admin/forge/settings"), "/settings");
        assert_eq!(
            path(
                "/admin/publication/{tenant:slug}/website/{resource}",
                "/admin/publication/forge/website/redirects"
            ),
            "/website/redirects"
        );
        assert_eq!(path("/admin/{tenant}", "/admin/forge"), "");
        assert_eq!(
            path("/admin/{resource}", "/admin/posts"),
            "",
            "a route without a tenant"
        );
    }

    #[test]
    fn segments_read_the_route_past_the_tenant() {
        let params = |pairs: &[(&str, &str)]| -> serde_json::Map<String, Value> {
            pairs
                .iter()
                .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
                .collect()
        };
        let Segments(slug): Segments<String> =
            serde_json::from_value(Value::Object(params(&[("tenant", "forge"), ("resource", "posts")]))).unwrap();
        assert_eq!(slug, "posts");
        let Segments((slug, key)): Segments<(String, String)> = serde_json::from_value(Value::Object(params(&[
            ("tenant", "forge"),
            ("resource", "posts"),
            ("key", "12"),
        ])))
        .unwrap();
        assert_eq!((slug.as_str(), key.as_str()), ("posts", "12"));
        let Segments(slug): Segments<String> =
            serde_json::from_value(Value::Object(params(&[("resource", "posts")]))).unwrap();
        assert_eq!(slug, "posts", "a route without a tenant");
    }

    #[test]
    fn a_tenant_may_not_take_a_path_of_the_panel() {
        assert!(is_reserved_slug("new"));
        assert!(is_reserved_slug("Logout"));
        assert!(is_reserved_slug("global-search"));
        assert!(!is_reserved_slug("forge"));
    }

    #[test]
    fn a_tenant_path_follows_the_prefix() {
        assert_eq!(tenant_path(None, "forge"), "/forge");
        assert_eq!(
            tenant_path(Some("publication"), "the anvil"),
            "/publication/the%20anvil"
        );
    }
}
