# Tenancy

Keep the records of each store, team or company apart in one panel, and let users switch between them.

## Introduction

One panel may serve several groups that must not see each other's records. Our shop may have several stores, for example, each with its own team and its own coupons. In Halogen, each of these groups is a tenant.

You tell the panel which model is the tenant using the `tenant` method:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
```

Every page then belongs to one store, and has the store in its address, such as `/admin/audio/orders`. A menu lets the user switch to another store.

All stores share one database. Halogen tells their records apart by the [store that owns each one](#ownership), and doesn't give a store a database of its own.

## Setting up the models

Implement `Tenant` on the store, which gives it a name and a logo. Then implement `HasTenants` on the user, which says which stores they may open. This example keeps the members of each store in a `store_user` table:

```rs title="src/models/store.rs"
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
        query
            .has_where(Store::users, User::id.eq(self.id))
            .get()
            .await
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
```

- `name` and `avatar_url` are what the menu shows. The logo is optional.
- `tenants` lists the user's stores, in the order of the menu.
- `can_access_tenant` says whether the user may open one store. Halogen asks on every request, so a bookmark stops working once a user leaves the store.

In this example, an admin may open every store without being a member.

The store's address comes from the model's route key, which is its slug here. Give the slug a unique index.

### Choosing the first store

After login, the panel opens the first store of the list. You may open another one with a `default_tenant` method on the user, beside the ones above. This example opens the oldest store:

```rs title="src/models/store.rs"
async fn default_tenant(&self) -> laravel::Result<Option<Store>> {
    let stores = HasTenants::<Store>::tenants(self).await?;
    Ok(stores.into_iter().min_by_key(|store| store.created_at))
}
```



A user without any store goes to the page that [opens a store](tenant-domains-and-billing.md#register-a-store), if your panel has it and they may use it. Otherwise they get a `403`.

### Choosing the first page

Inside a store, the user first sees the [dashboard](../widgets/dashboards.md). To send them to another page, such as the orders of that store, pass a function to the panel's `home_url_with` method. [Panels](../panels/index.md) shows an example.

### Changing the address

If your model's route key is its ID, the address shows the ID. You may choose another column using `tenant_slug_attribute`, such as the slug.

To put a word in front of the store, use `tenant_route_prefix`. With this example, the address becomes `/admin/store/audio`:

```rs title="src/admin/mod.rs"
.tenant::<Store>()
.tenant_slug_attribute(Store::slug)
.tenant_route_prefix("store")
```

The prefix is a single word of letters, digits, dashes and underscores.

The login page, the page that [opens a store](tenant-domains-and-billing.md#register-a-store) and the [routes you add yourself](../panels/index.md) stay outside the store's address. The user's [profile](profile.md) is inside it, like the other pages.

You may also give each store [its own domain](tenant-domains-and-billing.md#domains).

## Reading the current store

Your own code often needs the store that the user is working in. You may load it from its key:

```rs title="src/models/store.rs"
use crate::models::Store;

/// The store that the request's URL names, which the panel checked the user belongs
/// to.
pub async fn current_store() -> laravel::Result<Store> {
    Store::find_or_fail(halogen::tenancy::key::<Store>()?).await
}
```

`tenancy::key` fails outside a store's page. If your code may also run elsewhere, use `tenancy::key_as::<i64>()`, which returns `None` there, or if the key has another type. In a handler, `request.extension::<Store>()` gives you the loaded store.

To get the address of a store in the panel, use `tenancy::url`. If you only need a text that identifies the store, such as in a log, use `tenancy::id()`.

If you write a [plugin](../plugins/build-a-plugin.md), you may not know whether the panel has tenants. Ask its `has_tenancy()`, and get the type of the model from `tenant_model()`.

A store that doesn't exist and a store that the user may not open both answer with a `404`.

### Running code on each request

You may run a middleware once the store is known, using the `tenant_middleware` method. This one adds the store to every line of the log:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen_react::React;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::{Store, User};
use crate::policies::AdminPolicy;

#[middleware]
pub async fn log_store(request: Request, next: Next) -> Response {
    if let Some(store) = request.extension::<Store>() {
        laravel::context::add("store", store.slug.clone());
    }
    next.run(request).await
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_middleware(log_store)
}
```

It runs after Halogen has checked that the user may open the store. The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) don't run it, so don't use it to decide who may do what.

## Saying who owns the records

Each resource with a model must say how its records belong to a store. If one doesn't, the panel fails to boot, so you can't forget it.

