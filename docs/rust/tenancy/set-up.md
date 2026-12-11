---
title: "Set up a tenant-aware panel"
description: Register the tenant model and membership checks, choose tenant URL lookup and configure the landing destination.
type: how-to
related:
  - tenancy/ownership
  - tenancy/tenant-pages
  - tenancy/domains
  - testing/tenancy
prerequisites:
  - tenancy
  - concepts/authorization
filament: Tenancy
---

Let users select a store and keep its key available throughout each tenant request. Read [Tenant boundaries](index.md) and [panel admission](../users-and-access/panel-access.md) first.

## Define the tenant and membership

A model implements `Tenant`; the user implements `HasTenants<T>`:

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

`name` labels the menu. `avatar_url` and `current_tenant_label` add optional identity details. The model supplies its primary key and route key.

`tenants` lists reachable stores in menu order; `can_access_tenant` checks the identified store on each request. `default_tenant` uses the first listed store unless overridden. Keep its result consistent with membership.

## Register the tenant model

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

The panel serves resources, dashboards, clusters, schema and custom pages under `{panel}/{tenant}`. Each model-backed resource also needs an [ownership declaration](ownership.md); selecting a tenant model alone doesn't decide record ownership.

## Choose the URL key

The model's route key supplies the default segment. Override path lookup and add a prefix when needed:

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

`tenant_slug_attribute` must name a column of the tenant model. `tenant_route_prefix("store")` separates tenant names from panel-root paths. Both require configured tenants; domain routing uses the model route key instead.

## Choose where members land

The panel root and successful login lead to the user's default tenant home. That home can be a dashboard or `home_url_with` destination. A user without a store reaches the authorized tenant-registration page when one is configured. Otherwise the panel answers `403` using `tenancy.waiting`.

Login, sign-up, verification, MFA, password confirmation, impersonation and user broadcast channels remain at the panel root. Application `routes` and `authenticated_routes` remain there too. User profile links within the tenant follow the selected context.

## Read the selected store

Application code can read the typed key:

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

A handler can also read `request.extension::<Store>()`. `key::<Store>()` fails without matching tenant context. Use it after identification, including in `tenant_middleware`, rather than in account routes outside a tenant.

## Check registration failures

Tenant settings without a tenant model fail boot, as does a lookup column belonging to another model. Tenant panels reject guest access because a guest has no membership. Test default landing, an account without a store, missing tenants and denied membership.


## See also

- How-to: [Assign record ownership](ownership.md)
- How-to: [Switch and manage tenants](tenant-pages.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
