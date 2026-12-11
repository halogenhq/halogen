---
title: Replace a write
description: Replace model writes for a resource or one built-in action while keeping authorization, validation, hooks and events.
type: how-to
related:
  - core-concepts/writes
  - resources/lifecycle-hooks
  - actions/built-in-actions
  - resources/record-stores
prerequisites:
  - core-concepts/writes
---

Perform an insert, update or delete with application code while retaining the resource's checks and write events.

Before you start: [The life of a write](../core-concepts/writes.md) describes the pipeline. [Lifecycle hooks](lifecycle-hooks.md) surround a write; the functions here replace the write itself.

## Replace a create

Return a created model from `create_record(data, user)`. This example supplies an order number on the server:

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

The replacement receives valid `FormData<M>`. It is responsible for required model columns, so boot doesn't require every nonoptional, nondefaulted column to have a form field.

## Replace an update or a delete

| Function | Arguments | Result inside `laravel::Result` |
|---|---|---|
| `create_record` | Valid form data, user | Created model |
| `save_record` | Stored record, valid form data, user | Saved model |
| `delete_record` | Record, user | `()` |

Each function may be async. `delete_record` replaces either permanent deletion or the move to the [trash](soft-deletes.md). This example erases a customer's contact information while keeping their order references:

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

Resource replacements apply to its pages, modals and built-in actions. Create and save replacements also apply to [import rows](imports.md).

## What still runs around it

Authorization, [form locks](create-and-edit-pages.md), [version checks](stale-saves.md), validation and resource rules run before the replacement. So do data mutations and before hooks. Transactions cover the replacement when the resource's write path requires them.

For column-owned [tenant records](../panels/tenancy.md), the data contains the request's tenant key. Halogen checks ownership of the returned record and refuses a mismatched tenant with `403`.

After the replacement, Halogen syncs form relationships, advances an explicit version counter, dispatches the record event, records [activity](../realtime-and-collaboration/activity-log.md) and runs the after hook.

A [relation manager](relation-managers.md) can declare the same replacement functions for its writes.

## Replace the write of one action

Configure a built-in action through `add_with` and its `create_with`, `save_with` or `delete_with` when only that action should use a different write:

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

The `erase` helper is an ordinary resource method. It runs between the same checks and hooks as the resource replacement.

| Action option | Supported placement and behavior |
|---|---|
| `CreateAction::create_with` | Manager header; the returned record is attached or given the owner's foreign key |
| `EditAction::save_with` | Manager or simple-resource edit modal; page-opening Edit actions reject it at boot |
| `DeleteAction::delete_with` | That action's row or header placement |

Each option accepts an async function or closure with the corresponding resource replacement signature. Manager creation fails boot if the manager can't relate the returned record to its owner. Imports use resource replacements, not action-specific ones. [Simple resources](simple-resources.md) describes list modals.

## Know the limits

[Nested resources](nested-resources.md) supply their parent key during creation and reject `create_record`. [Store-backed resources](record-stores.md) delegate writes to the store and reject all three replacement functions.

A stale update stops before calling its replacement.

## See also

- How-to: [Run code before and after a write](lifecycle-hooks.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Build a resource over other data](record-stores.md)
