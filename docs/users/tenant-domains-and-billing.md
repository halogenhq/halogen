---
title: Tenant Domains & Billing
description: Let users open and edit their stores, give each store its own domain, and ask it to subscribe.
type: how-to
related:
  - users/tenancy
  - users/profile
  - panels/navigation
  - testing/actions-and-accounts
---

## Introduction

Once your panel has [tenants](tenancy.md), such as the stores of our shop, a menu shows the current store and lets users switch to another. You may add your own links to it using the :rust[`tenant_menu_items`]:go[`TenantMenuItems`]:php[`tenantMenuItems`] method. Create each link with :rust[`MenuItem::new`]:go[`navigation.NewMenuItem`]:php[`MenuItem::make`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/menu/panel.go#users-and-access/tenant-pages/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

This page shows what else you may offer around a store: a page to open one, a page to edit it, its own domain, and a subscription.

## The tenant menu

When a user switches to another store, they stay on the same page. If they were looking at a single record, they go to its list instead, as the record belongs to the first store.

### Running an action from the menu

An item may also run a [panel action](../actions/index.md), such as one that refreshes the storefront. Create it with :rust[`MenuItem::action`]:go[`navigation.NewActionMenuItem`]:php[`MenuItem::action`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/menu-action]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/menu/action.go#users-and-access/tenant-pages/menu-action]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/menu-action]{meta='title="app/Providers/AdminPanelProvider.php"'}

Users who may not run the action don't see it. Two actions in this menu can't have the same name, and a link always needs an address.

To show your own component around the menu, use the [render hooks](../customization/render-hooks.md) :rust[`TenantMenuBefore` and `TenantMenuAfter`]:go[`schema.RenderHookTenantMenuBefore` and `schema.RenderHookTenantMenuAfter`]:php[`RenderHook::TenantMenuBefore` and `RenderHook::TenantMenuAfter`]. To show it inside, use :rust[`TenantMenuItemsBefore` and `TenantMenuItemsAfter`]:go[`schema.RenderHookTenantMenuItemsBefore` and `schema.RenderHookTenantMenuItemsAfter`]:php[`RenderHook::TenantMenuItemsBefore` and `RenderHook::TenantMenuItemsAfter`].

### Labelling the current store

You may show a short line above the store's name by adding a :rust[`current_tenant_label`]:go[`CurrentTenantLabel`]:php[`currentTenantLabel`] method to your store:php[, which implements `HasCurrentTenantLabel`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/current-tenant-label]{meta='title="src/models/store.rs"'}

::include[../../go/examples/shop/models/store.go#users-and-access/tenant-pages/current-tenant-label]{meta='title="models/store.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Labelled/Store.php#users-and-access/tenant-pages/current-tenant-label]{meta='title="app/Models/Store.php"'}

### Hiding the other stores

If your users shouldn't switch from this menu, use :rust[`without_tenant_switcher`]:go[`WithoutTenantSwitcher`]:php[`withoutTenantSwitcher`]. The menu keeps the current store and your own items:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/without-tenant-switcher]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/menu/switcher.go#users-and-access/tenant-pages/without-tenant-switcher]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/without-tenant-switcher]{meta='title="app/Providers/AdminPanelProvider.php"'}

To remove the whole menu, use :rust[`without_tenant_menu`]:go[`WithoutTenantMenu`]:php[`withoutTenantMenu`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/without-tenant-menu]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/menu/without_menu.go#users-and-access/tenant-pages/without-tenant-menu]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/without-tenant-menu]{meta='title="app/Providers/AdminPanelProvider.php"'}

Neither method takes access away. A user may still open their other stores by address.

## Opening a new store [#register-a-store]

You may let users open a store themselves. Create the page with this command:

:::rust
```sh
cargo run -- make:halogen-page RegisterStore --tenant-registration
```
:::

:::go
```sh
laravel make:halogen-page RegisterStore --tenant-registration
```
:::

:::php
```sh
php artisan make:halogen-page RegisterStore --tenant-registration
```
:::

:rust[If Halogen can't tell the model from the page's name, add `--model=Store`.]:go[If Halogen can't tell the model from the page's name, add `--model=Store`.]:php[If your panel has no tenant yet, add `--model=Store`.] Then write the form, and save the store:

::include[../../rust/examples/shop/src/admin/pages/register_store.rs#users-and-access/tenant-pages/3]{meta='title="src/admin/pages/register_store.rs" preview="A form with a Name field and a Slug field, both required."'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/admin/register_store.go#users-and-access/tenant-pages/3]{meta='title="admin/register_store.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Pages/RegisterStorePage.php#users-and-access/tenant-pages/3]{meta='title="app/Admin/Pages/RegisterStorePage.php"'}

::include[../../php/examples/shop/docs/app/Tenancy/Pages/RegisterStoreData.php#users-and-access/tenant-pages/3]{meta='title="app/Admin/Pages/RegisterStoreData.php"'}

This page is outside any store, at :rust[`/admin/new`]:go[`/shops/new`]:php[`/admin/new`] in this example. :rust[Three]:go[Three]:php[Four] things matter on it:

- The slug becomes part of the address, so it must be unique. This form only accepts small letters, digits and dashes.
- The panel uses some words for addresses of its own, such as `new` and `login`. :rust[`tenancy::is_reserved_slug` tells you whether a slug is one of them. It doesn't know the slugs of your own pages.]:go[`tenancy.IsReservedSlug` tells you whether a slug is one of them. It doesn't know the slugs of your own pages.]:php[The `ReservedSlug` rule refuses them, whatever their capitals. You may pass it a message of your own.]
:php[- The ability, `create-store` here, decides who may open a store. Define it with [Laravel's gate](index.md#panel-access). Until you do, nobody may.]
- Add the user to the store before you send them there with :rust[`tenancy::url`]:go[`tenancy.URL`]:php[`CurrentTenant::url`]. Otherwise they get a `404`.

## Editing the current store

The page that edits a store works the same way. Create it with `--tenant-profile`, and load the store that the user is working in:

::include[../../rust/examples/shop/src/admin/pages/edit_store_profile.rs#users-and-access/tenant-pages/5]{meta='title="src/admin/pages/edit_store_profile.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/admin/edit_store_profile.go#users-and-access/tenant-pages/5]{meta='title="admin/edit_store_profile.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Pages/EditStoreProfilePage.php#users-and-access/tenant-pages/5]{meta='title="app/Admin/Pages/EditStoreProfilePage.php"'}

### Adding both pages to the panel

Register the pages using :rust[`tenant_registration`]:go[`TenantRegistration`]:php[`tenantRegistration`] and :rust[`tenant_profile`]:go[`TenantProfile`]:php[`tenantProfile`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/admin/panel.go#users-and-access/tenant-pages/6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/6]{meta='title="app/Providers/AdminPanelProvider.php"'}

The tenant menu links to them, for the users that each page's own rule allows. They don't appear in the sidebar. Give the store's page another slug than the user's [profile](profile.md).

## Giving each store a domain [#domains]

Instead of putting the store in the path, you may give each one its own address, such as `audio.shop.example.com`. Pass the pattern to :rust[`tenant_domain`]:go[`TenantDomain`]:php[`tenantDomain`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/domains-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/domains/admin/panel.go#users-and-access/tenant-pages/domains-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/domains-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

The pattern is a host with at least two parts, without `https://` or a port. One whole part must be `{tenant}`, so `shop-{tenant}.example.com` doesn't work. Halogen replaces it with the store's route key. This means that you can't also use :rust[`tenant_slug_attribute` or `tenant_route_prefix`]:go[`TenantSlugAttribute` or `TenantRoutePrefix`]:php[`tenantRoutePrefix` or choose another column for the address].

Write each store's route key in lowercase letters, digits and hyphens, since it becomes part of a host.:php[ A store with another key, such as `Audio`, has no address, so nobody can open it in the panel.]

You then need to prepare your server:

- Point the DNS of every store to your application, and serve them over TLS.
- Set `APP_URL` to the main address, such as `https://shop.example.com`. The login page and the page that opens a store stay there:rust[, unless the panel has a `domain` of its own]:php[, unless the panel has a `domain` of its own].
- Set `SESSION_DOMAIN` to `.shop.example.com`, so a user stays logged in on every store.

:rust[Your application also refuses hosts that it doesn't know. The main host isn't part of the wildcard, so list both of them:]:go[Your application also refuses hosts that it doesn't know. The main host isn't part of the wildcard, so list both of them:]:php[Your application should also refuse hosts that it doesn't know. Write a pattern that matches the main host and the stores:]

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/domains-3]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/domains/bootstrap/hosts.go#users-and-access/tenant-pages/domains-3]{meta='title="bootstrap/hosts.go"'}

::include[../../php/examples/shop/docs/bootstrap/hosts.php#users-and-access/tenant-pages/domains-3]{meta='title="bootstrap/app.php"'}

:go[Pass this function to your application as the `Middleware` of `laravel.Options`.]

:::warning
Only share the session cookie between hosts that you control.
:::

## Asking for a subscription [#billing]

### Adding a billing page

If your stores pay to use the panel, write a billing provider. It sends users to your payment service, and says whether their store has an active subscription:

::include[../../rust/examples/shop/src/billing.rs#users-and-access/tenant-pages/billing-1]{meta='title="src/billing.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/billing/subscriptions.go#users-and-access/tenant-pages/billing-1]{meta='title="billing/subscriptions.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Billing/Subscriptions.php#users-and-access/tenant-pages/billing-1]{meta='title="app/Billing/Subscriptions.php"'}

Halogen calls the :rust[`billing`]:go[`Billing`]:php[`billing`] method when a user opens the billing page. It calls :rust[`is_subscribed`]:go[`IsSubscribed`]:php[`isSubscribed`] before it opens a page that needs a subscription.

Pass the provider to the panel using :rust[`tenant_billing_provider`]:go[`TenantBillingProvider`]:php[`tenantBillingProvider`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/billing-page]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/admin/billing_page.go#users-and-access/tenant-pages/billing-page]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/billing-page]{meta='title="app/Providers/AdminPanelProvider.php"'}

The tenant menu then has a **Billing** item. The page is at `billing` under the store's address, and you may change that using :rust[`tenant_billing_route_slug`]:go[`TenantBillingRouteSlug`]:php[`tenantBillingRouteSlug`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/billing-slug]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/admin/billing_slug.go#users-and-access/tenant-pages/billing-slug]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/billing-slug]{meta='title="app/Providers/AdminPanelProvider.php"'}

Use a single word that no page or resource uses yet.

### Closing the panel until a store pays

By default, a store may use the panel without a subscription. To change that, use :rust[`requires_tenant_subscription`]:go[`RequiresTenantSubscription`]:php[`requiresTenantSubscription`]:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/billing-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/admin/panel.go#users-and-access/tenant-pages/billing-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Snippets.php#users-and-access/tenant-pages/billing-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A user of a store that hasn't paid goes to the billing page, through a `303` redirect and with a message that says why. A JSON request gets a `402`. The same is true when they save or run an action.:rust[ The [HTTP API](../ai-and-api/http-api.md) answers with a `402`, and a tool of the [MCP server](../ai-and-api/mcp-server.md) or the assistant gives the error `subscription_required`.]:go[ The [HTTP API](../ai-and-api/http-api.md) answers with a `402`, and a tool of the [MCP server](../ai-and-api/mcp-server.md) or the assistant gives the error `subscription_required`.]:php[ The [HTTP API](../ai-and-api/http-api.md) answers with a `402`, and a tool of the [MCP server](../ai-and-api/mcp-server.md) gives the error `subscription_required`.] The billing page, logout, both profiles and the actions of the tenant menu stay open.

### Choosing which pages need it

A resource or a page may decide for itself. In this example, :rust[`requires_tenant_subscription = false`]:go[`WithoutTenantSubscription`]:php[returning `false` from `requiresTenantSubscription`] keeps the categories open to every store:

::include[../../rust/examples/shop/docs/users-and-access/src/tenant_pages.rs#users-and-access/tenant-pages/billing-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/users-and-access/tenant-pages/billing/categories/categories.go#users-and-access/tenant-pages/billing-3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tenancy/Billing/CategoryResource.php#users-and-access/tenant-pages/billing-3]{meta='title="app/Admin/CategoryResource.php"'}

:::rust
To sell only some pages, leave the panel open and write `requires_tenant_subscription = true` on those. A page with your own component uses the `REQUIRES_TENANT_SUBSCRIPTION` constant instead.
:::

:::go
To sell only some pages, leave the panel open and call `RequiresTenantSubscription` on those. A resource, a page with a form and a page with your own component all have both methods.
:::

:::php
To sell only some pages, leave the panel open and return `true` on those. A page has the same method. If it returns `null`, the panel decides.
:::

As soon as one of them says yes or no, the panel needs a billing provider.

## Available methods

These belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Menu items | `tenant_menu_items` | `TenantMenuItems` | `tenantMenuItems` | Add links and actions to the tenant menu. |
| Menu | `without_tenant_switcher`, `without_tenant_menu` | `WithoutTenantSwitcher`, `WithoutTenantMenu` | `withoutTenantSwitcher`, `withoutTenantMenu` | Hide the other tenants, or the whole menu. |
| Pages | `tenant_registration`, `tenant_profile` | `TenantRegistration`, `TenantProfile` | `tenantRegistration`, `tenantProfile` | Let users open a tenant and edit it. |
| Domain | `tenant_domain` | `TenantDomain` | `tenantDomain` | Give each tenant its own host. |
| Billing page | `tenant_billing_provider`, `tenant_billing_route_slug` | `TenantBillingProvider`, `TenantBillingRouteSlug` | `tenantBillingProvider`, `tenantBillingRouteSlug` | Add the page and choose its address. |
| Subscription | `requires_tenant_subscription` | `RequiresTenantSubscription` | `requiresTenantSubscription` | Close the panel until a tenant pays. |

These belong to your own code:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Label | `current_tenant_label` | `CurrentTenantLabel` | `currentTenantLabel` | Show a line above the tenant's name. |
| Billing | `billing`, `is_subscribed` | `Billing`, `IsSubscribed` | `billing`, `isSubscribed` | Answer the billing page, and say who has paid. |
| Reserved words | `tenancy::is_reserved_slug` | `tenancy.IsReservedSlug` | `ReservedSlug` | Check a slug against the words that the panel uses. |
| One page | `requires_tenant_subscription` | `RequiresTenantSubscription`, `WithoutTenantSubscription` | `requiresTenantSubscription` | Decide for one resource or page. |
