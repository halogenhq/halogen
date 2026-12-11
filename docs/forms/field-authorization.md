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

Use policy abilities to control which fields a user receives and which values they can change.

Before you start: [Authorization](../core-concepts/authorization.md) explains policy abilities.

## Let only some users change a field

Attach `editable_for` to leave a field visible but read-only for denied users. Shop can reserve manual status and ship-date edits for admins:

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
                .editable_for(sets_status),
            DateTimePicker::new(Order::shipped_at).visible_for(sets_status),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The ability accepts the panel user and returns `bool` or `Access`, synchronously or asynchronously. It can be a policy method or an application function. Halogen checks it when building the page and again on save.

Denied fields are excluded from validation and writes, including create defaults. A model default, resource hook or server assignment must supply any required create value. Submitted values cannot bypass the restriction.

## Show a field to some users

`visible_for` removes both the field and its value for denied users:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use crate::models::{Order, User};
# fn sets_status(user: &User) -> bool { user.is_admin() }
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at).visible_for(sets_status)
# ; }
```

The restriction applies to Create, Edit, View, simple-resource modals, related-record [option forms](relationship-select.md) and URL-prefilled create values. Denied values never reach page props.

For a required column, pair the restricted field with a [server assignment](#set-a-value-the-user-never-chooses). A field default can satisfy the boot check but does not write a value for a denied user.

## Hide a group of fields from some users

Put `visible_for` on a layout to remove all of its children together:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Section, ToggleButtons};
use halogen::HasOptions;
use crate::models::{Order, OrderStatus, User};
# fn sets_status(user: &User) -> bool { user.is_admin() }
# fn main() { let _ =
Section::new("Status").visible_for(sets_status).schema((
    ToggleButtons::new(Order::status)
        .options(OrderStatus::options())
        .default(OrderStatus::Pending),
    DateTimePicker::new(Order::shipped_at),
))
# ; }
```

This works on sections, grids, groups, fieldsets, fused groups, flex layouts, tab groups, individual tabs and wizard steps. Denied layouts and their values are omitted, and the server excludes their fields from validation and writes.

## Set a value the user never chooses

`Hidden::fill_on_create` computes a value on the server from the creating user:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Hidden;
use crate::models::{Order, User};
# fn main() { let _ =
Hidden::fill_on_create(Order::placed_at, |_: &User| laravel::now().timestamp())
# ; }
```

The value is absent from pages and ignores submitted input. Updates preserve it. This assignment satisfies the boot check for required columns. Its closure must accept the panel's user type; a mismatch causes a server error on create.

To display it later, add another field for the column with `hidden_on(Operation::Create)`. `Hidden::new` instead carries browser-controlled input and provides no protection against changes.

Use resource [`rules`](validation.md#check-what-depends-on-the-user-or-the-record) for checks involving both the user and submitted values.

## Lock a form

Return a reason from the resource's `form_locked` method to make a record's form read-only:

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

Edit pages and simple-resource edit modals display the reason and offer no Save button, save shortcut or autosave. An authorized update returns `409` with the reason before validation or writes. The browser shows that reason if the record became locked after its page opened.

Halogen rechecks the lock inside the transaction while holding the row lock. The method can be async and can consult the user, for example to allow admins through. It affects form updates; resource access, deletion and record actions retain their own authorization.

Use [`Form::disabled_when`](conditions.md#disable-the-whole-form) for a lock based only on stored values that needs no reason text.

## What the server enforces

These restrictions apply even to requests constructed outside the panel interface:

| A field that | Is shown | Submits | Is validated and written |
|---|---|---|---|
| `visible_for` denies | Nowhere: neither the field nor its value reaches the browser | Nothing | No |
| `editable_for` denies | Read-only | Nothing | No |
| Its page hides, disables or shows read-only | As the page says | Nothing | No |
| An expression hides | Hidden | Nothing, unless `dehydrated_when_hidden` | Only with `dehydrated_when_hidden` |
| An expression disables | Disabled | Nothing | No |

Repeater items and builder blocks enforce field restrictions within every item. [Live hooks](live-fields.md) read visible fields and patch editable ones. [Form actions](form-actions.md) require the same authorization as the page's save.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Authorize a resource](../resources/authorization.md)
- How-to: [Show, hide and disable fields](conditions.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test authorization](../testing/authorization.md)
