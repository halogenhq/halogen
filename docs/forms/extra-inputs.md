---
title: Add inputs the record doesn't store
description: Validate values outside the record’s columns and receive them as a typed struct in resource hooks.
type: how-to
related:
  - resources/lifecycle-hooks
  - forms/validation
  - actions/modals
  - panels/schema-pages
  - forms/transforming-values
prerequisites:
  - forms
filament: Virtual fields and dehydrated(false)
---

Ask for something no column holds, validate it with the form, and hand it to your code typed, without ever storing it.

Before you start: the values reach the resource's hooks, which [Run code before and after a write](../resources/lifecycle-hooks.md) covers.

## Add an input to a resource's form

A struct that derives `halogen::Input` holds the values, and the resource's `input` argument names it. A field binds to one of its fields as it binds to a column. When the team takes an order over the phone, they choose whether the customer gets a confirmation email:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Operation, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Order, OrderPolicy, User};

/// What the order form asks besides the order's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct OrderInput {
    /// Whether the customer gets an email that confirms the order.
    #[serde(default)]
    pub send_confirmation: bool,
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    input = OrderInput,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            Select::relationship(Order::customer_id, Customer::name)
                .searchable()
                .required(),
            Toggle::new(OrderInput::send_confirmation)
                .label("Email the customer a confirmation")
                .default(true)
                .visible_on(Operation::Create),
        ))
    }

    /// Mails the customer their order's confirmation, unless the team turned it off.
    async fn after_create(
        order: &Order,
        input: &OrderInput,
        _user: &User,
    ) -> laravel::Result<()> {
        if !input.send_confirmation {
            return Ok(());
        }
        let Some(customer) = Customer::find(order.customer_id).await? else {
            return Ok(());
        };
        let message = Message::new()
            .subject(format!("Your order #{}", order.number))
            .text(format!("Hi {},\n\nThanks for your order.", customer.name));
        mail::to(&customer.email).queue(message).await
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The field's Rust type decides which fields may take it, as a column's does: a `bool` takes a `Toggle` or a `Checkbox`, a `String` a `TextInput`. The form validates the value with the rest of its input, and the write never stores it.

## Receive the input in the hooks

Once the form is valid, the write decodes the struct and passes it, typed, to each hook that asks for it, as the argument right before the user:

| Write | Hooks |
|---|---|
| Create | `mutate_before_create(data, input, user)`, `before_create(input, user)`, `after_create(record, input, user)` |
| Update | `mutate_before_save(data, record, input, user)`, `before_save(record, input, user)`, `after_save(record, input, user)` |

A hook that doesn't need the input leaves it out. A hook that asks for it on a resource without `input` fails to compile, with an error that names the argument, and so does a field bound to another struct's input. A field's [`mutate_dehydrated_state`](transforming-values.md#change-the-value-before-its-written) changes the value the hooks receive.

## Leave an input out of some saves

Every field of the struct that the form may leave out needs `#[serde(default)]`: a field that shows on one page only, that a condition hides, or that `visible_to` hides from some users. `send_confirmation` shows on the create page alone, so an update's input has no value for it. A missing value without a default makes the write a `400`.

## Confirm a value typed twice

`confirmed()` compares a field with the one named after it with `_confirmation`, which is most often an extra input. The team types a customer's email address twice when they take it over the phone:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, CustomerPolicy};

/// The address typed again, which nothing stores.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CustomerInput {
    #[serde(default)]
    pub email_confirmation: String,
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    input = CustomerInput,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique().confirmed(),
            TextInput::new(CustomerInput::email_confirmation)
                .label("Confirm email")
                .email()
                .required(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

A mismatch is an error on the email field, and nothing is written. A password typed twice works the same way, with `password_confirmation` beside a `password()` input.

## Show a value on the edit page

The record doesn't hold an extra input, so the edit page starts it from the field's empty state, and the View page leaves it out. `#[serde(default)]` applies when decoding a save, not when filling a page. The resource's `mutate_before_fill(data, record, user)` hook can set it from anything else, such as a related record, and the field's `after_state_hydrated` and `format_state` then run on that value as on a column's (see [Change several values at once](transforming-values.md#change-several-values-at-once)).

## Inputs of actions and schema pages

The same struct types every other form: an action's modal and a schema page have no model, so their fields bind to the struct's keys alone.

- An action's `type Input` is a struct that derives `Input`, which its `handle` receives validated (see [Ask for input in a modal](../actions/modals.md)). The **Confirm phone** action of [`OneTimeCodeInput`](one-time-code-input.md) is one.
- A schema page's data is such a struct, which its `mount` fills and its `submit` receives (see [Build a page from fields, tables and widgets](../panels/schema-pages.md)).
- A repeater's items are such structs, kept as a list in one JSON column (see [`Repeater`](repeater.md)).

## What the record never stores

- A [write event's](../reference/events.md) changes never list an extra input, since nothing about the record changed.
- An import writes columns, so the boot fails for an import column on an extra input, and an imported row's hooks receive each extra input at its `#[serde(default)]`.
- The form's draft keeps an extra input with the rest of the form, unless it's a password.

## See also

- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- How-to: [Validate input](validation.md#compare-with-other-fields)
- How-to: [Ask for input in a modal](../actions/modals.md)
- How-to: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
