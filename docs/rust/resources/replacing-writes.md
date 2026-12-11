---
title: Replace a write
description: Replace model writes for a resource or one built-in action while keeping authorization, validation, hooks and events.
type: how-to
related:
  - concepts/writes
  - resources/lifecycle-hooks
  - actions/built-in-actions
  - resources/record-stores
prerequisites:
  - concepts/writes
---

Perform the model write with application code while the resource retains checks, relationship synchronization, events and hooks.

Read [The life of a write](../concepts/writes.md). [Lifecycle hooks](lifecycle-hooks.md) surround a write; a replacement performs it.

## Replace creation

Return the created model from validated `FormData`:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, FormData, Select, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::create;
use laravel::time::Timestamp;

use crate::models::{Customer, Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// An order entered by the team takes the next number, as the store's own orders do.
    async fn create_record(data: FormData<Order>, _user: &User) -> laravel::Result<Order> {
        create!(Order {
            customer_id: data.get(Order::customer_id).unwrap_or_default(),
            number: next_number().await?,
            total: data.get(Order::total).unwrap_or_default(),
            shipping_country: data.get(Order::shipping_country).unwrap_or_default(),
            placed_at: data.get(Order::placed_at).unwrap_or_else(Timestamp::now),
        })
        .await
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}

/// The number after the last order's.
async fn next_number() -> laravel::Result<String> {
    let last = Order::query().order_by(Order::id.desc()).first().await?;
    let last = last.and_then(|order| order.number.parse::<u64>().ok()).unwrap_or(10_000);
    Ok((last + 1).to_string())
}
# fn main() {}
```

The replacement supplies all required model columns. Boot therefore doesn't require the form to supply every required column when your create function handles construction.

## Replace saving or deletion

| Function | Inputs | Result |
|---|---|---|
| `create_record` | Validated data, user | Created model. |
| `save_record` | Stored record, validated data, user | Saved model. |
| `delete_record` | Record, user | Unit. |

Return each result through `laravel::Result`; these functions may be async. A deletion replacement can retain a customer's order references while erasing contact data:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::update;

use crate::models::{Customer, CustomerPolicy, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    /// Erases the customer's personal data and keeps the row that their orders point to.
    async fn delete_record(mut customer: Customer, _user: &User) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer { name: "Erased customer".to_owned(), email, phone: None }).await
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The resource replacement applies to pages, modals and built-in actions. Create/save replacements also apply to import rows. A delete replacement replaces the actual deletion or trash move.

## Retain the surrounding guarantees

Authorization, form locks, version comparison, validation, data mutations and before hooks precede your function. Stale updates stop before invoking it. After it returns, the resource synchronizes relationships, advances an explicit version counter, dispatches events and runs after hooks.

Column-owned tenant data includes the current tenant key. A returned record belonging to another tenant is refused with `403`. Required transaction boundaries still cover the replacement, while external side effects need their own commit strategy.

## Replace one action's write

Use a built-in action's replacement option for a single placement:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::update;

use crate::models::{Customer, CustomerPolicy, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase)),
        )
    }

    async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer { name: "Erased customer".to_owned(), email, phone: None }).await
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
    }
}
# fn main() {}
```

`create_with` belongs to manager creation, which must attach the returned record to its owner. `save_with` belongs to manager or simple edit modals; an Edit action that opens a page rejects it at boot. `delete_with` changes that deletion action.

Signatures match the corresponding resource replacement. Import rows use resource replacements rather than action-specific callbacks. Managers can declare resource-style replacements too.

## Respect other resource kinds

Nested creation supplies the parent key itself and rejects `create_record`. Store-backed resources delegate to their store and reject replacement-write hooks. Use a store when the record source itself differs from a model.

Test the ordinary write and replacement failure paths. Returning an error should preserve the expected resource checks and transaction outcome rather than reporting a completed operation.


## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
