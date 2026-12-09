---
title: Control who sees and changes a field
description: Authorize field visibility and editing, set server-owned values, and lock a record’s form.
type: how-to
related:
  - core-concepts/authorization
  - resources/authorization
  - forms/conditions
  - forms/field-basics
  - testing/authorization
prerequisites:
  - core-concepts/authorization
filament: Field visibility and authorization
---

Show a field to the users allowed to see it, let only some of them change it, and have the server enforce both.

Before you start: the abilities on this page are policy methods, as [Authorization](../core-concepts/authorization.md) explains.

## Let only some users change a field

`editable_by` takes a policy method without a record. Every user sees the field; those the method denies see it read-only. At Shop, the staff move an order on with **Mark as shipped**, whose policy checks the order is still open, and only an admin sets a status or a ship date by hand:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, TextInput, ToggleButtons};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Whether the user sets an order's status by hand, rather than with its actions.
fn sets_status(user: &User) -> bool {
    user.is_admin()
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .colors(OrderStatus::colors())
                .icons(OrderStatus::icons())
                .default(OrderStatus::Pending)
                .editable_by(sets_status),
            DateTimePicker::new(Order::shipped_at).visible_to(sets_status),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The ability is any function of the panel's user that returns `bool` or `Access`, sync or async: a method of one of your `#[policy]` types, such as `ProductPolicy::create`, or a function like `sets_status`. The server calls it when it builds a page and checks it again on each save request.

For a user it denies, the field submits nothing. The server neither validates nor writes what a request sends for it, so an edit keeps the record's value. On create, a field default doesn't write a field the user may not change. A model default, resource hook or `Hidden::fill_on_create` must supply any value the column requires. That holds for any request, from the page or from anything else that posts to the panel.

## Show a field to some users

`visible_to` shows the field only to the users the method allows. Everyone else receives neither the field nor its value, on any page: the ship date above never reaches a staff member's browser, not even in the page's props.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use crate::models::{Order, User};
# fn sets_status(user: &User) -> bool { user.is_admin() }
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at).visible_to(sets_status)
# ; }
```

A field hidden this way stays out of everything built from the form: the create, edit and View pages, a simple resource's modal, another resource's [option form](relationship-select.md) that creates the record in place, and the values a create page's URL may fill.

A column the model requires needs a value on every create. For a field restricted by `visible_to` or `editable_by`, use [`Hidden::fill_on_create`](#set-a-value-the-user-never-chooses) beside it to supply that value on the server. A field default also satisfies the boot check, but it doesn't write the column for a denied user.

## Hide a group of fields from some users

Every layout takes `visible_to`, and hides its components with it. A user it denies receives neither the layout nor its fields, which the server neither validates nor writes:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Section, ToggleButtons};
use halogen::HasOptions;
use crate::models::{Order, OrderStatus, User};
# fn sets_status(user: &User) -> bool { user.is_admin() }
# fn main() { let _ =
Section::new("Status").visible_to(sets_status).schema((
    ToggleButtons::new(Order::status)
        .options(OrderStatus::options())
        .default(OrderStatus::Pending),
    DateTimePicker::new(Order::shipped_at),
))
# ; }
```

`Section`, `Grid`, `Group`, `Fieldset`, `FusedGroup`, `Flex`, `Tabs`, each `Tab` and each wizard `Step` take it. A tab or a step it denies is left out of the page, as if it had never been declared.

## Set a value the user never chooses

`Hidden::fill_on_create` writes a column on the server when a record is created, from the user who creates it, whatever the request holds. No page shows it or sends it, and an update leaves the column alone. In a panel where an order is placed when the team enters it:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Hidden;
use crate::models::{Order, User};
# fn main() { let _ =
Hidden::fill_on_create(Order::placed_at, |_: &User| laravel::now().timestamp())
# ; }
```

- It counts as the value of a column the model requires, for the boot check.
- To show the value on the edit and View pages, add another field over the same column, hidden on the create page with `hidden_on(Operation::Create)`.
- The closure takes the panel's user type, and a closure over another type is a server error when a create runs.

`Hidden::new(column)` is different: it writes its `default` from the create page and the record's own value from the edit page, but its value comes from the browser like any other input's, so a user can change it. Use it for a value that is only out of sight, and `fill_on_create` for a value the user mustn't choose.

A check that depends on both the user and the values they submitted, such as "staff can't set this status", belongs in the resource's [`rules`](validation.md#check-what-depends-on-the-user-or-the-record).

## Lock a form

Some records stop changing once they reach a state, though users still open them. The resource's `form_locked` returns why the record's form is locked, or `None` while it may change. A delivered order stays as the customer received it:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).prefix("#").required(),))
    }

    /// A delivered order stays as the customer received it.
    fn form_locked(order: &Order, _user: &User) -> Option<String> {
        (order.status == OrderStatus::Delivered)
            .then(|| "This order has been delivered, so it can't change.".to_owned())
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

While it returns a reason:

- the edit page shows every field read-only, under a warning that gives the reason;
- the page has no Save button, binds neither `Cmd+S` nor `Ctrl+S`, and never autosaves;
- a simple resource's edit modal shows the fields read-only under the reason, with nothing to save;
- an update answers `409` with the reason, once the policy has allowed it and before anything is validated or written, so a save sent from a page opened before the lock ends in a toast that gives the reason.

The update asks a second time inside its transaction, on the row it holds locked, so a write that locks the form can't slip between the check and the save. `form_locked` may be `async`, and because it receives the user, a lock can spare an admin. It locks the form and nothing more: the policy still decides who opens the edit page and who deletes the record, and the record's actions run under their own authorization.

A form that locks itself from its own values, with no reason to give, uses [`Form::disabled_when`](conditions.md#disable-the-whole-form).

## What the server enforces

Field authorization is enforced on the server, not only drawn by the page:

| A field that | Is shown | Submits | Is validated and written |
|---|---|---|---|
| `visible_to` denies | Nowhere: neither the field nor its value reaches the browser | Nothing | No |
| `editable_by` denies | Read-only | Nothing | No |
| Its page hides, disables or shows read-only | As the page says | Nothing | No |
| A condition hides | Hidden | Nothing, unless `dehydrated_when_hidden` | Only with `dehydrated_when_hidden` |
| A condition disables | Disabled | Nothing | No |

In a repeater's or a builder's items, these options hold in every item. A [live field](live-fields.md)'s hook reads only the fields the user may see and sets only those they may change, and a [form action](form-actions.md) is authorized as the page's save.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Show, hide and disable fields](conditions.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
