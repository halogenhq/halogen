---
title: Serve tenants on their own domains
description: Serve each store on its own host, share login cookies, and scope shared suppliers through tenant pivot ownership.
type: how-to
related:
  - panels/tenancy
  - panels/multiple-panels
  - panels/tenant-pages
  - testing/tenancy
  - production/deployment
prerequisites:
  - panels/tenancy
filament: Tenancy
---

Serve each store at a host such as `audio.shop.example.com/admin/orders`. Use pivot ownership to share suppliers between selected stores.

Before you start: give the panel tenants, as [Multi-tenancy](tenancy.md) does with Shop's `Store`.

## Give each tenant a host

`tenant_domain("{tenant}.shop.example.com")` answers each tenant on a host of its own, as Filament's `tenantDomain`. The routes under a tenant form a domain group of Laravel for Rust's routing, at the panel's path:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::{Store, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_domain("{tenant}.shop.example.com")
}
# fn main() {}
```

Tenant scoping and authorization also apply on tenant hosts. Domain routing adds these rules:

- **The host names the tenant.** Its `{tenant}` label is the tenant's route key. A domain parameter captures one label of the host and names no binding field, so the tenant model sets its route key, as `#[model(route_key = "slug")]` does, in place of the panel's `tenant_slug_attribute`. A store whose route key isn't one label of a host, made of letters, digits, `-` and `_`, has no host, and the tenant menu leaves it out.
- **It fails closed.** A host whose store doesn't exist, or that the user doesn't belong to, answers `404`, as a tenant's path does. A tenant's pages answer on its host alone, so `/admin/audio/orders` and `/admin/orders` on any other host answer `404` too.
- **The panel's own pages stay on the panel's host.** The login pages, the page that registers a tenant and the user's account answer on the panel's [domain](multiple-panels.md#mount-a-panel-on-a-domain) when it has one, and on `APP_URL`'s host otherwise. Every link to them from a tenant's host leads there, and the panel's own path leads to the default tenant's host.
- **The URLs name the host.** `halogen::tenancy::url(&store)?`, the tenant menu's other stores and every URL that the panel builds under a tenant lead to the tenant's host, with the scheme and the port of the panel's own URL. The tenant menu leads to another host with a full page load. The panel's own path sends an Inertia visit, such as the login's, to the default tenant's host through `inertia::location`, since a visit's request can't cross origins.

## Share the login between hosts

The login on the panel's host holds on the tenants' hosts once the session cookie reaches them. Set `SESSION_DOMAIN` to their parent domain, with its leading dot:

```dotenv {title=".env"}
SESSION_DOMAIN=.shop.example.com
```

In production, Laravel for Rust answers only the host of `APP_URL` and its subdomains, so with `APP_URL=https://shop.example.com` every store's host is answered. When `APP_URL` names another domain, such as the storefront's `https://store.example.org`, the panel's hosts join the application's [trusted hosts](https://laravel.com/rust/docs/0.x/middleware.md#trusting-hosts). The list replaces the default, so it names `APP_URL`'s host too:

```rust,standalone_crate {title="src/app.rs"}
# use app::*;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_middleware(|middleware, _| {
        middleware.trust_hosts([
            "store.example.org",
            "shop.example.com",
            "*.shop.example.com",
        ]);
    })
}
# fn main() {}
```

## What the boot check refuses

The panel fails to boot when the tenant domain isn't a host with one `{tenant}` label, such as one with a scheme, a port, a path or another parameter:

```text
its tenant domain `https://{tenant}.shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

It fails beside `tenant_slug_attribute` or `tenant_route_prefix`, which shape a path that the host has no use for:

```text
its tenants answer on their own hosts, `{tenant}.shop.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

And it fails without `tenant::<T>()`, as every tenant setting does.

In tests, `app.halogen().tenant(&audio)` reaches a tenant's host as it reaches a tenant's path, so the same test covers both (see [Test tenant isolation](../testing/tenancy.md)).

## Own records through a join table

Use a join table when selected stores share a record. For example, a supplier can deliver to two stores without appearing in every store:

```rust,standalone_crate {title="src/admin/resources/suppliers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;

use crate::models::{Store, Supplier, User};

pub struct SupplierPolicy;

#[policy]
impl SupplierPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _supplier: &Supplier) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _supplier: &Supplier) -> bool {
        user.is_admin()
    }
}

#[halogen::resource(
    model = Supplier,
    policy = SupplierPolicy,
    tenant = Store,
    tenant_ownership_relationship = Supplier::stores,
    record_title_attribute = Supplier::name
)]
impl SupplierResource {
    fn form(form: Form<Supplier>) -> Form<Supplier> {
        form.components((
            TextInput::new(Supplier::name).required().max_length(255),
            TextInput::new(Supplier::email).email().required(),
        ))
    }

    fn table(table: Table<Supplier>) -> Table<Supplier> {
        table.columns((
            TextColumn::new(Supplier::name).searchable(),
            TextColumn::new(Supplier::email),
        ))
    }
}
# fn main() {}
```

The resource keeps the suppliers that the join table links to the request's store, and a supplier linked to another store alone answers `404`. Creating a supplier attaches it to the request's store regardless of the input. Write an action or other application code to attach it to another store.

The join table holds the two keys and no columns of its own. A `#[belongs_to_many]` relation whose join table carries columns, such as each store's own terms with the supplier, doesn't compile as `tenant_ownership_relationship`, and the compiler's note names what the resource takes. A relation to another model than the tenants' doesn't compile either.

## See also

- How-to: [Multi-tenancy](tenancy.md)
- How-to: [Run several panels](multiple-panels.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
- How-to: [Deploy a panel](../production/deployment.md)
