---
title: Serve tenants on their own domains
description: Give each store a host, keep account routes on the application host and configure the session for both.
type: how-to
related:
  - tenancy/set-up
  - tenancy
  - testing/tenancy
  - deployment/deployment
prerequisites:
  - tenancy
filament: Tenancy
---

Serve Audio at `https://audio.shop.example.com/shops` and keep login at `https://shop.example.com/shops/login`. First [define the store and its membership](set-up.md).

## Set the tenant host pattern

Put `{tenant}` in one complete host label. The store's `RouteKeyName` returns `"slug"`, so the label for Audio comes from its slug.

::include[../../../go/examples/shop/docs/tenancy/domains/admin/panel.go#tenancy/domains/1]{meta='title="admin/panel.go"'}

The dashboard and resources answer on the store host. A path such as `/shops/audio` on the application host doesn't open that store. Unknown stores and stores outside the user's membership return `404`. Account and store registration links use the host in `APP_URL`.

In a panel request, `tenancy.URL(ctx, &store)` builds the absolute home URL. Visiting `/shops` on the application host leads to the member's default store. An Inertia visit gets a location response for the full document load across hosts.

## Share the session across intended hosts

Configure DNS and TLS for the application and stores. Use a shared cookie domain only when you control every host that receives it.

```dotenv {title=".env"}
APP_URL=https://shop.example.com
SESSION_DOMAIN=.shop.example.com
```

Set `Middleware: Hosts` in your application's `laravel.Options`. The explicit [trusted hosts](https://laravel.com/go/docs/0.x/middleware#trusting-hosts) replace the default list. Include the base host separately because the wildcard covers subdomains.

::include[../../../go/examples/shop/docs/tenancy/domains/bootstrap/hosts.go#tenancy/domains/3]{meta='title="bootstrap/hosts.go"'}

## Reject conflicting routing settings

Give `TenantDomain` a host without a scheme, port or path. An invalid pattern produces a diagnostic such as the following.

```text
its tenant domain "https://{tenant}.shop.example.com" isn't a host with one {tenant} label, such as {tenant}.example.com
```

Remove both `TenantSlugAttribute` and `TenantRoutePrefix` when switching to host routing. For example, keeping the prefix gives this error.

```text
halogen: the shops panel: it answers its tenants on their own hosts with TenantDomain, where TenantRoutePrefix has no path to shape: remove it
```

Use slugs that fit a host label. The switcher omits tenants whose keys cannot form a host. Test the default redirect, the store host, a non-member's visit and the login URL a guest receives.

## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Testing: [Test authorization](../testing/authorization.md)