A user never reaches a record of another store. This is true for lists, searches, selects and saves. Your [own queries](#working-outside-a-request) are the exception. A list of records that the stores share shows, counts and totals the related records of the current store alone.

### By a column

The simplest way is a column with the store's key, such as `store_id`. Pass it to the resource as its `tenant_ownership_relationship`:

```rs title="src/admin/resources/coupons.rs"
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
impl halogen::ResourceHooks for CouponResource {
    fn form(form: Form<Coupon>) -> Form<Coupon> {
        form.components((
            TextInput::new(Coupon::code)
                .required()
                .max_length(32)
                .unique(),
            TextInput::new(Coupon::percent_off)
                .required()
                .min_value(1)
                .max_value(100),
        ))
    }

    fn table(table: Table<Coupon>) -> Table<Coupon> {
        table.columns((
            TextColumn::new(Coupon::code).searchable(),
            TextColumn::new(Coupon::percent_off).suffix("%"),
        ))
    }
}
```

Halogen fills the column when a user creates a coupon. The user can't choose it, so the panel fails to boot if a form field, a filter, or a searchable or editable column uses it.

### Through a parent

Some records have no column of their own. When a customer uses a coupon, that use belongs to the coupon, and the coupon belongs to the store. In this case, pass the relationship to the parent:

```rs title="src/admin/resources/redemptions.rs"
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::Store;

#[halogen::resource(
    model = Redemption,
    policy = RedemptionPolicy,
    tenant = Store,
    tenant_ownership_relationship = Redemption::coupon
)]
impl halogen::ResourceHooks for RedemptionResource {
    fn form(form: Form<Redemption>) -> Form<Redemption> {
        form.components((
            Select::relationship(Redemption::coupon_id, Coupon::code).required(),
            TextInput::new(Redemption::customer_email)
                .email()
                .required(),
        ))
    }

    fn table(table: Table<Redemption>) -> Table<Redemption> {
        table.columns([TextColumn::new(Redemption::customer_email)])
    }
}
```

The parent needs a resource in the same panel, which says who owns it.

### By several stores

A supplier may deliver to two of your stores, but not to the third. If a join table links the records to the stores, pass that relationship:

```rs title="src/admin/resources/suppliers.rs"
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
impl halogen::ResourceHooks for SupplierResource {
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
```

Halogen links a supplier that a user creates to the current store. If your own `create_record` already linked it, Halogen doesn't do it again.

### By every store

If all stores share the same records, such as the categories, say so using `without_tenant_scope`:

```rs title="src/admin/resources/categories.rs"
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
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required()])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name)])
    }
}
```

:::warning
Every store then sees and changes the same records. The resource's policy and query still apply.
:::

### From another service

A resource that [reads from another service](../resources/custom-data-sources.md) has no query for Halogen to limit. Read the current store's key in your code, and only return its records.

## Checking unique values

Two stores may both have a coupon named `WELCOME10`. The `unique` rule of a field only looks at the current store, also in the form of a [relation manager](../resources/managing-relationships.md). Match it in your database, with a unique index on `store_id` and `code` together.

The rule also works for records that belong to several stores. It then looks at the records of the current store.

It doesn't work for records that belong to a store through a parent, and the panel fails to boot. Write a `Rule::unique` with your own conditions, or add a column for the store.

## Working outside a request

A queued action, an import or an export remembers the store it was started from. So does a job that your own code dispatches from a page.

A command or a scheduled task has no store. Enter each store using the panel's `in_tenant` method:

```rs title="src/console/coupon_counts.rs"
use crate::models::{Store, User};

/// Counts the coupons that `user` sees in each store, by the store's slug.
pub async fn coupon_counts(user: &User) -> laravel::Result<Vec<(String, u64)>> {
    let panel = halogen::panel::<User>().await?;
    let mut counts = Vec::new();
    for store in Store::query().get().await? {
        let coupons = panel
            .in_tenant(&store, async || {
                CouponResource::scoped_query(user)?.count().await
            })
            .await?;
        counts.push((store.slug, coupons));
    }
    Ok(counts)
}
```

:::warning
A query on your model isn't limited to the current store, also inside the panel. Start from the resource's [scoped query](authorization.md#reuse-the-scope-in-your-own-code) instead.
:::

`halogen::panel` returns the first panel of these users. If the stores belong to another one, get it by its ID, as in `laravel::resolve::<Panel<User, Warehouse>>().await?`.

Enter one store after the other. `in_tenant` fails if your code is in a store already, also in one that you entered at the same time. Wait for each task that you spawn inside it, because the task shares the store.

In a test, you may enter a store with `.tenant(&store).scope(async || ..)`.

[Testing Actions & Accounts](../testing/actions-and-accounts.md) shows how to check that one store can't reach the records of another.

A panel with tenants can't be [open to guests](authorization.md#guest-access), as a guest belongs to no store.

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Tenant | `tenant` | Choose the model that the panel is split by. |
| Address | `tenant_slug_attribute`, `tenant_route_prefix` | Choose the column and the word in the address. |
| Ask | `has_tenancy`, `tenant_model` | Tell whether a panel has tenants, and of which model. |
| Middleware | `tenant_middleware` | Run code once the tenant is known. |
| Outside a request | `in_tenant` | Enter a tenant from a command. |

These belong to your models:

| Option | Method | Does |
|---|---|---|
| Name and logo | `name`, `avatar_url` | Show the tenant in the menu. |
| Membership | `tenants`, `can_access_tenant` | List a user's tenants, and check one. |
| First tenant | `default_tenant` | Choose the tenant that opens after login. |

These belong to a resource:

| Option | Method | Does |
|---|---|---|
| Owner | `tenant_ownership_relationship` | Say how a record belongs to a tenant. |
| Shared | `without_tenant_scope` | Share the records between all tenants. |

And these you may call in your own code:

| Option | Method | Does |
|---|---|---|
| Key | `tenancy::key`, `tenancy::key_as` | Read the current tenant's key. |
| Identity | `tenancy::id` | Read a text that identifies the tenant. |
| Address | `tenancy::url` | Get a tenant's address in the panel. |
