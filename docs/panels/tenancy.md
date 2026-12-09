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

Run several stores from one panel. Staff switch between their stores in the tenant menu and see the records owned by the store in the URL.

Before you start: read [Authorization](../core-concepts/authorization.md), since a tenant narrows what a resource's query and policy already allow.

## Give the panel tenants

Use `Store` as the tenant, with its own coupons and staff. Implement `halogen::Tenant` on the store and `HasTenants<Store>` on the user:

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

halogen::columns!(Store);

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

`tenant::<Store>()` names the tenants' model on the panel:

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

The panel's pages then answer under `{panel}/{tenant}`, as `/admin/audio/orders`: its dashboards, resources, schema and custom pages, clusters, uploads and global search, and the user's profile. The tenant's segment is its route key, here its slug.

The two traits are Filament's tenancy contracts in Rust:

- **`Tenant`** is Filament's `HasName`, `HasAvatar` and `HasCurrentTenantLabel` in one trait. `name` is what the tenant menu shows. `avatar_url` is an image such as the store's logo, or `None` for its initials. `current_tenant_label` is a line above the current tenant's name, such as "Current store", or `None`. The model needs a `halogen::columns!` line, through which the panel reads its key.
- **`HasTenants<T>`** answers for a user. `tenants` lists those they belong to, in the order the menu shows them. `can_access_tenant` says whether they may open the panel under a tenant, here every store for an admin. `default_tenant` is where the panel's own path and the login lead them, the first of `tenants` unless you override it, as Filament's `HasDefaultTenant`.

## Declare each resource's ownership

Every model-backed resource declares whether tenants own or share its records. A missing declaration fails at boot:

```text
the `categories` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

Set `tenant` to the tenant model. `tenant_ownership_relationship` identifies how each record belongs to it:

| `tenant_ownership_relationship` | What it is | What the resource does |
|---|---|---|
| `Coupon::store_id` | A column of the tenant's key, never an `Option`, so every record has an owner | Keeps the records whose column holds the request's tenant's key, and writes that key into each record it creates, whatever the input says |
| A parent relation such as `OrderItem::order` | A `#[belongs_to]` relation to a parent record that a tenant owns | Keeps the records whose parent the request's tenant owns, by the condition of the parent's own tenant-owned resource |
| `Supplier::stores` | A `#[belongs_to_many]` relation to the tenants, whose join table holds no columns of its own | Keeps the records that the join table links to the request's tenant, and links each record it creates to that tenant |

Each store has its own coupons, so a coupon is owned by a column. The catalog's categories are the same for every store, so they are shared, as Filament's `$isScopedToTenant = false`:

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

Leave `store_id` out of the coupon form. Halogen writes it from the request's tenant. For a shared category tree, add `without_tenant_scope` to `CategoryResource`:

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

A shared resource uses its `query` under every tenant. A [resource over other data](../resources/record-stores.md) says neither and passes the check, since its store reads the tenant itself.

### What the compiler and the boot check refuse

The ownership is typed, so most mistakes don't compile:

- a column of another type than the tenant's key, such as an `Option<i64>`, which would let a record have no owner;
- a `#[belongs_to_many]` relation to another model than the tenants';
- `tenant` without `tenant_ownership_relationship`, or beside `without_tenant_scope`.

The boot check refuses the rest, naming the resource:

- a form field, an editable or searchable column, or a filter over what holds the tenant, since the panel already writes and filters it;
- a resource owned through a parent, when the panel has no tenant-owned resource of the parent's model whose condition it can keep to;
- a tenant-owned resource in a panel without tenants, or with tenants of another model.

