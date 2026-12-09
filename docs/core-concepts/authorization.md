---
title: Authorization
description: How a panel asks policies before every read and write, keeps records within scopes, authorizes actions and fields, and what a refused user sees.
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

A panel shows and changes your application's records, so every page, button and write in it answers to your policies. Halogen doesn't keep its own permission system. It calls the Laravel for Rust policies you already write, on every request, and it refuses to build a resource whose policy is incomplete. This page explains which checks run where, and what a user sees when one says no.

## Policies decide what a user may do

Each resource names a policy, and calls its methods by name before it reads or writes:

| Method | What it authorizes |
|---|---|
| `view_any(user)` | The list, its sidebar item, and the list's endpoints: search, filters, tab counts |
| `create(user)` | The create page, or a simple resource's create modal, and the write it sends |
| `update(user, record)` | The edit page and every save of the record; the View page too, unless the resource sets `view = true` |
| `view(user, record)` | The View page, when the resource sets `view = true` |
| `delete(user, record)` | A delete, and each record of a bulk delete |
| `restore(user, record)`, `force_delete(user, record)` | Restoring a record from the trash, and deleting it for good, on a resource with soft deletes |
| `export(user)`, `import(user)` | Optional. An export asks `view_any`, then `export` when the policy has it. An import asks `import`, or else `create`, and each row again as the save it makes |

A method returns a `bool`, a `laravel::auth::Access`, or a `laravel::Result` of either, and may be `async` when it reads the database. `Access` carries a reason, which the user sees. Shop's orders are taken and shipped by the whole team, and deleted only by an admin:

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

A policy missing one of the methods a resource needs is a compile error that names them, as [What the compiler and the boot check catch](type-safety.md#what-the-compiler-catches) shows.

## What a refused user sees

The pages follow the policy's answers, which the server computes and sends with each page:

- A user whom `view_any` refuses has no sidebar item for the resource, and a visit to its list answers `403`.
- A user whom `create` refuses sees no **New order** button.
- Each row offers only what the policy allows for that record. A member of Shop's staff sees **Edit** on every order and no **Delete**.
- A write the policy refuses returns to the form with the denial's message in a toast, such as "Only an admin deletes an order.", and the user's input still in place.
- A page the user may not open answers `403`, and a record outside their scope answers `404`.

The browser uses these answers to draw buttons, never to decide. Every request asks the policy again, so a crafted request for a hidden button is refused on the server.

## Scopes decide which records reach the policy

The policy decides what a user may do with a record. Which records reach the policy at all is decided before it, in this order:

1. **The tenant.** In a panel with tenants, every query of a resource holds the request's tenant's records alone.
2. **The resource's `query` scope.** An optional hook narrows every read of the resource, its list, record pages, actions, bulk actions, exports and writes. It can narrow the tenant's records and never widen them.
3. **The policy,** on the records that remain.

A record outside the scope answers `404`, so a URL can't confirm that a record exists. The scope holds wherever the panel reaches the model, including through a relationship: a relationship select offers only the related records in the related resource's scope, a key outside it fails validation, and a relationship whose related model has no resource in the panel fails the boot check, since nothing would scope it. [Scope the records a user sees](../resources/scoping.md) shows the hook.

## Actions, fields and pages authorize themselves

Policies on resources cover their pages. Everything else that can read or change data has a check of its own:

- **Actions.** An action is a type whose `authorize` method is required, so no action exists without one. Shop's `MarkAsShipped` asks `OrderPolicy::ship`. Before it runs, the panel finds the record within the scope and confirms that the row offered the action to this user.
- **Bulk actions.** A bulk action asks for each selected record, and passes over the records it refuses rather than failing the selection. `MarkSelectedAsShipped` ships the open orders of a selection and skips the delivered ones.
- **Fields.** `visible_to` and `editable_by` tie a field to a policy method without a record. For any other user the page leaves the field and its value out, or shows it read-only, and a save neither validates nor writes it.
- **Editable cells** check `update` of their row's record, as the edit page does.
- **Pages, dashboards and widgets** have their own `authorize` or policy, which their page, their filters' options and their actions all ask.

A field that only an admin sees, with a policy method of its own:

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
            .visible_to(ContactDetailsPolicy::view_phone),
    ))
}
# fn main() {}
```

## Checks run on every request

Nothing is decided at login and kept. The panel's access rule runs on every request, so a user you take off the team is out at their next click. A user removed from a tenant is out of that tenant at their next click too. The policy, the scope and an action's `authorize` run again for each request that reads or writes.

## Fail-closed defaults

Where a check can't be made, Halogen refuses rather than allows:

- The `AdminPolicy::view_panel` that `halogen:install` writes lets users in only while `APP_ENV` is `local` or `testing`, so a fresh install stays closed in production until you write your own rule.
- A query that runs where no tenant was identified matches no record of a tenant-owned resource.
- A list sorts, searches and filters only by the columns its table declares, so no column name from a query string reaches the database.
- A bulk action authorizes each record, with no "any" shortcut that skips them.

[Security](../production/security.md) lists the rest of the panel's defaults.

## Why it works this way

**Your policies, not a second system.** A panel is one more way into your application's data, so it answers to the same rules as your own routes. Testing a policy once covers the panel and the application alike. Roles and permissions are whatever your policies read: Shop's are a `Role` enum on the user.

**Complete by construction.** Filament allows an operation when its policy or policy method is missing, unless a gate denies it, and authorizes a bulk delete with one `deleteAny` call rather than per record. Custom actions and editable columns need their own checks there. Halogen makes the policy's methods a compile-time requirement, authorizes each record of a bulk action, makes `authorize` part of every action's type, and checks `update` on editable cells. The cost is a bulk action that loads and asks for each record, which [Performance](performance.md) measures.

**The scope before the policy.** A policy answers for one record at a time and can't filter a list of a million rows. The scope narrows the query in the database, and the policy then decides on the records the user can reach. Keeping the two apart is what makes a record outside the scope a `404` rather than a `403`.

The same policies bound what [an AI client or an API client](three-doors.md) may do as the user: a credential can narrow the user's rights, and nothing widens them.

## See also

- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Control who sees and changes a field](../forms/field-authorization.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
