---
title: Multi-tenancy
description: Give each store its own tenant, scope resources to it, and carry its key into queued work.
type: how-to
related:
  - panels/tenant-pages
  - panels/tenant-domains
  - panels/tenant-billing
  - testing/tenancy
  - panels/multiple-panels
prerequisites:
  - panels
  - core-concepts/authorization
filament: Tenancy
---

Give each store a tenant so its team sees the records owned by the store selected in the URL.

Before you start: read [Authorization](../core-concepts/authorization.md). Tenant conditions narrow the records a resource's policy and query already allow.

## Give the panel tenants

Implement `Tenant` for the store and `HasTenants<Store>` for the user:

```rust,standalone_crate {title="src/models/store.rs"}
# use app::*;
use halogen::{HasTenants, Tenant};
use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::User;

/// A store of the shop, whose team belongs to it through the `store_user` table.
#[model(route_key = "slug")]
pub struct Store {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub logo: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Tenant for Store {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn avatar_url(&self) -> Option<String> {
        self.logo.clone()
    }
}

impl HasTenants<Store> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Store>> {
        let query = Store::query().order_by(Store::name.asc());
        if self.is_admin() {
            return query.get().await;
        }
        query.has_where(Store::users, User::id.eq(self.id)).get().await
    }

    async fn can_access_tenant(&self, store: &Store) -> laravel::Result<bool> {
        if self.is_admin() {
            return Ok(true);
        }
        Store::query()
            .has_where(Store::users, User::id.eq(self.id))
            .filter(Store::id.eq(store.id))
            .exists()
            .await
    }
}
# fn main() {}
```

`Tenant::name` labels the tenant menu. `avatar_url` supplies an image or falls back to initials; `current_tenant_label` optionally adds a line above the name. The panel reads the store's primary key from its `#[model]` declaration, with no other code of yours.

`HasTenants::tenants` lists the user's stores in menu order. `can_access_tenant` authorizes each identified store. `default_tenant` selects the landing store, using the first listed tenant by default. This example lets admins access every store and restricts staff by membership.

Select the model on the panel:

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
}
# fn main() {}
```

Tenant routes use `{panel}/{tenant}`, such as `/admin/audio/orders`. The tenant segment uses the model's route key, here `slug`. Resources, dashboards, schema and custom pages, clusters, uploads, global search and the user profile live under that tenant.

## Declare each resource's ownership

Model-backed resources must declare ownership or sharing. Otherwise boot reports:

```text
the `categories` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

| Ownership declaration | Scope and creation behavior |
|---|---|
| `tenant = Store, tenant_ownership_relationship = Coupon::store_id` | Filter by a non-optional tenant key and fill it on create |
| Ownership through a `#[belongs_to]` parent relation | Apply the parent's tenant-owned resource condition |
| Ownership through `Supplier::stores`, a `#[belongs_to_many]` tenant relation | Filter through a key-only pivot and attach created records |
| `without_tenant_scope` | Share records across tenants |

Declare store-owned coupons without exposing their ownership column in the form:

```rust,standalone_crate {title="src/admin/resources/coupons.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;

use crate::models::{Coupon, Store, User};

pub struct CouponPolicy;

#[policy]
impl CouponPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _coupon: &Coupon) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _coupon: &Coupon) -> bool {
        user.is_admin()
    }
}

#[halogen::resource(
    model = Coupon,
    policy = CouponPolicy,
    tenant = Store,
    tenant_ownership_relationship = Coupon::store_id,
    record_title_attribute = Coupon::code
)]
impl CouponResource {
    fn form(form: Form<Coupon>) -> Form<Coupon> {
        form.components((
            TextInput::new(Coupon::code).required().max_length(32).unique(),
            TextInput::new(Coupon::percent_off).required().min_value(1).max_value(100),
        ))
    }

    fn table(table: Table<Coupon>) -> Table<Coupon> {
        table.columns((
            TextColumn::new(Coupon::code).searchable(),
            TextColumn::new(Coupon::percent_off).suffix("%"),
        ))
    }
}
# fn main() {}
```

The request supplies `store_id`, whatever the submitted input holds. Shared categories instead opt out of tenant scope:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    without_tenant_scope, // [!code ++]
    simple,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}
