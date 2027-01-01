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
use serde::de::value::MapDeserializer;
use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::PanelUser;
use crate::activity_log::key_text;
use crate::boot::and_list;
use crate::http::routes::{PANEL_SEGMENTS, TENANT_ROOT_SEGMENTS};
use crate::model_column::HasKey;
use crate::navigation::MenuItem;
use crate::page::Page;
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, key_segment};
use crate::schema::Icon;

pub use self::billing::BillingProvider;
pub(crate) use self::billing::{ROUTE_SLUG as BILLING_ROUTE_SLUG, TenantBilling, show as show_billing};
pub use self::ownership::{Ownership, TenantOwnership};
pub(crate) use self::ownership::{shared_resources, spans_tenants_in};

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
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be the tenant of a panel",
    label = "no `impl halogen::Tenant` for this type",
    note = "implement `halogen::Tenant` for `{Self}`, a `#[model]`, with the `name` that the tenant menu shows"
)]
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
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't tell which `{T}` tenants it belongs to",
    label = "no `impl halogen::HasTenants<{T}>` for this type",
    note = "implement `halogen::HasTenants<{T}>` for `{Self}` with `tenants` and `can_access_tenant`"
)]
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

pub(crate) const KEY: &str = "halogen.tenant";

const CURRENT: &str = "halogen.tenant_current";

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

/// The key of the tenant that the request's URL named, or of the request that dispatched the job, as a `K`, whatever
/// the tenant's model: such as `halogen::tenancy::key_as::<i64>()` in a plugin that keeps its own rows apart by the
/// tenant's ID and doesn't know the application's tenant model, which [`key`] names. A job reads the key as the JSON
/// that its payload carries, so `K` is the type that the key decodes into, such as `i64` for an ID.
///
/// `None` where no tenant was identified, as outside a panel's request or under a panel without tenants, and when the
/// key isn't a `K`.
pub fn key_as<K: DeserializeOwned>() -> Option<K> {
    Identified::current().and_then(|tenant| serde_json::from_value(tenant.key).ok())
}

/// The identity of the tenant that the request's URL named, or of the request that dispatched the job,
/// whatever its model: the model's name and the tenant's key, as `Publication:3`, by which a
/// credential's grant names it. A plugin that doesn't know the application's tenant model keeps its own
/// rows apart by it, such as a type of tags for each tenant. `None` where no tenant was identified, as
/// outside a panel's request or under a panel without tenants.
pub fn id() -> Option<String> {
    Identified::current().map(|tenant| tenant.id())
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Current {
    pub(crate) model: String,
    pub(crate) segment: String,
    // What the model's route finds it by, which a slug attribute's segment isn't. None in a job that 0.5.0 queued.
    #[serde(default)]
    pub(crate) route_key: Option<String>,
    pub(crate) name: String,
    pub(crate) avatar_url: Option<String>,
    pub(crate) label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Identified {
    pub(crate) key: Value,
    pub(crate) current: Current,
}

impl Identified {
    pub(crate) fn of<T: Tenant>(tenant: &T, attribute: Option<&str>) -> laravel::Result<Self> {
        Ok(Self {
            key: key_of(tenant)?,
            current: Current {
                model: type_name::<T>().to_owned(),
                segment: segment(tenant, attribute)?,
                route_key: Some(tenant.to_route_param()),
                name: tenant.name(),
                avatar_url: tenant.avatar_url(),
                label: tenant.current_tenant_label(),
            },
        })
    }

    pub(crate) fn current() -> Option<Self> {
        let current = current()?;
        let key = context::get_hidden::<Value>(KEY).filter(|key| !key.is_null())?;
        Some(Self { key, current })
    }

    pub(crate) fn id(&self) -> String {
        id_of(&self.current.model, &self.key)
    }

    pub(crate) fn enter(&self) {
        context::add_hidden(KEY, &self.key);
        context::add_hidden(CURRENT, &self.current);
    }

    pub(crate) fn leave() {
        context::forget_hidden(KEY);
        context::forget_hidden(CURRENT);
    }
}

fn key_of<T: Tenant>(tenant: &T) -> laravel::Result<Value> {
    serde_json::to_value(tenant)?
        .get(<T as HasKey>::KEY_COLUMN)
        .cloned()
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "the tenant `{}` serializes without its key, `{}`",
                crate::boot::short_name::<T>(),
                <T as HasKey>::KEY_COLUMN
            ))
        })
}

