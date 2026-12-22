# Tenants

`Panel::tenant::<T>()` gives a panel tenants, where `T: Tenant` is a model and the user is `HasTenants<T>`. The code is in `rust/halogen/src/tenancy/`: `mod.rs`, `domain.rs`, `billing.rs` and `ownership.rs`, the rules of a resource's tenant column. `Tenancy<U>` erases `T` behind `Members<U>`, so the panel stays generic over its user and ID alone.

## Two groups of routes

The panel's logged-in group splits in two:

- **The panel's own path** keeps `GET /`, the password confirmation, OAuth's consent, the email change's and impersonation's links, the user's broadcast channel and `authenticated_routes`. Behind `IdentifyTenant`, which then sets the routing alone, it also serves `account_routes` and the page that registers a tenant.
- **The tenant's group** runs `IdentifyTenant` and the host's `tenant_middleware` after the gates. It holds the tenant's home, the logout, `PUT /locale`, the tenant's channels, the factors' management, the tenant menu's actions, the billing page and everything that `panel_pages` registers.

Its path is `Tenancy::route_path()`: `/{tenant}`, `/{tenant:slug}` with a slug attribute, or `/{prefix}/{tenant}`. With `Panel::tenant_domain` it is a `route.domain(..)` group at the panel's path instead.

The guest pages, the verification prompt, the multi-factor challenge and `Panel::routes` never move under a tenant. A panel with tenants has no guest access, which the boot refuses.

## Identifying the tenant

`IdentifyTenant` (`http/middleware/identify_tenant.rs`) finds the record with `request.model::<T>("tenant")`, which follows the route's `{tenant:slug}` field. It answers `404` when the record doesn't exist or `can_access_tenant` denies it. Then it keeps:

- the tenant's key, name, segment and avatar, and the panel's `Routing`, in the hidden context;
- the record in the request's extensions, where billing reads it.

Host code reads the key with `halogen::tenancy::key::<T>()`, builds a tenant's home with `tenancy::url(&tenant)`, and asks `tenancy::is_reserved_slug` before it registers a slug.

`share` runs before `IdentifyTenant`. A shared prop that depends on the tenant, such as `panel.path`, `panel.tenant` or `panel.homeUrl`, is a closure.

## URLs follow the tenant

| Call | Gives |
|---|---|
| `AnyPanel::url(path)` | The path under the request's tenant, or the panel's own without one |
| `AnyPanel::root_url(path)` | The panel's own path, for the guest pages and the account |
| `AnyPanel::tenant_url(segment, path)` | The path under a given tenant |
| `AnyPanel::base_path()` | Where the navigation, the menus and the clusters start |
| `tenancy::route_params_in::<W>()` | The `tenant` parameter for `url::route`, as a page's `url_in::<W>()` passes it |
| `tenancy::switch_path(..)` | The current page's counterpart under another tenant |

A handler's `Params<Segments<T>>` drops the `tenant` parameter. laravel-rust's tuple `Params` refuses a route with more parameters than the tuple.

## Tenant domains

- A domain parameter captures one label of the host, lowercased, and names no binding field (laravel-rust-http's `routing/domain.rs`). The tenant is found by its model's route key, and the boot refuses a slug attribute or a route prefix beside a tenant domain.
- A route with a domain beats one without, whatever their order (`routing/dispatch.rs`). On a tenant's host, `/{resource}` would answer the panel's own `/login`, so every link to the panel's own pages is absolute, on its `domain` or `APP_URL`'s host.
- An Inertia visit can't follow a redirect to another origin. `AnyPanel::redirect_to_own_page` and the home answer with `inertia::location`.

## Where a member lands

- **The panel's own path** (`dashboard::show`) redirects to the user's default tenant (`HasTenants::default_tenant`), else to the page that registers a tenant when the user may open it. Otherwise it answers a `403` whose message, `tenancy.waiting`, says that someone has to add them.
- **The tenant's home** (`dashboard::home`) shows the panel's home dashboard, or without one goes to `home_url_for(user)`.
- **`Panel::home_url(url)`** is a fixed URL and `Panel::home_url_with(|user| ..)` one for the user, resolved under the request's tenant. Neither applies outside a tenant.

## Billing

`Panel::tenant_billing_provider(provider)` takes the host's `BillingProvider<T>` (`tenancy/billing.rs`). Halogen bundles no payment client (D44).

- The billing route answers with the provider's response, and turns its redirect into `inertia::location` for an Inertia visit.
- `RequireTenantSubscription` (`http/middleware/require_tenant_subscription.rs`) guards routes as they register, through `Subscription` and `guarded` in `http/routes/mod.rs`:
  - the home, the activity page and the global search when the panel `requires_tenant_subscription()`;
  - a page by its `REQUIRES_TENANT_SUBSCRIPTION`, or else the panel's setting, but the user's and the tenant's profiles;
  - the resources' routes, the signed links and the clusters' prefixes per request, by every resource that the route reaches, such as a relation manager's related one.
- It never guards the billing page, the logout, the locale, `account_routes`, the factors' management or the tenant menu's actions.
- A refused request gets `402` when it expects JSON, and otherwise a toast and a `303` to the billing page.
