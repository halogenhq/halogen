//! Tenancy, as Filament's: a panel whose users each belong to several tenants, such as the
//! publications that a magazine's staff write for, and switch between them. The panel's pages and
//! resources answer under `{panel}/{tenant}`, or on the tenant's own host with a
//! [tenant domain](crate::Panel::tenant_domain), where the panel finds the tenant and checks that
//! the user belongs to it, and the request's code reads it back with [`key`]. A
//! [`BillingProvider`] adds the tenants' billing, and the subscription that the panel may require.

mod billing;
pub(crate) mod domain;
pub(crate) mod ownership;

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

use crate::boot::and_list;
use crate::http::PanelUser;
use crate::http::routes::{PANEL_SEGMENTS, TENANT_ROOT_SEGMENTS};
use crate::model_column::HasKey;
use crate::navigation::MenuItem;
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, key_segment};
use crate::schema::Icon;

pub use self::billing::BillingProvider;
pub(crate) use self::billing::{ROUTE_SLUG as BILLING_ROUTE_SLUG, TenantBilling, show as show_billing};
pub use self::ownership::{Ownership, TenantOwnership, TenantType};

/// A tenant of a panel, such as a publication, which [`Panel::tenant`](crate::Panel::tenant) names:
/// a model, found by its route key or the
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
///         self.publications().query().get().await
///     }
///
///     async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
///         self.publications().query().filter(Publication::id.eq(publication.id)).exists().await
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
    routing.url(&segment, "").ok_or_else(|| {
        laravel::Error::msg(format!(
            "the tenant's segment `{segment}` isn't one label of a host, which its tenant domain needs"
        ))
    })
}

/// Whether `slug` is one of the paths of a panel with tenants, such as `new`, `login` or `logout`,
/// whose routes would shadow a tenant with that slug under `{panel}/{tenant}`: the page that
/// registers a tenant refuses it.
pub fn is_reserved_slug(slug: &str) -> bool {
    TENANT_ROOT_SEGMENTS
        .iter()
        .chain(&PANEL_SEGMENTS)
        .any(|reserved| reserved.eq_ignore_ascii_case(slug))
}

/// The request's tenant as the panel shows it, which [`IdentifyTenant`] keeps in the request's hidden
/// context once it found the tenant.
///
/// [`IdentifyTenant`]: crate::http::middleware::IdentifyTenant
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Current {
    /// The tenant's model's type, which [`key`] checks.
    pub(crate) model: String,
    /// The tenant's path segment, its slug.
    pub(crate) segment: String,
    pub(crate) name: String,
    pub(crate) avatar_url: Option<String>,
    pub(crate) label: Option<String>,
}

/// A tenant as a request under it keeps it in its hidden context: its key, which [`key`] reads, and
/// how the panel shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Identified {
    pub(crate) key: Value,
    pub(crate) current: Current,
}

impl Identified {
    /// `tenant`, whose segment is the value of the slug `attribute`, or its route key.
    pub(crate) fn of<T: Tenant>(tenant: &T, attribute: Option<&str>) -> laravel::Result<Self> {
        let key = serde_json::to_value(tenant)?
            .get(<T as HasKey>::KEY_COLUMN)
            .cloned()
            .ok_or_else(|| {
                laravel::Error::msg(format!(
                    "the tenant `{}` serializes without its key, `{}`",
                    crate::boot::short_name::<T>(),
                    <T as HasKey>::KEY_COLUMN
                ))
            })?;
        Ok(Self {
            key,
            current: Current {
                model: type_name::<T>().to_owned(),
                segment: segment(tenant, attribute)?,
                name: tenant.name(),
                avatar_url: tenant.avatar_url(),
                label: tenant.current_tenant_label(),
            },
        })
    }

    /// The tenant of the request, or of the request that dispatched the job, when it has one.
    pub(crate) fn current() -> Option<Self> {
        let current = current()?;
        let key = context::get_hidden::<Value>(KEY).filter(|key| !key.is_null())?;
        Some(Self { key, current })
    }

    /// Keeps the tenant in the hidden context, as the request under it does.
    pub(crate) fn enter(&self) {
        context::add_hidden(KEY, &self.key);
        context::add_hidden(CURRENT, &self.current);
    }

