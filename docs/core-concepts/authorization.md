---
title: Authorization
description: How policies, scopes and field checks control each request, and how the panel presents denied operations.
type: concept
related:
  - resources/authorization
  - resources/scoping
  - forms/field-authorization
  - users-and-access/policies
  - testing/authorization
prerequisites:
  - core-concepts/request-lifecycle
---

A policy determines what a user may do; a scope determines which records they can reach. Halogen applies both on the server for each request. The page reflects those answers in its navigation, fields and buttons, so the user sees operations they can attempt without making the browser responsible for access control.

## Resource policies

Every resource names a Laravel for Rust policy. Its required methods authorize the resource's reads and writes:

| Method | Operation |
|---|---|
| `view_any(user)` | The list and its search, filter and tab-count endpoints; visibility in navigation |
| `create(user)` | The create page or modal and its save |
| `update(user, record)` | The edit page and saves; record viewing unless `view = true` |
| `view(user, record)` | Record viewing when `view = true` |
| `delete(user, record)` | Deletion of a record, including each bulk-delete record |
| `restore(user, record)`, `force_delete(user, record)` | Restore and permanent deletion for soft-deleted records |
| `export(user)`, `import(user)` | Optional checks: export also requires `view_any`; import falls back to `create` when `import` is absent |

Import rows also pass the authorization of the create or update they perform. Policy methods return `bool`, `Access`, or a `laravel::Result` of either, and can be asynchronous. `Access` supplies a denial reason.

Shop lets both team roles take and ship orders, while reserving deletion for admins:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes an order."),
        }
    }

    /// Hands an order to the carrier, once it has been paid for or packed.
    pub fn ship(_user: &User, order: &Order) -> Access {
        match order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only a pending or processing order ships."),
        }
    }
}
# fn main() {}
```

A missing required policy method is a compile error. [What the compiler catches](type-safety.md#what-the-compiler-catches) explains that diagnostic.

## Scoped records

Record lookup starts with the tenant boundary, where the panel has tenants. The resource's `query` hook can narrow the query further for the user. Only records within those constraints reach record-level policy checks.

A key outside the scope returns `404`. That applies to record pages and writes, and to the records resolved for actions, exports and bulk operations. A scope filters in the database, so it can restrict a large list without loading each row to ask a policy. [Scope the records a user sees](../resources/scoping.md) shows its declaration.

Relationships use the related resource's scope as well. A select offers reachable related records, and validation rejects a key outside those choices. A relationship that requires a related resource cannot boot without one registered in the panel: it would have no resource scope to apply.

## Checks for actions and fields

An action requires an `authorize` method. Shop's `MarkAsShipped` calls `OrderPolicy::ship`. The resource resolves the target within its scope and checks that the action is offered to that user before running it. Bulk actions authorize each selected record and skip denied records. `MarkSelectedAsShipped` can therefore ship pending orders while passing over delivered ones in the same selection.

Editable cells ask the row's `update` policy. Custom pages, dashboards and widgets have their own authorization, including the endpoints that supply their data and operations.

For fields, `visible_for` and `editable_for` accept policy methods that take the user without a record. The former withholds the field and its value; the latter can display the value read-only. A save leaves denied fields out of validation and writing. This example restricts the customer's phone field to admins:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use laravel::auth::policy;

use crate::models::{Customer, User};

pub struct ContactDetailsPolicy;

#[policy]
impl ContactDetailsPolicy {
    /// The staff ship to a customer's address; only an admin calls them.
    pub fn view_phone(user: &User) -> bool {
        user.is_admin()
    }
}

fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        TextInput::new(Customer::name).required().max_length(255),
        TextInput::new(Customer::phone)
            .tel()
            .max_length(32)
            .visible_for(ContactDetailsPolicy::view_phone),
    ))
}
# fn main() {}
```

## Denials and repeated checks

The list and navigation follow `view_any`. A denied resource has no navigation item and its list returns `403`. A denied create hides the create button; row actions reflect the policy answers for that record. Staff can edit Shop's orders but cannot delete them.

A denied page request returns `403` when its record is reachable. A denied write returns to the form with a toast carrying the policy's message and preserves the user's input. Scope failures remain `404`.

Every request repeats the panel access rule, tenant membership, scope and operation checks it needs. Taking away access applies to the next request. Reusing schema props or changing a button in browser tools does not bypass these checks.

## Fail-closed defaults

Several defaults prevent an incomplete configuration from granting access:

- The generated `AdminPolicy::view_panel` admits users only in `local` and `testing` environments until you replace that rule.
- Tenant-owned queries without an identified tenant match no records.
- List query parameters can sort, search and filter only through the table's declared choices.
- Bulk operations check records individually rather than treating permission on one record as permission on all.

[Security](../production/security.md) covers the panel's other defaults. [AI and API credentials](three-doors.md) further restrict the user's access through their scopes and the resource's exposure settings.

## Why it works this way

Using your application's policies keeps its roles and rules in one place. Shop reads a `Role` enum; Halogen does not impose a separate permissions store.

Requiring the resource's policy methods and each action's authorization makes missing checks visible during development. Per-record bulk authorization costs queries, but supports rules that depend on each order's state. Filament's `deleteAny` bulk authorization is a different trade-off. [Performance](performance.md) explains the cost of Halogen's per-record work.

Scopes and policies answer different questions. The scope limits which records a query can find; the policy decides which operations are permitted on a reachable record. Their order gives an unreachable record the same response as a missing one.

## See also

- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
