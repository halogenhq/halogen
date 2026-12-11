---
title: Authorize a resource
description: Authorize resource operations with policies, add validation that depends on the user, and handle denials.
type: how-to
related:
  - users-and-access/policies
  - resources/scoping
  - forms/field-authorization
  - testing/authorization
prerequisites:
  - core-concepts/authorization
filament: Resource authorization
---

Control which team members can read and change records through the resource's policy.

Before you start: read [Authorization](../core-concepts/authorization.md) for the relationship between panel access, policies and scopes.

## Write the policy

Shop lets the whole team read products and reserves catalog changes for admins:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Product, User};

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }

    pub fn update(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }

    pub fn delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
}

/// Whether the user may change the catalog, which only admins do.
fn keeps_catalog(user: &User) -> Access {
    match user.is_admin() {
        true => Access::allow(),
        false => Access::deny("Only an admin changes the catalog."),
    }
}
# fn main() {}
```

Set `policy = ProductPolicy` on the resource. Methods may return `bool`, `Access`, or a `laravel::Result` containing either. They may be `async`. Use `Access::deny` to give a refusal a message. A required method that the policy omits causes a compile error.

## Know what each method guards

| Method | Operation |
|---|---|
| `view_any(user)` | List, navigation item, and list requests such as search and filter options |
| `create(user)` | Create page or modal and its save |
| `update(user, record)` | Edit page or modal and its save; also View unless `view = true` |
| `view(user, record)` | View page with `view = true`; see [Add a View page](view-page.md) |
| `delete(user, record)` | Delete, including each record in a bulk delete |
| `restore(user, record)`, `force_delete(user, record)` | Restore and permanent deletion for [soft deletes](soft-deletes.md) |
| `export(user)` | Optional export check after `view_any`; omission allows it |
| `import(user)` | Optional import check; otherwise `create`, or `view_any` for update-only imports |

The [scope](scoping.md) limits the records available to these checks. In a panel with [tenants](../panels/tenancy.md), tenant ownership limits them first. A policy can't grant access to a record outside that boundary.

## See what a denial does

Halogen removes unavailable navigation items and buttons. A denied `create` hides **New product** and the palette's create command. Row abilities determine whether **Edit** and **Delete** appear.

The server repeats the check on a direct request. A denied page answers `403`. A refused write preserves the form and shows the denial message in a toast. A record outside the scope answers `404`.

## Add a rule that needs the user

Use `rules(user, record)` when validation depends on the acting user or stored record. This example reserves cancellation for admins:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Rule, Rules, Select};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Select::new(Order::status).enum_options().required(),))
    }

    fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
        match user.is_admin() {
            true => Rules::new(),
            false => Rules::new()
                .field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])]),
        }
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

`record` is `None` during creation. These rules run alongside field rules and report errors under the named field. `Rules<Order>` and `Rule` use typed columns and values; a mismatched type fails to compile. Framework rules convert with `Rule::from(laravel::validation::Rule::max_length(40))`.

The boot check rejects a rule whose column has no writable form field. To set a value the user doesn't choose, use [`Hidden::fill_on_create`](../forms/hidden.md).

## Guard more than the resource's pages

An [action](../actions/write-an-action.md) runs its own `authorize`; it can also require [password confirmation](../users-and-access/password-confirmation.md). Field and entry access belongs in `visible_for` and `editable_for`, described in [Control who sees and changes a field](../forms/field-authorization.md).

`Table::read_only_for` removes actions and selection for matching users and refuses their action requests. A record-specific state lock belongs in [`form_locked`](create-and-edit-pages.md#lock-a-records-form).

Creating through a [relationship select](../forms/relationship-select.md) still uses the related resource's `view_any`, `create`, validation, hooks and events.

## Troubleshooting

### A member of the staff gets a 403 on a page

Check the ability for that page with the staff role in [Test authorization](../testing/authorization.md). View uses `update` unless the resource declares `view = true`.

### A user sees a record in the list that they shouldn't

Narrow the resource's scope. Record abilities govern operations; they don't filter list rows.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- How-to: [Validate input](../forms/validation.md)
- Tutorial: [Decide who does what](../tutorial/roles.md)