    /// Takes the tenant out of the hidden context.
    pub(crate) fn leave() {
        context::forget_hidden(KEY);
        context::forget_hidden(CURRENT);
    }
}

/// How the request's panel routes its tenants, which a request of a panel with tenants keeps in its
/// hidden context, so that [`url`] builds a tenant's URL without the panel's type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Routing {
    /// The panel's own URL, on its domain when it has one.
    root: String,
    /// The panel's path.
    path: String,
    prefix: Option<String>,
    attribute: Option<String>,
    /// The tenant domain, such as `{tenant}.example.com`, when the tenants answer on hosts of their
    /// own.
    domain: Option<String>,
}

impl Routing {
    /// How the request's panel routes its tenants, in a request of a panel with tenants, or in the job
    /// that it dispatched.
    pub(crate) fn current() -> Option<Self> {
        routing()
    }

    /// Keeps how the panel routes its tenants in the hidden context, as its request does.
    pub(crate) fn enter(&self) {
        context::add_hidden(ROUTING, self);
    }

    /// Takes how a panel routes its tenants out of the hidden context.
    pub(crate) fn leave() {
        context::forget_hidden(ROUTING);
    }

    /// The absolute URL of `path` under the tenant whose segment is `segment`.
    fn url(&self, segment: &str, path: &str) -> Option<String> {
        tenant_url(
            &self.root,
            &self.path,
            self.prefix.as_deref(),
            self.domain.as_deref(),
            segment,
            path,
        )
    }
}

