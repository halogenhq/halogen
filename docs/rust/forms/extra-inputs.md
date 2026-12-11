---
title: Add inputs the record doesn't store
description: Collect validated input for resource hooks without writing that input to a model column.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Virtual fields and dehydrated(false)
---

Collect validated input for resource hooks without writing that input to a model column.

Before you start, read [resource lifecycle hooks](../resources/lifecycle-hooks.md) and declare the model fields the form writes.

## Add an input to a resource's form

Derive `halogen::Input`, `Serialize` and `Deserialize` on an input struct and name it with the resource’s `input` argument. Bind its typed keys alongside the model’s columns. The confirmation toggle below goes through form validation, then reaches the create hook; it never becomes an order column.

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

## Receive the input in the hooks

The validated struct appears immediately before the user argument in hooks that request it. Create supports `mutate_before_create(data, input, user)`, `before_create(input, user)` and `after_create(record, input, user)`. Edit supports the corresponding save hooks with the record. Hooks may omit input they do not use. A wrong input struct or input requested without a resource declaration fails compilation.

## Leave an input out of some saves

Put `#[serde(default)]` on members that may be absent because of an operation, expression or access restriction. The Create-only confirmation flag needs a default when Edit submits without it. Missing non-defaulted members fail decoding with `400`. Defaults for serde decoding do not initialize page state.

## Confirm a value typed twice

Apply `confirmed()` to the original field and bind a separate input member named with its `_confirmation` suffix. An email mismatch reports an error on `email` and writes nothing. Passwords use `password_confirmation` by the same convention.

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

## Show a value on the edit page

Extra inputs have no stored value to hydrate. Edit starts from their empty state and View omits them. Use `mutate_before_fill(data, record, user)` to supply Edit values, then let field hydration and formatting run. A typed post-validation mutation changes what hooks receive.

## Inputs of actions and schema pages

An [action modal](../actions/modals.md) uses its input struct as `type Input`, delivering the validated value to `handle`. A [schema page](../pages/schema-pages.md) fills input in `mount` and receives it in `submit`. Repeater item structs use the same typed-input mechanism while storing their values in the parent’s JSON list.

## What the record never stores

Extra inputs stay out of write-event changes and cannot be import columns. Import-invoked hooks receive their serde defaults. Browser drafts can retain extra input values, except secrets such as passwords. Keep a password confirmation out of ordinary draft fields by using password entry.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