// How a credential's grant names a tenant. Its model tells it from a tenant of another panel that keeps its credentials
// in the same table.
pub(crate) fn tenant_id<T: Tenant>(tenant: &T) -> laravel::Result<String> {
    Ok(id_of(type_name::<T>(), &key_of(tenant)?))
}

fn id_of(model: &str, key: &Value) -> String {
    format!("{}:{}", crate::boot::short(model), key_text(key))
}

// `url` builds a tenant's URL without the panel's type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Routing {
    root: String,
    path: String,
    prefix: Option<String>,
    attribute: Option<String>,
    domain: Option<String>,
}

impl Routing {
    pub(crate) fn current() -> Option<Self> {
        routing()
    }

    pub(crate) fn enter(&self) {
        context::add_hidden(ROUTING, self);
    }

    pub(crate) fn leave() {
        context::forget_hidden(ROUTING);
    }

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

pub(crate) fn current() -> Option<Current> {
    Context::current().and_then(|_| context::get_hidden::<Current>(CURRENT))
}

fn routing() -> Option<Routing> {
    Context::current().and_then(|_| context::get_hidden::<Routing>(ROUTING))
}

pub(crate) fn current_key() -> Option<String> {
    Context::current()
        .and_then(|_| context::get_hidden::<Value>(KEY))
        .filter(|key| !key.is_null())
        .map(|key| crate::activity_log::key_text(&key))
}

pub(crate) fn current_segment() -> Option<String> {
    current().map(|current| current.segment)
}

pub(crate) fn current_url() -> Option<String> {
    routing()?.url(&current()?.segment, "")
}

pub(crate) fn current_url_in<P: crate::PanelId>() -> Option<String> {
    crate::is_panel::<P>().then(current_url).flatten()
}

pub(crate) fn tenant_path(prefix: Option<&str>, segment: &str) -> String {
    match prefix {
        Some(prefix) => format!("/{prefix}/{}", key_segment(segment)),
        None => format!("/{}", key_segment(segment)),
    }
}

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

pub(crate) fn route_params_in<P: crate::PanelId>() -> Vec<(&'static str, String)> {
    if crate::is_panel::<P>() {
        route_params()
    } else {
        Vec::new()
    }
}

pub(crate) fn route_params() -> Vec<(&'static str, String)> {
    current()
        .map(|current| ("tenant", current.segment))
        .into_iter()
        .collect()
}

pub(crate) fn with_tenant(params: impl IntoIterator<Item = (&'static str, String)>) -> Vec<(&'static str, String)> {
    route_params().into_iter().chain(params).collect()
}

// Up to the first parameter that names a record, as `/posts` for a post's edit page, so that the other tenant shows its
// counterpart.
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Segments<T>(pub(crate) T);

pub(crate) const PARENT: &str = "parent";

pub(crate) const PARENT_KEY: &str = "parent_key";

pub(crate) type FiveSegments = (String, String, String, String, String);

impl<T: DeserializeOwned> Segments<T> {
    // A route middleware's reading of the parameters, which a handler takes as `Params<Segments<T>>`.
    pub(crate) fn of(request: &Request) -> laravel::Result<Self> {
        let params = request.current_route().map(|route| route.params()).unwrap_or_default();
        let params = params.iter().map(|(name, value)| (name.as_str(), value.as_str()));
        Self::deserialize(MapDeserializer::<_, serde::de::value::Error>::new(params)).map_err(|_| laravel::abort(404))
    }
}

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

#[derive(Debug, Clone, Copy)]
pub(crate) struct SlugAttribute {
    pub(crate) model: TypeId,
    pub(crate) model_name: &'static str,
    pub(crate) column: &'static str,
}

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
    pub(crate) domain: Option<Cow<'static, str>>,
    pub(crate) billing: Option<TenantBilling>,
    pub(crate) billing_route_slug: Cow<'static, str>,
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
    pub(crate) fn set<T: Tenant>(&mut self)
    where
        U: HasTenants<T>,
    {
        self.members = Some(Arc::new(TenantsOf::<T>(PhantomData)));
    }
}

impl<U> Tenancy<U> {
    pub(crate) fn is_enabled(&self) -> bool {
        self.members.is_some()
    }