/// The absolute URL of `path` under the tenant whose segment is `segment`, in the panel at
/// `panel_path` whose own URL is `root`: `{root}/{tenant}{path}` after the route `prefix`, or on the
/// tenant's host with a tenant `domain`, which has none for a segment that isn't one label of a host.
pub(crate) fn tenant_url(
    root: &str,
    panel_path: &str,
    prefix: Option<&str>,
    domain: Option<&str>,
    segment: &str,
    path: &str,
) -> Option<String> {
    match domain {
        Some(domain) => Some(self::domain::url(
            root,
            &self::domain::host(domain, segment)?,
            panel_path,
            path,
        )),
        None => Some(format!(
            "{}{}{path}",
            root.trim_end_matches('/'),
            tenant_path(prefix, segment)
        )),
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

/// The key of the request's tenant, or of the tenant of the request that dispatched the job, as
/// text, which the activity log and the discussions keep without the tenant's type: `None` outside a
/// tenant.
pub(crate) fn current_key() -> Option<String> {
    Context::current()
        .and_then(|_| context::get_hidden::<Value>(KEY))
        .filter(|key| !key.is_null())
        .map(|key| crate::activity_log::key_text(&key))
}

/// The segment of the request's tenant, its slug in the panel's URLs, which names its broadcasts'
/// channels: `None` outside a tenant.
pub(crate) fn current_segment() -> Option<String> {
    current().map(|current| current.segment)
}

/// The absolute URL of the request's tenant's home, `{panel}/{tenant}` or on the tenant's host, or of
/// the tenant of the request that dispatched the job, when it has one.
pub(crate) fn current_url() -> Option<String> {
    routing()?.url(&current()?.segment, "")
}

/// The absolute URL of the request's tenant's home in the panel `P`, when `P` serves the request and
/// identified a tenant.
pub(crate) fn current_url_in<P: crate::PanelId>() -> Option<String> {
    crate::is_panel::<P>().then(current_url).flatten()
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
/// With a tenant domain, the tenant is in the host and the page's path follows the panel's own,
/// `panel_path`.
pub(crate) fn switch_path(uri: &str, path: &str, panel_path: Option<&str>) -> String {
    let pattern: Vec<&str> = uri.split('/').collect();
    let segments: Vec<&str> = path.split('/').collect();
    let start = match panel_path {
        Some(panel_path) => panel_path.trim_end_matches('/').split('/').count(),
        None => match pattern.iter().position(|part| part.starts_with("{tenant")) {
            Some(tenant) => tenant + 1,
            None => return String::new(),
        },
    };
    let mut kept = String::new();
    for (part, segment) in pattern.iter().zip(&segments).skip(start) {
        if part.is_empty() || (part.starts_with('{') && !["{resource}", "{parent}"].contains(part)) {
            break;
        }
        kept.push('/');
        kept.push_str(segment);
    }
    kept
}

/// A handler's route parameters, read past the tenant's: `Params<Segments<(String, String)>>` reads
/// `/{resource}/{key}` alike under a panel's path and under `{panel}/{tenant}`, where the route's
/// parameters start with the tenant's segment, which [`IdentifyTenant`] identified. Under a parent
/// record, `/{parent}/{parent_key}/{resource}`, the three read as one, the nested resource's whole
/// slug `meetups/12/agenda-items`, which [`AnyPanel::resource_at`](crate::panel::AnyPanel::resource_at) binds.
///
/// [`IdentifyTenant`]: crate::http::middleware::IdentifyTenant
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Segments<T>(pub(crate) T);

/// The route parameter of the resource of a nested resource's parent record.
pub(crate) const PARENT: &str = "parent";

/// The route parameter of a nested resource's parent record's route key.
pub(crate) const PARENT_KEY: &str = "parent_key";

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
        let mut parent: Option<(String, Option<String>)> = None;
        while let Some((name, value)) = map.next_entry::<String, String>()? {
            match (name.as_str(), &mut parent) {
                ("tenant", _) => {}
                (PARENT, None) => parent = Some((value, None)),
                (PARENT_KEY, Some((_, key @ None))) => *key = Some(value),
                ("resource", Some((parent, Some(key)))) => values.push(Value::String(format!(
                    "{parent}/{}/{value}",
                    crate::resource::key_segment(key)
                ))),
                _ => values.push(Value::String(value)),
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
    pub(crate) label: fn() -> crate::i18n::Label,
    pub(crate) icon: Option<Icon>,
}

impl TenantPage {
    pub(crate) fn of<P: Page>() -> Self {
        Self {
            page: TypeId::of::<P>(),
            label: P::navigation_label,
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
    /// The host that each tenant answers on, such as `{tenant}.example.com`, which
    /// [`Panel::tenant_domain`](crate::Panel::tenant_domain) sets.
    pub(crate) domain: Option<Cow<'static, str>>,
    /// The tenants' billing, which
    /// [`Panel::tenant_billing_provider`](crate::Panel::tenant_billing_provider) adds.
    pub(crate) billing: Option<TenantBilling>,
    /// The billing route's path segment under a tenant.
    pub(crate) billing_route_slug: Cow<'static, str>,
    /// Whether the tenant's pages and writes need a subscription, which
    /// [`Panel::requires_tenant_subscription`](crate::Panel::requires_tenant_subscription) sets.
    pub(crate) requires_subscription: bool,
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
            domain: None,
            billing: None,
            billing_route_slug: Cow::Borrowed(BILLING_ROUTE_SLUG),
            requires_subscription: false,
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
            domain: self.domain.clone(),
            billing: self.billing.clone(),
            billing_route_slug: self.billing_route_slug.clone(),
            requires_subscription: self.requires_subscription,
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

    /// How the panel at `path`, whose own URL is `root`, routes its tenants.
    pub(crate) fn routing(&self, root: String, path: &str) -> Routing {
        Routing {
            root,
            path: path.to_owned(),
            prefix: self.route_prefix.as_deref().map(str::to_owned),
            attribute: self.slug_attribute.map(|attribute| attribute.column.to_owned()),
            domain: self.domain.as_deref().map(str::to_owned),
        }
    }

    /// The path of the billing route under a tenant, as `/billing`, when the panel has a billing
    /// provider.
    pub(crate) fn billing_path(&self) -> Option<String> {
        self.billing.as_ref().map(|_| format!("/{}", self.billing_route_slug))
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

    /// The tenant whose key, as text, is `key`, when `user` belongs to it and may open it now: what a
    /// discussion's delivery under that tenant checks again before it reaches them, and enters.
    fn membership<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        attribute: Option<&'a str>,
    ) -> BoxFuture<'a, Option<Identified>>;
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
            Identified::of(&tenant, attribute)?.enter();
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

    fn membership<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        attribute: Option<&'a str>,
    ) -> BoxFuture<'a, Option<Identified>> {
        Box::pin(async move {
            for tenant in user.tenants().await? {
                let identified = Identified::of(&tenant, attribute)?;
                if crate::activity_log::key_text(&identified.key) == key {
                    return match user.can_access_tenant(&tenant).await? {
                        true => Ok(Some(identified)),
                        false => Ok(None),
                    };
                }
            }
            Ok(None)
        })
    }
}

/// The problems of the panel's tenancy, then those of its resources' tenant ownership.
pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = tenancy_problems(panel);
    problems.extend(ownership::panel_problems(panel));
    problems
}

/// The problems of the panel's tenancy: a tenant's setting without
/// [`tenant`](crate::Panel::tenant), a slug attribute of another model than the tenants', guest
/// access, since a guest belongs to no tenant, a tenant domain beside what shapes a tenant's path,
/// and a subscription that no billing provider can confirm.
fn tenancy_problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let tenancy = &panel.tenancy;
    let Some((model, model_name)) = tenancy.model() else {
        let settings = [
            tenancy.slug_attribute.map(|_| "`tenant_slug_attribute`"),
            tenancy.route_prefix.as_ref().map(|_| "`tenant_route_prefix`"),
            (!tenancy.menu_items.is_empty()).then_some("`tenant_menu_items`"),
            tenancy.registration.map(|_| "`tenant_registration`"),
            tenancy.profile.map(|_| "`tenant_profile`"),
            tenancy.domain.as_ref().map(|_| "`tenant_domain`"),
            tenancy.billing.as_ref().map(|_| "`tenant_billing_provider`"),
            tenancy
                .requires_subscription
                .then_some("`requires_tenant_subscription`"),
        ];
        let settings: Vec<&str> = settings.into_iter().flatten().collect();
        return match settings.is_empty() {
            true => Vec::new(),
            false => vec![format!(
                "it sets {} without tenants: name them with `.tenant::<T>()`",
                and_list(&settings)
            )],
        };
    };
    let mut problems = Vec::new();
    if let Some(attribute) = tenancy.slug_attribute
        && attribute.model != model
    {
        problems.push(format!(
            "its tenant slug attribute `{}` is a column of `{}`, not of its tenants' `{model_name}`",
            attribute.column, attribute.model_name,
        ));
    }
    if panel.auth.guest_access {
        problems.push(
            "it has tenants and guest access, but a guest belongs to no tenant, under which the panel's pages \
             answer: drop `guest_access()`"
                .to_owned(),
        );
    }
    if let Some(domain) = &tenancy.domain {
        let path = [
            tenancy.slug_attribute.map(|_| "`tenant_slug_attribute`"),
            tenancy.route_prefix.as_ref().map(|_| "`tenant_route_prefix`"),
        ];
        let path: Vec<&str> = path.into_iter().flatten().collect();
        if !path.is_empty() {
            problems.push(format!(
                "its tenants answer on their own hosts, `{domain}`, where {} has no path to shape: drop it, and \
                 find the tenants by their model's route key, as `#[model(route_key = \"slug\")]` sets it",
                and_list(&path)
            ));
        }
    }
    problems.extend(billing_problems(panel, model, model_name));
    problems
}

/// The problems of the tenants' billing: a provider of another model than the tenants', a slug
/// that a page or a resource takes, and a subscription that a panel, a page or a resource requires
/// without a provider, which nothing could confirm.
fn billing_problems<U: 'static>(panel: &AnyPanel<U>, model: TypeId, model_name: &str) -> Vec<String> {
    let tenancy = &panel.tenancy;
    let mut problems = Vec::new();
    let Some(billing) = &tenancy.billing else {
        let requiring: Vec<String> = tenancy
            .requires_subscription
            .then(|| "the panel".to_owned())
            .into_iter()
            .chain(
                panel
                    .resources
                    .iter()
                    .filter(|resource| {
                        resource
                            .tenancy()
                            .and_then(|tenancy| tenancy.requires_tenant_subscription())
                            .is_some()
                    })
                    .map(|resource| format!("the `{}` resource", resource.identity().slug())),
            )
            .chain(
                panel
                    .pages
                    .iter()
                    .filter(|page| page.requires_tenant_subscription().is_some())
                    .map(|page| format!("the `{}` page", page.slug())),
            )
            .collect();
        if !requiring.is_empty() {
            let verb = match requiring.len() {
                1 => "says",
                _ => "say",
            };
            problems.push(format!(
                "{} {verb} whether a tenant's subscription is required, which no billing provider confirms: \
                 add one with `.tenant_billing_provider(provider)`",
                and_list(&requiring.iter().map(String::as_str).collect::<Vec<_>>())
            ));
        }
        return problems;
    };
    let (provider_model, provider_model_name) = billing.model();
    if provider_model != model {
        problems.push(format!(
            "its billing provider bills `{provider_model_name}`, not its tenants' `{model_name}`"
        ));
    }
    let slug = tenancy.billing_route_slug.as_ref();
    let taken = panel
        .resources
        .iter()
        .map(|resource| resource.identity().slug())
        .chain(panel.pages.iter().map(|page| page.slug()))
        .any(|other| other == slug);
    if taken {
        problems.push(format!(
            "its billing page is at `{slug}` under a tenant, which a resource or a page takes too: give the one \
             or the other another slug, as with `tenant_billing_route_slug`"
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switcher_keeps_the_page_up_to_its_record() {
        let path = |uri, path| switch_path(uri, path, None);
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
        assert_eq!(
            switch_path("/admin/{resource}/{key}/edit", "/admin/posts/12/edit", Some("/admin")),
            "/posts",
            "a tenant domain"
        );
        assert_eq!(switch_path("/{resource}", "/posts", Some("")), "/posts");
        assert_eq!(switch_path("/admin", "/admin", Some("/admin")), "");
    }

    #[test]
    fn a_tenants_url_follows_its_prefix_or_its_domain() {
        let url = |prefix, domain, segment| {
            tenant_url(
                "http://localhost:8001/admin",
                "/admin",
                prefix,
                domain,
                segment,
                "/posts",
            )
        };
        assert_eq!(
            url(None, None, "forge").unwrap(),
            "http://localhost:8001/admin/forge/posts"
        );
        assert_eq!(
            url(Some("publication"), None, "forge").unwrap(),
            "http://localhost:8001/admin/publication/forge/posts"
        );
        assert_eq!(
            url(None, Some("{tenant}.example.com"), "forge").unwrap(),
            "http://forge.example.com:8001/admin/posts"
        );
        assert_eq!(url(None, Some("{tenant}.example.com"), "the anvil"), None);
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
    fn segments_read_a_parent_record_and_its_nested_resource_as_one_slug() {
        let params = |pairs: &[(&str, &str)]| -> Value {
            Value::Object(
                pairs
                    .iter()
                    .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
                    .collect(),
            )
        };
        let Segments((slug, key)): Segments<(String, String)> = serde_json::from_value(params(&[
            ("tenant", "forge"),
            (PARENT, "meetups"),
            (PARENT_KEY, "a/b"),
            ("resource", "agenda-items"),
            ("key", "3"),
        ]))
        .unwrap();
        assert_eq!(
            (slug.as_str(), key.as_str()),
            ("meetups/a%2Fb/agenda-items", "3"),
            "the parent's key stays one segment"
        );
        let Segments(slug): Segments<String> = serde_json::from_value(params(&[
            (PARENT, "meetups"),
            (PARENT_KEY, "12"),
            ("resource", "agenda-items"),
        ]))
        .unwrap();
        assert_eq!(slug, "meetups/12/agenda-items");
        assert_eq!(
            crate::page::parse_record_page_path(&slug),
            Some(("meetups", "12".to_owned(), "agenda-items"))
        );
    }

    #[test]
    fn the_switcher_keeps_a_nested_list_up_to_its_parent_record() {
        assert_eq!(
            switch_path(
                "/admin/{tenant}/{parent}/{parent_key}/{resource}/{key}/edit",
                "/admin/forge/meetups/12/agenda-items/3/edit",
                None
            ),
            "/meetups"
        );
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
