---
title: Tenant pages, domains and billing
description: Add a store switcher, register and edit stores, route each store to its own host and require subscriptions.
type: how-to
related:
  - users-and-access/tenancy
  - users-and-access/profile
  - test-and-deploy/test-actions
---

Use the tenant menu to switch between [stores](tenancy.md), open store settings and link to the storefront.

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/menu/panel.go#users-and-access/tenant-pages/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Store identity | `name`, `avatar_url`, `current_tenant_label` | `TenantName`, `TenantAvatarURL`, `CurrentTenantLabel` | Supplies the name, optional logo and optional line above the current store. |
| Menu items | `tenant_menu_items` | `TenantMenuItems` | Adds links and actions under the current store. |
| Switcher | `without_tenant_switcher` | `WithoutTenantSwitcher` | Hides other stores and keeps menu items. |
| Menu | `without_tenant_menu` | `WithoutTenantMenu` | Removes the entire menu. |
| Registration | `tenant_registration` | `TenantRegistration` | Opens a schema page outside the tenant path. |
| Settings | `tenant_profile` | `TenantProfile` | Adds a profile for the selected store. |
| Store host | `tenant_domain` | `TenantDomain` | Resolves the tenant from one host label. |
| Billing | `tenant_billing_provider` | `TenantBillingProvider` | Adds a billing page and menu item. |
| Billing path | `tenant_billing_route_slug` | `TenantBillingRouteSlug` | Replaces `billing` with a distinct path segment. |
| Subscription | `requires_tenant_subscription` | `RequiresTenantSubscription` | Checks the subscription before protected pages and writes. |

Use :rust[`MenuItem::new` for a link and `MenuItem::action`]:go[`navigation.NewMenuItem` for a link and `navigation.NewActionMenuItem`] for a panel action. :go[Use `schema.RenderHookTenantMenuBefore` and `schema.RenderHookTenantMenuAfter` for content around the menu.]

## Register a store

Generate the pages with `make:halogen-page` using `--tenant-registration` and `--tenant-profile` respectively. Supply `--model` when the page name doesn't identify the tenant model.

Check that the slug is unique and reject panel paths with :rust[`tenancy::is_reserved_slug`]:go[`tenancy.IsReservedSlug`]. Attach the creator before redirecting to :rust[`tenancy::url`]:go[`tenancy.URL`] so the first visit passes the membership check.

::include[../../rust/examples/shop/src/admin/pages/register_store.rs#users-and-access/tenant-pages/3]{meta='title="src/admin/pages/register_store.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/admin/register_store.go#users-and-access/tenant-pages/3]{meta='title="admin/register_store.go"'}

## Edit the selected store

Give the store profile its own update policy. Load the store from the selected tenant key when opening and saving the form.

::include[../../rust/examples/shop/src/admin/pages/edit_store_profile.rs#users-and-access/tenant-pages/5]{meta='title="src/admin/pages/edit_store_profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/admin/edit_store_profile.go#users-and-access/tenant-pages/5]{meta='title="admin/edit_store_profile.go"'}

Register both pages. Give the store profile a different slug from the user's [personal profile](profile.md).

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/admin/panel.go#users-and-access/tenant-pages/6]{meta='title="admin/panel.go"'}

## Domains

:::rust
Set `tenant_domain("{tenant}.shop.example.com")`. Use a bare host with one `{tenant}` label. The model's `#[model(route_key = "slug")]` makes Audio's orders available at `audio.shop.example.com/admin/orders`. Remove `tenant_route_prefix` and `tenant_slug_attribute` before boot.
:::

:::go
Set `TenantDomain("{tenant}.shop.example.com")`. Return `"slug"` from `RouteKeyName` to serve Audio at `https://audio.shop.example.com/shops`. Keep one `{tenant}` label and omit the scheme from the pattern. Remove `TenantRoutePrefix` and `TenantSlugAttribute`.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/domains-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/domains/admin/panel.go#users-and-access/tenant-pages/domains-1]{meta='title="admin/panel.go"'}

:::rust
Configure DNS and TLS for the store hosts. Login and account pages use the panel's `domain` or the host in `APP_URL`. Set `SESSION_DOMAIN=.shop.example.com` to share the session. In `Application::configure`, use `trust_hosts` to list the base host and permitted subdomains.
:::

:::go
Configure DNS and TLS for the stores. Set `APP_URL=https://shop.example.com` for account links and `SESSION_DOMAIN=.shop.example.com` for the session cookie. Set `Middleware: Hosts` in `laravel.Options`. Include the base host separately from the wildcard.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/domains-3]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/domains/bootstrap/hosts.go#users-and-access/tenant-pages/domains-3]{meta='title="bootstrap/hosts.go"'}

:::warning
Share the session cookie only across hosts you control.
:::

## Billing

:::rust
Implement `BillingProvider<Store>`. Return the portal response from `billing` and check the store's active subscription in `is_subscribed`.
:::

:::go
Implement `tenancy.BillingProvider[models.Store]`. Redirect to the portal in `Billing`. Query the store's subscription in `IsSubscribed` with the request context.
:::

::include[../../rust/examples/shop/src/billing.rs#users-and-access/tenant-pages/billing-1]{meta='title="src/billing.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/billing/subscriptions.go#users-and-access/tenant-pages/billing-1]{meta='title="billing/subscriptions.go"'}

:::rust
Register `Subscriptions` on the tenant panel. Add `requires_tenant_subscription()` to redirect unsubscribed users to billing with `303`. JSON requests get `402`. Billing, logout, both profiles and menu actions remain available.
:::

:::go
Pass the provider to `TenantBillingProvider` on the stores panel. Add `RequiresTenantSubscription()` to redirect unsubscribed users to billing with `303`. JSON requests get `402`. Billing, logout, both profiles and menu actions remain available.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/billing-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/admin/panel.go#users-and-access/tenant-pages/billing-2]{meta='title="admin/panel.go"'}

:::rust
The HTTP API answers `402` and an AI tool fails with `subscription_required`.

Override the default with `requires_tenant_subscription = false` or `true` on a resource or schema page. Custom pages use `REQUIRES_TENANT_SUBSCRIPTION`. An explicit setting requires a billing provider.
:::

:::go
The HTTP API answers `402` and an AI tool fails with `subscription_required`.

Override the default with `WithoutTenantSubscription` or `RequiresTenantSubscription` on a resource, schema page or custom page. Even an exemption requires a billing provider.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/billing-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/categories/categories.go#users-and-access/tenant-pages/billing-3]{meta='title="admin/categories.go"'}
