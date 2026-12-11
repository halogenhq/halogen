---
title: Authorize a resource
description: Authorize resource operations with policies, add validation that depends on the user, and handle denials.
type: how-to
related:
  - resources/scoping
  - users-and-access/policies
  - forms/field-authorization
  - testing/authorization
prerequisites:
  - concepts/authorization
filament: Resource authorization
---

Use the resource policy to decide which operations each panel user may perform. Use a query scope separately to limit the records they can reach.

Read [Authorization](../concepts/authorization.md) before attaching the policy to a [resource declaration](definition.md).

## Declare operation abilities

Shop lets staff read the catalog while admins maintain it:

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

Name the policy with `policy = ProductPolicy`. Abilities may return `bool`, `Access`, or a `laravel::Result` of either, synchronously or asynchronously. `Access::deny` supplies a user-facing reason. Required missing methods fail compilation.

## Match abilities to requests

| Policy method | Guards |
|---|---|
| `view_any(user)` | Navigation, List and associated list requests. |
| `create(user)` | Creation form/modal and submission. |
| `update(user, record)` | Edit and save; View unless configured separately. |
| `view(user, record)` | View when `view = true`. |
| `delete(user, record)` | Individual and bulk deletion. |
| `restore`, `force_delete` | Soft-delete recovery and permanent deletion. |
| `export(user)` | Export after `view_any`; optional. |
| `import(user)` | Import; otherwise `create`, or `view_any` for update-only imports. |

Denied abilities remove corresponding controls. A direct denied page returns `403`. Refused writes preserve input and display their reason. Records outside the resource or tenant scope return `404`; a policy can't grant access outside those boundaries.

## Add user-dependent validation

Use `rules` for values whose validity depends on the acting user or stored record:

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

The record is `None` on Create. Typed rules run alongside field rules and report field errors. Boot rejects a rule for a column without a writable field. Use `Hidden::fill_on_create` for server-supplied form values.

## Cover related operation paths

Custom actions authorize themselves; field access uses `visible_for` and `editable_for`. `Table::read_only_for` removes actions and selection for matching users and refuses their action requests. `form_locked` refuses form updates with a reason without replacing page authorization.

Creating through a relationship select still checks the related resource's policy, rules and write path. Test these entry points with the same denied persona as the resource page.

## Troubleshooting

A staff reader denied View may be reaching the default `update` check; declare separate View authorization when appropriate. A listed record that should be invisible needs a narrower query scope, because per-record abilities don't filter List rows.


## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