    pub(crate) fn model(&self) -> Option<(TypeId, &'static str)> {
        self.members.as_ref().map(|members| members.model())
    }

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

    pub(crate) fn is_tenant_page(&self, page: TypeId) -> bool {
        [self.registration, self.profile]
            .into_iter()
            .flatten()
            .any(|tenant_page| tenant_page.page == page)
    }

    pub(crate) fn routing(&self, root: String, path: &str) -> Routing {
        Routing {
            root,
            path: path.to_owned(),
            prefix: self.route_prefix.as_deref().map(str::to_owned),
            attribute: self.slug_attribute.map(|attribute| attribute.column.to_owned()),
            domain: self.domain.as_deref().map(str::to_owned),
        }
    }

    pub(crate) fn billing_path(&self) -> Option<String> {
        self.billing.as_ref().map(|_| format!("/{}", self.billing_route_slug))
    }

    pub(crate) fn members(&self) -> Option<&dyn Members<U>> {
        self.members.as_deref()
    }

    pub(crate) fn attribute(&self) -> Option<&'static str> {
        self.slug_attribute.map(|attribute| attribute.column)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Membership {
    pub(crate) id: String,
    pub(crate) key: String,
    pub(crate) segment: String,
    pub(crate) name: String,
    pub(crate) avatar_url: Option<String>,
}

pub(crate) trait Members<U>: Send + Sync {
    fn model(&self) -> (TypeId, &'static str);

    fn identify<'a>(&'a self, request: &'a mut Request, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, ()>;

    /// Whether `user` may access the tenant that `request` was identified under.
    fn is_member<'a>(&'a self, request: &'a Request, user: &'a U) -> BoxFuture<'a, bool>;

    fn default_segment<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Option<String>>;

    fn memberships<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Vec<Membership>>;

    #[cfg(feature = "dev-mcp")]
    fn default_tenant<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Option<Identified>>;

    // Checked again before a discussion's delivery under that tenant.
    fn membership<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        attribute: Option<&'a str>,
    ) -> BoxFuture<'a, Option<Identified>>;
}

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

    fn is_member<'a>(&'a self, request: &'a Request, user: &'a U) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            match request.extension::<T>() {
                Some(tenant) => user.can_access_tenant(tenant).await,
                None => Ok(false),
            }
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

    #[cfg(feature = "dev-mcp")]
    fn default_tenant<'a>(&'a self, user: &'a U, attribute: Option<&'a str>) -> BoxFuture<'a, Option<Identified>> {
        Box::pin(async move {
            match user.default_tenant().await? {
                Some(tenant) if user.can_access_tenant(&tenant).await? => Ok(Some(Identified::of(&tenant, attribute)?)),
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
                    let key = key_of(tenant)?;
                    Ok(Membership {
                        id: id_of(type_name::<T>(), &key),
                        key: key_text(&key),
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
                if key_text(&identified.key) == key {
                    return if user.can_access_tenant(&tenant).await? {
                        Ok(Some(identified))
                    } else {
                        Ok(None)
                    };
                }
            }
            Ok(None)
        })
    }
}

pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = tenancy_problems(panel);
    problems.extend(ownership::panel_problems(panel));
    problems
}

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
        return if settings.is_empty() {
            Vec::new()
        } else {
            vec![format!(
                "it sets {} without tenants: name them with `.tenant::<T>()`",
                and_list(&settings)
            )]
        };
    };
    let mut problems = Vec::new();
    if let Some(attribute) = tenancy.slug_attribute
        && attribute.model != model
    {
        problems.push(format!(
            "its tenant slug attribute `{}` is a column of `{}`, not of its tenants' `{model_name}`: choose a column of \
             `{model_name}`",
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
            "its billing provider bills `{provider_model_name}`, not its tenants' `{model_name}`: give it a provider of \
             `{model_name}`"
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
