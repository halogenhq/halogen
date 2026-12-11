---
title: Serve tenants on their own domains
description: Serve each store on its own host, share login cookies, and scope shared suppliers through tenant pivot ownership.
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

Serve each store on its own host and use pivot ownership for records shared by selected stores.

Before you start: configure Shop's `Store` as a tenant using [Multi-tenancy](index.md).

## Give each tenant a host

Set a domain pattern containing one `{tenant}` label:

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

The store's model route key supplies that label. Use `#[model(route_key = "slug")]` on the tenant model. Domain parameters don't support a binding field, so `tenant_slug_attribute` doesn't apply. Keys must fit one host label using letters, digits, `-` and `_`; unrepresentable keys are omitted from the menu.

Tenant pages answer only on their host, at paths such as `audio.shop.example.com/admin/orders`. Missing tenants and denied membership return `404`. Path-based alternatives such as `/admin/audio/orders` don't provide another route into the tenant.

Login, registration and other panel-root account routes stay on the panel's [domain](../panels/multiple-panels.md#mount-a-panel-on-a-domain), or `APP_URL` when none is configured. Tenant links to those routes include that host.

Generated tenant URLs use the host pattern with the panel URL's scheme and port. `halogen::tenancy::url(&store)?` follows the same rule. Cross-host switching loads a full page. The panel root uses `inertia::location` when sending an Inertia visit to the default tenant's host.

## Share the login between hosts

Allow the session cookie to reach the panel and tenant hosts:

```dotenv {title=".env"}
SESSION_DOMAIN=.shop.example.com
```

With `APP_URL=https://shop.example.com`, production host checks permit that host and its subdomains. When the application uses another base domain, configure [trusted hosts](https://laravel.com/rust/docs/0.x/middleware#trusting-hosts):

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

This list replaces the default, so include the application's own host too.

## What the boot check refuses

Tenant domain patterns contain one `{tenant}` label and no scheme, port, path or other parameter. Invalid patterns fail boot:

```text
its tenant domain `https://{tenant}.shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

Combining host routing with `tenant_slug_attribute` or `tenant_route_prefix` also fails because those options configure path routing:

```text
its tenants answer on their own hosts, `{tenant}.shop.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

Every tenant setting requires `tenant::<T>()`. Tests use `app.halogen().tenant(&audio)` for either routing style; see [Test tenant isolation](../testing/tenancy.md).

## Own records through a join table

Use pivot ownership when a supplier belongs to selected stores:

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

The resource queries only suppliers attached to the current store. Other stores' suppliers return `404`. Creation attaches the supplier to the current store regardless of input. Additional memberships require your own action or application code.

The `#[belongs_to_many]` relation must target the tenant model and use a pivot containing only the two keys. A pivot with additional data, such as per-store supplier terms, fails compilation as `tenant_ownership_relationship`. Relations to another model fail too.

## See also

- How-to: [Run several panels](../panels/multiple-panels.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
- How-to: [Deploy a panel](../deployment/deployment.md)