# fn main() {}
```

A shared resource still applies its query hook. A [record store](../resources/record-stores.md) handles tenant access itself and needs neither declaration.

### What the compiler and the boot check refuse

Compilation rejects ownership keys of the wrong type, optional keys, pivot relations to another tenant model, incomplete ownership declarations and ownership combined with `without_tenant_scope`.

Boot checks reject form fields, editable or searchable columns and filters over the ownership column. They also reject ownership through a parent without its tenant-owned resource, ownership without panel tenants and ownership for a different tenant model.

[Serve tenants on their own domains](tenant-domains.md#own-records-through-a-join-table) shows pivot ownership and its restrictions.

## Keep values unique within a tenant

On column-owned resources, `unique()` checks only the tenant's records. Two stores can each use coupon code `WELCOME10`; a duplicate within one store fails. This avoids exposing another tenant's values through validation.

For application-wide uniqueness, use `rule(Rule::unique(Coupon::code))` explicitly; see [Validate input](../forms/validation.md). Parent-owned resources can't use `unique()` because their table has no tenant key for the check. Boot names the field and the parent relation. Use column ownership or an explicit rule.

## Find tenants by another column

Override route-key lookup and add a tenant prefix on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::{Store, User};
# use crate::policies::AdminPolicy;
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_slug_attribute(Store::slug)
        .tenant_route_prefix("store")
}
# fn main() {}
```

`tenant_slug_attribute(Store::slug)` produces a `{tenant:slug}` binding. `tenant_route_prefix("store")` produces `/admin/store/audio`, separating store slugs from panel routes. An attribute from another model fails boot, as do tenant options without `tenant::<T>()`.

## What happens under a tenant

After authentication and account gates, each tenant request follows this sequence:

1. `IdentifyTenant` resolves the tenant and checks `can_access_tenant`. Missing and inaccessible tenants both return `404`.
2. It puts the key in hidden request context and the model in request extensions.
3. `tenant_middleware` runs; see [Add middleware and change requests](middleware.md).
4. Any required [subscription check](tenant-billing.md) runs before the handler.
5. Generated resource queries apply ownership before your query hook. This covers lists, counts, record lookups, actions, exports, imports, search, relations and relationship options.
6. Creates and saves verify ownership after writing, inside the transaction. A record that escapes ownership causes rollback and `403`.

Panel-built URLs follow the current tenant, including navigation, breadcrumbs, home links and action redirects. `halogen::tenancy::url(&store)?` builds any store's home in the request's panel. Browser state is also scoped per user and tenant, keeping list queries and layouts separate when users switch.

## Read the tenant in your code

Read the typed tenant key in a hook, action, page or dispatched job:

```rust,standalone_crate {title="src/models/store.rs"}
# use app::*;
use crate::models::Store;

/// The store that the request's URL names, which the panel checked the user belongs to.
pub async fn current_store() -> laravel::Result<Store> {
    let key = halogen::tenancy::key::<Store>()?;
    Store::find(key).await?.ok_or_else(|| laravel::abort(404))
}
# fn main() {}
```

`request.extension::<Store>()` supplies the identified model to handlers. `key::<Store>()` fails without tenant context.

Resource scope doesn't change model queries. `Coupon::find` can reach every store. Filter direct queries by the key, or use `CouponResource::scoped_query(&user)?` for the resource's tenant and query restrictions. Use that scoped entry point for widgets, custom pages and badge counts too.

## Where a member lands

The panel root and login lead to the default tenant's home. That home uses the configured dashboard or `home_url_using` destination. Users without a tenant reach tenant registration if configured and authorized; otherwise they receive `403` with the catalog's `tenancy.waiting` message. [Tenant switching, registration and profile](tenant-pages.md) covers those pages.

Account gates and operations stay outside tenant routing: login, sign-up, email verification, second-factor setup, password confirmation, impersonation and the user's broadcast channel. Your `routes` and `authenticated_routes` also stay under the panel root.

## Run code outside a request

Halogen's queued actions, exports, imports and discussion notifications carry panel and tenant context. Laravel for Rust also passes hidden request context to your dispatched jobs, so they can read the same tenant key.

Console commands, scheduled tasks and direct calls without tenant context can't read tenant-owned records through resources. Direct model queries still run. Choose a store and filter those queries explicitly when iterating stores outside requests. Tests establish context with `app.halogen().tenant(&audio).scope(async || ..)`; see [Test tenant isolation](../testing/tenancy.md).

Tenant panels reject [guest access](../users-and-access/guest-access.md) at boot because guests have no membership.

:::note[Coming from Filament]
Tenant conditions belong to generated resource queries, not global model scopes. Application queries must use `scoped_query` or an explicit ownership filter.
:::

## See also

- How-to: [Require a subscription](tenant-billing.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
- Concept: [Security](../production/security.md)
