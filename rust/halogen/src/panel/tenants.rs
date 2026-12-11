//! The panel's tenancy: its tenant model, its routes or domain, its menu, registration and profile,
//! and its billing.

use std::any::TypeId;
use std::borrow::Cow;

use laravel::auth::Authenticatable;
use laravel::http::IntoMiddleware;
use serde::Serialize;

use super::Panel;
use crate::ModelColumn;
use crate::boot::short_name;
use crate::navigation::MenuItem;
use crate::page::Page;
use crate::panel_id::PanelId;
use crate::tenancy::{self, HasTenants, SlugAttribute, Tenant, TenantPage};

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Gives the panel tenants of the type `T`, such as the publications that a magazine's staff write
    /// for, as Filament's `tenant(Team::class)`: each user belongs to several, through
    /// [`HasTenants<T>`], and switches between them in the tenant menu at the top of the sidebar.
    ///
    /// The panel's pages, resources and dashboards answer under `{panel}/{tenant}`, where the
    /// tenant's segment is its route key, or the [`tenant_slug_attribute`](Self::tenant_slug_attribute),
    /// after the [`tenant_route_prefix`](Self::tenant_route_prefix) when it has one. A tenant that
    /// doesn't exist, or that [`HasTenants::can_access_tenant`] denies the user, is a `404`, as if it
    /// didn't exist. The request's code reads the tenant with [`tenancy::key`], and its handlers with
    /// `request.extension::<T>()`. The panel's own path and the login go to the user's
    /// [`default_tenant`](HasTenants::default_tenant); a user without one goes to the
    /// [`tenant_registration`](Self::tenant_registration) page, or gets a `403` when the panel has none.
    /// The login pages, the user's account and the host's routes stay under the panel's own path.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .tenant::<Publication>()
    ///     .tenant_slug_attribute(Publication::slug)
    ///     .tenant_registration::<RegisterPublication>()
    ///     .tenant_profile::<EditPublicationProfile>()
    /// ```
    ///
    /// The panel fails to boot with [`guest_access`](Self::guest_access), since a guest belongs to no
    /// tenant.
    pub fn tenant<T: Tenant>(mut self) -> Self
    where
        U: HasTenants<T>,
    {
        self.checks.sets("tenant");
        self.tenancy.set::<T>();
        self
    }

    /// Finds the panel's tenants by `column`, such as `Publication::slug`, in their URLs, rather than
    /// by their route key, as Filament's `slugAttribute`: `{panel}/{tenant:slug}`. The panel fails to
    /// boot when `column` isn't a column of its tenants' model.
    pub fn tenant_slug_attribute<T: Tenant, C: ModelColumn<T>>(mut self, column: C) -> Self {
        self.checks.sets("tenant_slug_attribute");
        self.tenancy.slug_attribute = Some(SlugAttribute {
            model: TypeId::of::<T>(),
            model_name: short_name::<T>(),
            column: column.name(),
        });
        self
    }

    /// Puts the tenants' URLs under `prefix`, as `tenant_route_prefix("publication")` does for
    /// `{panel}/publication/{tenant}`, so that a tenant's slug never meets a path of the panel's own.
    /// The panel fails to boot when `prefix` isn't one path segment of letters, digits, `-` and `_`.
    pub fn tenant_route_prefix(mut self, prefix: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("tenant_route_prefix");
        let prefix = prefix.into();
        if !is_segment(&prefix) {
            self.checks.problem(format!(
                "the tenants' route prefix `{prefix}` isn't one path segment of letters, digits, `-` and `_`"
            ));
        }
        self.tenancy.route_prefix = Some(prefix);
        self
    }

    /// Adds middleware to the routes under a tenant, which runs once the panel found the tenant and
    /// checked that the user belongs to it, as Filament's `tenantMiddleware`: it may read the tenant
    /// with [`tenancy::key`].
    pub fn tenant_middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.tenancy.middleware.append(middleware);
        self
    }

    /// Adds items to the tenant menu, below the user's other tenants: links, and typed
    /// [`UserMenuAction`](crate::action::UserMenuAction)s, which run for the user at
    /// `{panel}/{tenant}/tenant-menu/actions/{name}`, under the tenant:
    ///
    /// ```ignore
    /// panel.tenant_menu_items([MenuItem::new("Style guide").url("/style-guide").icon(Icon::BookOpen)])
    /// ```
    ///
    /// The panel fails to boot when a link has no [`url`](MenuItem::url), or two actions share a name.
    pub fn tenant_menu_items(mut self, items: impl IntoIterator<Item = MenuItem<U>>) -> Self {
        for item in items {
            if !item.has_target() {
                self.checks.problem(
                    "a tenant menu item has no URL: give it one, as in `MenuItem::new(\"Style guide\").url(\"/style-guide\")`"
                        .to_owned(),
                );
            }
            if let Some(action) = item.menu_action()
                && self.tenant_menu_action(action.name()).is_some()
            {
                self.checks
                    .problem(format!("the tenant menu has the action `{}` twice", action.name()));
            }
            self.tenancy.menu_items.push(item);
        }
        self
    }

    /// Leaves the user's other tenants out of the tenant menu, which keeps its items, as Filament's
    /// `tenantSwitcher(false)`.
    pub fn without_tenant_switcher(mut self) -> Self {
        self.tenancy.has_switcher = false;
        self
    }

    /// Leaves out the tenant menu, its switcher and its items with it, as Filament's
    /// `tenantMenu(false)`.
    pub fn without_tenant_menu(mut self) -> Self {
        self.tenancy.has_menu = false;
        self
    }

    /// Adds the schema page `P` that registers a new tenant, at its slug under the panel's own path,
    /// such as `{panel}/new`, outside any tenant, as Filament's `tenantRegistration`: the one that
    /// `make:halogen-page RegisterPublication --tenant-registration` writes, whose `submit` creates the
    /// tenant with the user as its first member and leads to [`tenancy::url`]. The tenant menu links
    /// to it for the users whom its policy allows, and a user who belongs to no tenant lands there.
    /// The page has no item in the sidebar, which belongs to a tenant.
    ///
    /// The panel fails to boot as with [`page`](Self::page), and without [`tenant`](Self::tenant).
    pub fn tenant_registration<P: Page<User = U>>(mut self) -> Self {
        self.checks.sets("tenant_registration");
        self = self.page::<P>();
        self.tenancy.registration = Some(TenantPage::of::<P>());
        self
    }

    /// Adds the schema page `P` that edits the current tenant, at its slug under the tenant, such as
    /// `{panel}/{tenant}/profile`, as Filament's `tenantProfile`: the one that
    /// `make:halogen-page EditPublicationProfile --tenant-profile` writes, whose `mount` reads the
    /// tenant with [`tenancy::key`] and whose `submit` updates it. The tenant menu links to it for the
    /// users whom its policy allows, in place of an item in the sidebar.
    ///
    /// The panel fails to boot as with [`page`](Self::page), and without [`tenant`](Self::tenant).
    pub fn tenant_profile<P: Page<User = U>>(mut self) -> Self {
        self.checks.sets("tenant_profile");
        self = self.page::<P>();
        self.tenancy.profile = Some(TenantPage::of::<P>());
        self
    }

    /// Answers each tenant on a host of its own, as Filament's `tenantDomain`: with
    /// `tenant_domain("{tenant}.example.com")`, The Forge's posts are at
    /// `forge.example.com{panel}/posts` rather than `{panel}/forge/posts`, through laravel-rust's
    /// domain routing. The host's `{tenant}` label is the tenant's route key, which
    /// `#[model(route_key = "slug")]` sets, since a domain parameter names no binding field.
    ///
    /// The tenant's pages answer on its host alone, and a host whose tenant doesn't exist or that the
    /// user doesn't belong to is a `404`, as under `{panel}/{tenant}`. The panel's own pages, the
    /// login, the registration of a tenant and the user's account, answer on the panel's
    /// [`domain`](Self::domain), or on `APP_URL`'s host, where the panel's own links lead. The session
    /// reaches every tenant's host when `SESSION_DOMAIN` is the parent domain, such as `.example.com`,
    /// and every host is one of the application's trusted hosts.
    ///
    /// The panel fails to boot when `domain` isn't a host with one `{tenant}` label, and with
    /// [`tenant_slug_attribute`](Self::tenant_slug_attribute) or
    /// [`tenant_route_prefix`](Self::tenant_route_prefix), which shape the tenant's path.
    pub fn tenant_domain(mut self, domain: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("tenant_domain");
        let domain = domain.into();
        if let Some(problem) = tenancy::domain::problem(&domain) {
            self.checks.problem(problem);
        }
        self.tenancy.domain = Some(domain);
        self
    }

    /// Gives the tenants billing through the host's `provider`, as Filament's
    /// `tenantBillingProvider`: the billing page at `{panel}/{tenant}/billing`, which the provider
    /// answers, as with a redirect to its portal, and a Billing item in the tenant menu. With
    /// [`requires_tenant_subscription`](Self::requires_tenant_subscription), the provider also says
    /// whether a tenant is subscribed. Halogen bundles no payment client (see [`BillingProvider`]).
    ///
    /// ```ignore
    /// panel.tenant_billing_provider(Subscriptions).requires_tenant_subscription()
    /// ```
    ///
    /// The panel fails to boot without [`tenant`](Self::tenant), and when the provider bills
    /// another model than the panel's tenants.
    ///
    /// [`BillingProvider`]: crate::tenancy::BillingProvider
    pub fn tenant_billing_provider<T: Tenant, B: tenancy::BillingProvider<T>>(mut self, provider: B) -> Self {
        self.checks.sets("tenant_billing_provider");
        self.tenancy.billing = Some(tenancy::TenantBilling::new::<T, B>(provider));
        self
    }

    /// Puts the billing page at `slug` under the tenant, `billing` unless set, as Filament's
    /// `tenantBillingRouteSlug`. The panel fails to boot when `slug` isn't one path segment of
    /// letters, digits, `-` and `_`, or is a resource's or a page's.
    pub fn tenant_billing_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("tenant_billing_route_slug");
        let slug = slug.into();
        if !is_segment(&slug) {
            self.checks.problem(format!(
                "the tenants' billing route slug `{slug}` isn't one path segment of letters, digits, `-` and `_`"
            ));
        }
        self.tenancy.billing_route_slug = slug;
        self
    }

    /// Requires a subscription of the tenant, as the billing provider tells it, before its pages
    /// and writes, as Filament's `requiresTenantSubscription`. An Inertia visit or a form's write
    /// under a tenant that isn't subscribed gets a `303` to the billing page with a toast, and a
    /// request that expects JSON a `402`, and nothing runs. The billing page, the logout, the
    /// user's and the tenant's profiles and the tenant menu's actions stay open.
    ///
    /// A resource with `#[halogen::resource(.., requires_tenant_subscription = false)]`, a schema
    /// page with `#[halogen::page(.., requires_tenant_subscription = false)]` and a custom page with
    /// `const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = Some(false)` stay open; with `true`, they
    /// require a subscription in a panel that doesn't. The panel fails to boot without a
    /// [`tenant_billing_provider`](Self::tenant_billing_provider).
    pub fn requires_tenant_subscription(mut self) -> Self {
        self.tenancy.requires_subscription = true;
        self
    }
}

/// Whether `segment` is one path segment of letters, digits, `-` and `_`.
pub(super) fn is_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
