---
title: Authorize a resource
description: Write the policy a resource calls before every read and write, add rules that depend on the user, and see what each denial does.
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

Decide who may list, create, edit and delete a resource's records, such as Shop's catalog, which every member of the team reads and only an admin changes.

Before you start: [Authorization](../core-concepts/authorization.md) explains where policies, scopes and the panel's own access rule each apply.

## Write the policy

A resource names its model's policy, a Laravel for Rust policy, and calls its methods directly. Shop's products are the admins' to change:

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

The resource takes it as `policy = ProductPolicy`. Each method returns a `bool`, an `Access`, or a `laravel::Result` of either, and may be `async`, as a check that reads the database is. An `Access::deny` carries the message the user sees. A policy without one of the methods the resource calls fails to compile, with an error that names the method.

## Know what each method guards

| Method | Authorizes |
|---|---|
| `view_any(user)` | The list and the resource's item in the navigation, with the list's own requests, such as its search and its filters' options |
| `create(user)` | The create page, or a simple resource's create modal, and the write it sends |
| `update(user, record)` | The edit page, or the edit modal, and the write it sends; the View page too, unless the resource sets `view = true` |
| `view(user, record)` | The View page, when the resource sets `view = true` ([Add a View page](view-page.md)) |
| `delete(user, record)` | A delete, and each record of a bulk delete |
| `restore(user, record)`, `force_delete(user, record)` | Taking a record out of the trash, and deleting it for good, when the resource [soft-deletes](soft-deletes.md) |
| `export(user)`, optional | The list's export, when the resource configures one; `view_any` decides without it |
| `import(user)`, optional | The list's import, when the resource configures one; `create` decides without it |

The policy decides what a user may do with the records that reach it. Which records reach it at all is the [scope's](scoping.md) decision, and under a [tenant](../panels/tenancy.md), the tenant's before it. A policy never sees a record that the user's scope leaves out.

## See what a denial does

The pages follow the policy's answers, so a user meets few refusals:

- a user whom `create` refuses sees no **New product** button, and the command palette offers no "Create product";
- a row offers no **Edit** or **Delete** to a user whom `update` or `delete` refuses for its record, since the list carries each row's abilities and the browser never guesses them;
- the item leaves the navigation for a user whom `view_any` refuses.

A request sent anyway, from an old tab or by hand, gets the same answer from the server: a page answers `403`, and a refused write returns to the form with the `Access::deny` message in a toast, here "Only an admin changes the catalog." A record outside the user's scope answers `404` instead, so the user can't learn that it exists.

## Add a rule that needs the user

A field's rules see only its value, and the policy sees the record as it stood before the write. `rules(user, record)` adds checks that need the acting user or the record under edit. Shop's staff move an order through its statuses, and only an admin cancels one:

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

The second argument is the record under edit, or `None` on the create page. The rules run with the fields' own, and an error shows under the field it names. `Rules<Order>` takes the model's typed columns, and a `Rule` takes values of its column's type, so a misspelt column or an `OrderStatus` on a text column fails to compile. Every `laravel::validation::Rule` converts into a `Rule`, as `Rule::from(laravel::validation::Rule::max_length(40))`. The panel fails to boot on a rule for a column that no field of the form writes, since no input could reach it.

A value the user never chooses needs no rule: `Hidden::fill_on_create` writes it on the server, whatever the input says ([`Hidden`](../forms/hidden.md)).

## Guard more than the resource's pages

Other checks stand beside the policy, each where it belongs:

- every [action](../actions/write-an-action.md) authorizes itself in its own `authorize`, as Shop's **Mark as shipped** asks `OrderPolicy::ship`, and may ask the user to [confirm their password](../users-and-access/password-confirmation.md) first;
- `visible_to` and `editable_by` tie a field to a policy method, and `visible_to` does the same for an entry ([Control who sees and changes a field](../forms/field-authorization.md));
- `Table::read_only_when(..)` takes a policy method that takes no record, and gives the users it allows a list with no actions and no selection, whose runs of its actions the server refuses;
- `form_locked` locks a record's form while it is in a state that mustn't change ([Customize the Create and Edit pages](create-and-edit-pages.md#lock-a-records-form)).

A resource's policy keeps guarding its records when another resource's form creates or edits one in place. A relationship select's `create_option_form()` opens the related resource's own form in a modal: that resource's `view_any` and `create` grant the create, and its save runs through that resource's validation, hooks and events ([Relationship selects](../forms/relationship-select.md)).

## Troubleshooting

### A member of the staff gets a 403 on a page

The policy's method for that page refused them. The list needs `view_any`, the edit page `update`, and the View page `update`, or `view` with `view = true`. Check the method with the user's role in a test ([Test authorization](../testing/authorization.md)).

### A user sees a record in the list that they shouldn't

The policy decides what a user does with a record, not which records they see. Narrow the list with the resource's [scope](scoping.md).

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- How-to: [Validate input](../forms/validation.md)
- Tutorial: [Decide who does what](../tutorial/roles.md)
