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

Collect and validate values for your application code without writing them to model columns.

Before you start: [Run code before and after a write](../resources/lifecycle-hooks.md) describes the resource hooks that receive extra inputs.

## Add an input to a resource's form

Derive `halogen::Input` on a struct and name it in the resource's `input` argument. Its keys bind to fields alongside model columns:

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

The key's Rust type determines compatible controls, such as a checkbox for `bool`. Halogen validates extra inputs with the rest of the form and excludes them from column writes.

## Receive the input in the hooks

After validation, Halogen decodes the struct and passes it to hooks that request it, immediately before the user argument:

| Write | Hooks |
|---|---|
| Create | `mutate_before_create(data, input, user)`, `before_create(input, user)`, `after_create(record, input, user)` |
| Update | `mutate_before_save(data, record, input, user)`, `before_save(record, input, user)`, `after_save(record, input, user)` |

Hooks can omit an input they do not need. Requesting input on a resource without `input`, or binding a field to another input struct, fails compilation. A field's [`mutate_dehydrated_state_using`](transforming-values.md#change-the-value-before-its-written) changes the decoded value delivered to hooks.

## Leave an input out of some saves

Add `#[serde(default)]` to any struct member the form can omit. This includes operation-specific, expression-hidden and unauthorized fields. The example's create-only `send_confirmation` needs a default for updates. A missing member without a serde default returns `400`.

## Confirm a value typed twice

`confirmed()` compares a field with its `_confirmation` counterpart. Keep that confirmation in the input struct:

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

A mismatch attaches an error to the email field and prevents the write. Password confirmation follows the same convention with `password_confirmation`.

## Show a value on the edit page

Extra inputs have no stored column to fill them. Edit starts with each field's empty state, and View omits them. Serde defaults affect submission decoding rather than page initialization.

Set initial edit values in `mutate_before_fill(data, record, user)`. The field's hydration and formatting hooks then run on those values; [Change several values at once](transforming-values.md#change-several-values-at-once) explains this stage.

## Inputs of actions and schema pages

An [action modal](../actions/modals.md) uses the struct as `type Input` and delivers validated input to `handle`. [`OneTimeCodeInput`](one-time-code-input.md) shows a confirmation action using this approach.

A [schema page](../panels/schema-pages.md) fills input in `mount` and receives it in `submit`. [`Repeater`](repeater.md) uses input structs for items stored in a JSON list.

## What the record never stores

[Write-event](../reference/events.md) changes exclude extra inputs. Import columns cannot bind to them; doing so fails boot. Hooks invoked by imports receive their serde defaults.

Browser drafts retain extra inputs alongside ordinary fields, except values excluded as secrets, such as passwords.

## See also

- How-to: [Run code before and after a write](../resources/lifecycle-hooks.md)
- How-to: [Validate input](validation.md#compare-with-other-fields)
- How-to: [Ask for input in a modal](../actions/modals.md)
- How-to: [Build a page from fields, tables and widgets](../panels/schema-pages.md)
