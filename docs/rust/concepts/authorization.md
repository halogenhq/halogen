---
title: Policies and record scopes
description: Separate the records a user can reach from the operations they may perform, including fields, actions and bulk requests.
type: explanation
related:
  - resources/authorization
  - resources/scoping
  - forms/field-authorization
  - testing/authorization
prerequisites:
  - concepts/request-lifecycle
---

A scope limits the records a query can find. A policy authorizes an operation on those records. Halogen applies both on the server, so changing a hidden button in browser tools cannot grant access.

## Panel entry and resource abilities

The panel's access rule controls entry to the application area. Resource policies then answer narrower questions:

| Policy method | Use |
|---|---|
| `view_any` | Listing, searching and resource navigation |
| `create` | Create page and store operation |
| `update` | Editing and saving; default record viewing |
| `view` | Separate record viewing when `view = true` |
| `delete` | Deleting a reachable record |
| `restore`, `force_delete` | Soft-delete recovery and permanent deletion |

Policies can return `bool` or `Access`, including asynchronous and fallible forms. `Access` supplies a reason that the panel can present. Shop allows both team roles to maintain orders but reserves deletion for admins:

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


`ship` is the business ability used by the shipping action. Required resource methods are compile-time obligations; custom action authorization calls the ability appropriate to the operation.

## Reachable records

Tenant ownership constrains a tenant resource before its `query` hook narrows records for the user. Record lookup happens within that query. A key outside it returns `404`, including a direct write or action request.

Database scopes can constrain lists before loading records. They don't need to fetch every row to hide those outside the user's domain. A record policy then decides whether the particular operation is allowed on a reachable row.

Relationship selects use the related resource's scope and authorization. The server also validates the submitted related key. A relationship needing that scope cannot boot without its related resource registered in the same panel.

An application route that calls a model finder directly has its own responsibility to apply scope and authorization. The panel doesn't rewrite arbitrary application queries.

## Actions and field access

Actions require authorization, and bulk actions check each selected record. A mixed shipping selection can therefore complete for open orders and skip those already delivered. Permission on one row never grants permission on every selected row.

Field `visible_for` withholds both the field and its value. `editable_for` can keep a value visible while preventing changes. Unauthorized input is excluded from validation and persistence. This form hides phone details from staff:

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


Display expressions serve another purpose. They make controls react to form state, but a hidden control isn't a replacement for a policy ability. Use field authorization for access rules and expressions for conditional input behaviour.

## Denials and repeated checks

Denied `view_any` removes the resource's navigation item and refuses its list. Denied create removes the create affordance. A reachable record's denied page request returns `403`, while scope failures remain `404`.

A denied ordinary form write can return to the form with a toast explaining the policy result. Typed test helpers can also send direct action requests and assert their denied HTTP response. Response presentation depends on the request; the operation remains refused.

Each request repeats the checks it needs. A stale browser schema can display an action that was allowed earlier, but it cannot preserve permission after revocation.

## Why it works this way

The application's policy owns its roles and business rules. Halogen doesn't require a second permissions database. A `Role` enum is enough for Shop's two-role workflow.

Scopes and abilities have different jobs: hiding a row from a query and refusing to change a visible row produce different outcomes. Keeping that order avoids disclosing unreachable records.

PHP Filament offers bulk authorization methods such as `deleteAny`. Halogen's per-record checking supports order-state rules within mixed selections, at a query cost that grows with the selection. Bound those selections and test partial outcomes.

## See also

- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Scope records](../resources/scoping.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