The ownership through a join table, and what it takes of the table, is in [Serve tenants on their own domains](tenant-domains.md#own-records-through-a-join-table).

## Keep values unique within a tenant

A column-owned resource checks its `unique()` values among the tenant's records alone. The audio store and the home store may each have a coupon `WELCOME10`, and a second `WELCOME10` in the audio store fails validation. The answer "already taken" never tells one store what another holds. Filament scopes `unique` only with `scopedUnique()`; Halogen always scopes it, because a check across tenants leaks.

A value that must be unique across every tenant takes a rule of its own, `rule(Rule::unique(Coupon::code))` (see [Validate input](../forms/validation.md)).

A resource owned through a parent can't declare `unique()`, since its table holds no tenant to scope the check by. The boot report names the resource, the field and the parent relationship. Own the records by a tenant-key column, or check the value with an explicit rule.

## Find tenants by another column

The tenant's segment is its model's route key, as Laravel for Rust's route model binding finds a model. `tenant_slug_attribute(Store::slug)` finds tenants by another column, as Filament's `slugAttribute`, through the route `{panel}/{tenant:slug}`. `tenant_route_prefix("store")` puts every tenant under one more segment, `/admin/store/audio`, so that a tenant's slug never meets one of the panel's own paths:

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

A slug attribute that is a column of another model than the tenants' fails the boot, as does any tenant setting without `tenant::<T>()`.

## What happens under a tenant

Each request under a tenant goes through these steps once the user is logged in and has passed the panel's gates, a verified address and a second factor among them:

1. **`IdentifyTenant` finds the tenant.** A tenant that doesn't exist and one that `can_access_tenant` denies both answer `404`, as Filament's `IdentifyTenant` does, so a URL never tells a user which other stores exist.
2. **The tenant's key enters the request's hidden context**, where the resources' queries read it and the jobs that the request dispatches inherit it. Nothing in the request's input can change it.
3. **`tenant_middleware(..)` runs**, your middleware for the routes under a tenant, as Filament's `tenantMiddleware` (see [Add middleware and change requests](middleware.md)).
4. **The subscription is checked**, in a panel that [requires one](tenant-billing.md), before the page or the write.
5. **Every resource keeps to the tenant.** Its generated code adds the tenant's condition to each query, before your `query` hook: the list with its search, filters, tabs and counts, the record's pages, the actions, the exports and imports, the global search, the relation managers and every relationship field's options. Another tenant's record answers `404`.
6. **Every create and save checks what it wrote.** Inside its transaction, once it has written, the write checks that the request's tenant owns the record, and rolls back with a `403` otherwise.

Every URL that the panel builds follows the request's tenant: the navigation, the breadcrumbs, the logo's link home, a run's redirect, `OrderResource::url(page)` and a page's `url()`. `halogen::tenancy::url(&store)?` gives the home of any tenant in the request's panel. What the browser keeps for each user is kept for each tenant as well, such as a list's last search and its columns, so a user who switches stores never meets the other store's search.

## Read the tenant in your code

`halogen::tenancy::key::<Store>()?` gives the request's tenant's key to a resource's hooks, an action's handler, a page's `mount` and a listener, and to the jobs that the request dispatches. It fails where no tenant was identified, such as in a console command. Use the key to query the store:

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

A handler can also read the identified store with `request.extension::<Store>()`.

Tenant conditions live in resource queries, not on the model. Your queries and model finders such as `Coupon::find` can reach every tenant's rows. Scope them explicitly. `CouponResource::scoped_query(&user)?` gives the records that the user reaches through the resource, within the tenant and its `query`, for a navigation badge's count, a widget's query or a custom page's list.

## Where a member lands

The panel's own path, `/admin`, leads to the user's default tenant, and so does the login:

- **A member** goes to their default tenant's home, `/admin/audio`, which shows the panel's home page under that store: its home dashboard, or the URL that `home_url_using` gives the user.
- **A user who belongs to no tenant** goes to the page that registers one, when the panel has it and its policy lets them in (see [Tenant switching, registration and profile](tenant-pages.md)). Otherwise the panel answers `403` with its error page, whose message, `tenancy.waiting` in the panel's catalog, says that they belong to no tenant yet.

What belongs to the user rather than to a tenant stays under the panel's own path: the login pages, the sign-up, the email verification prompt, the second factor, the confirmation of a password, impersonation, the user's own broadcast channel, and your `routes` and `authenticated_routes`.

## Run code outside a request

Halogen's own queued work carries the panel and the tenant of the request that queued it, and enters them as it starts: a queued action's runs, a queued export's jobs and its file, an import's workflow and a discussion's notifications. The queries in that work keep to the tenant, and the URLs it builds, such as an export's download, lead under it. Laravel for Rust's queue hands your own job the hidden context of the request that dispatched it, so `halogen::tenancy::key` reads the same there as in the request.

Resource queries outside a tenant context cannot reach tenant-owned records: a console command, a scheduled task, or a test that calls a resource's methods itself. Direct model queries still run without a tenant context. A console command that works per store picks the store itself and filters its records by the ownership column. A test runs such code under a tenant with `app.halogen().tenant(&audio).scope(async || ..)` (see [Test tenant isolation](../testing/tenancy.md)).

A panel with tenants has no [guest access](../users-and-access/guest-access.md), since a guest belongs to no tenant, and the boot fails with both.

:::note[Coming from Filament]
There is no global scope on the model. The panel's resources keep to the tenant in their generated queries, and a query you write yourself narrows by `halogen::tenancy::key` or starts from `scoped_query`.
:::

## See also

- How-to: [Tenant switching, registration and profile](tenant-pages.md)
- How-to: [Require a subscription](tenant-billing.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
- Concept: [Security](../production/security.md)
