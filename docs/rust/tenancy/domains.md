---
title: "Serve tenants on their own domains"
description: Route each tenant through a host pattern, share the intended session and generate absolute tenant links.
type: how-to
related:
  - tenancy
  - panels/multiple-panels
  - tenancy/tenant-pages
  - testing/tenancy
  - deployment/deployment
prerequisites:
  - tenancy
filament: Tenancy
---

Serve Audio's orders at `audio.shop.example.com/admin/orders`. Keep the same [membership](set-up.md) and [record ownership](ownership.md) rules as a panel that identifies stores by path.

## Set the tenant host pattern

In `panel()`, register `Store` and give `Panel::tenant_domain` a host pattern with one complete `{tenant}` label.

::include[../../../rust/examples/shop/docs/tenancy/src/domains.rs#tenancy/domains/1]{meta='title="src/admin/mod.rs"'}

The label comes from the model route key. Set `#[model(route_key = "slug")]` on `Store` to use `audio`. Domain parameters take no separate binding column.

Tenant pages answer only on the matching host. A missing store or denied membership returns `404`. The path-based URL won't open the same page. Login and store registration stay on the panel domain or application host.

Use `halogen::tenancy::url(&store)?` for an absolute home URL. It keeps the scheme and port and inserts the store's key into the host. A host switch loads a full document. Inertia uses a location response to send users from the panel root to their default store.

## Share the session across intended hosts

For a login at `shop.example.com` and stores beneath it, give the session cookie a shared parent domain.

```dotenv {title=".env"}
SESSION_DOMAIN=.shop.example.com
```

Configure DNS and TLS for the hosts you serve. To supply an explicit trusted-host list, import `Application` and `ApplicationBuilder`. This `configure()` function returns the builder after registering the middleware settings.

::include[../../../rust/examples/shop/docs/tenancy/src/domains.rs#tenancy/domains/3]{meta='title="src/app.rs"'}

The list replaces the default. It permits `shop.example.com`, its subdomains and the separate application host `store.example.org`. The cookie above covers only the shop domain and its subdomains. Keep the login that shares that cookie on a covered host. Share cookies only across subdomains your application controls.

## Reject conflicting routing settings

Give the pattern one tenant label and no scheme, port, path or additional parameter. An invalid host fails boot.

```text
its tenant domain `https://{tenant}.shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

Remove both `tenant_route_prefix` and `tenant_slug_attribute` when you enable domain routing. The prefix conflict produces this diagnostic.

```text
its tenants answer on their own hosts, `{tenant}.shop.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

Keep `tenant::<Store>()` on the panel. Choose route keys that fit one host label. Halogen accepts ASCII letters, digits, hyphens and underscores and lowercases the label. It omits unrepresentable keys from the menu.

Test the account host, an authorized store, denied membership and absolute links back to login.

## See also

- **Explanation** [Tenant boundaries](index.md)
- **How-to** [Run several panels](../panels/multiple-panels.md)
- **Testing** [Test tenant isolation](../testing/tenancy.md)
