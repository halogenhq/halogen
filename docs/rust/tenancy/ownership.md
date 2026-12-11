---
title: "Assign tenant ownership to records"
description: Declare direct, parent or pivot ownership, protect tenant keys and carry the selected store into background queries.
type: how-to
related:
  - tenancy/set-up
  - resources/scoping
  - forms/validation
  - testing/tenancy
prerequisites:
  - tenancy
  - concepts/authorization
filament: Tenancy
---

Keep resource queries and writes inside the selected store. Configure [tenant membership](set-up.md) before declaring which records that store owns.

## Choose an ownership declaration

| Declaration | Query and creation behavior |
|---|---|
| Tenant key column | Filter by the non-optional key and fill it on Create |
| Belongs-to parent | Follow the registered parent's owned resource |
| Belongs-to-many tenant relation | Filter through its key-only pivot and attach on Create |
| `without_tenant_scope` | Share records between all tenants |

A resource in a tenant panel must make that choice. Missing ownership fails boot:

```text
the `categories` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

## Own records through a tenant key

Keep the ownership column out of the editable form:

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

The request supplies the tenant key regardless of submitted input. Boot rejects form fields, editable or searchable columns and filters over that key. Compilation rejects optional or incorrectly typed ownership keys and incomplete declarations.

For parent ownership, name a typed belongs-to relation and register the parent's tenant-owned resource. The parent must provide the ownership condition; missing registration fails boot. Don't combine ownership with `without_tenant_scope`.

## Share a resource deliberately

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

A shared resource still applies its query hook and policies. [Record stores](../resources/record-stores.md) enforce their own tenant access and don't use model ownership declarations.

## Own records through a join table

A supplier may belong to selected stores:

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

The relation must target the tenant model and use a pivot containing only the two keys. Extra pivot data and a relation targeting another model fail compilation. Creation attaches the record to the current store; additional memberships need application code or an authorized action.

## Keep values unique within a tenant

On directly owned resources, `unique()` checks only the selected tenant's records. Two stores can each use coupon code `WELCOME10`; duplicates within one store fail. Use an explicit `Rule::unique` for application-wide uniqueness.

Parent-owned resources cannot use automatic `unique()` because their table has no direct tenant key. Boot identifies the field and parent relation; choose a suitable explicit rule or direct ownership. Keep database constraints consistent with the intended uniqueness boundary.

## Query and write within the boundary

Generated resource reads apply tenant ownership before custom query hooks. Saves verify ownership inside their transaction and roll back a record that escapes it with `403`. This includes relation mutations and background resource workflows.

Direct model queries remain unscoped. Use `CouponResource::scoped_query(&user)?` when you need all resource restrictions, or explicitly filter by `halogen::tenancy::key::<Store>()?` for an application query.

Dispatched jobs inherit hidden request context. Halogen's queued actions, imports and exports carry panel and tenant context too. Console commands and scheduled work without a selected tenant cannot read tenant-owned resources; iterate stores and filter direct queries explicitly. Test helpers establish a tenant with `.tenant(&store).scope(async || ..)`.


## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Scope resource queries](../resources/scoping.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
