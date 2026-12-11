---
title: Control who sees and changes a field
description: Use policy abilities to decide which field values a user receives and which submitted values may change.
type: how-to
related:
  - concepts/authorization
  - forms/field-basics
  - forms/expressions
  - forms/hidden
  - testing/authorization
prerequisites:
  - forms/form-state
filament: Field visibility and authorization
---

Use policy abilities to decide which field values a user receives and which submitted values may change.

Before you start, define the [policy abilities](../concepts/authorization.md) for the panel user and distinguish visibility from edit access.

## Let only some users change a field

Use `editable_for` to keep a denied field visible and read-only. The ability accepts the panel user and returns `bool` or `Access`, synchronously or asynchronously. Halogen checks it for page construction and save. Denied fields skip validation and writes, including Create defaults. Supply required create values through model defaults, hooks or server assignments.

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

## Show a field to some users

Use `visible_for` when denied users must receive neither the field nor its value. This covers Create, Edit, View, simple-resource modals, option forms and URL prefill. Direct submissions cannot restore the omitted field’s write access. A field default may satisfy boot coverage without supplying a value for a user denied access; use server assignment where the column must always be filled.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use crate::models::{Order, User};
# fn sets_status(user: &User) -> bool { user.is_admin() }
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at).visible_for(sets_status)
# ; }
```

## Hide a group of fields from some users

Attach `visible_for` to a layout to omit its children and their values together. Sections, grids, groups, fieldsets, fused groups, flex layouts, tabs and wizard steps support this restriction. Their child fields also stay out of validation and writes when the layout is denied.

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

## Set a value the user never chooses

`Hidden::fill_on_create` computes the column from the creating user on the server. No page exposes it and submitted input cannot override it. Edit preserves the assignment. The user closure must match the panel’s user type or create returns a server error. Display the value with a separate read-only field hidden on Create if needed; `Hidden::new` carries user-controlled input.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Hidden;
use crate::models::{Order, User};
# fn main() { let _ =
Hidden::fill_on_create(Order::placed_at, |_: &User| laravel::now().timestamp())
# ; }
```

## Lock a form

Return a reason from `form_locked` to lock a stored record’s form. Edit and simple-resource modals show the reason and omit save controls, the save shortcut and autosave. An otherwise-authorized update returns `409` with that reason before validation or writes. The decision is rechecked while the transaction holds the record lock. The hook may be async and consult the user; deletion and record actions retain their own access checks.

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

## What the server enforces

A denied visibility ability removes values from page props. Denied editing, operation hiding, disabling and read-only settings exclude values from writes. Expression-hidden fields write only when `dehydrated_when_hidden` explicitly keeps them. These rules apply to direct requests and to fields inside list items. Live hooks expose only visible state and patch only editable fields; server form actions also require the page’s save authorization.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
