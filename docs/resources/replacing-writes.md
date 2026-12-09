---
title: Replace a write
description: Create, update or delete a resource's records with your own code, while authorization, validation, hooks, events and the activity log still run.
type: how-to
related:
  - core-concepts/writes
  - resources/lifecycle-hooks
  - actions/built-in-actions
  - resources/record-stores
prerequisites:
  - core-concepts/writes
---

Number the orders that the team enters as the store numbers its own, or erase a customer's personal data rather than deleting their row, with every check around the write kept.

Before you start: a write has three parts that you change apart. [Lifecycle hooks](lifecycle-hooks.md) prepare it and follow it up; this page replaces the part in the middle, the model's insert, update or delete. [The life of a write](../core-concepts/writes.md) shows all three.

## Replace a create

`create_using` receives the form's valid values and the user, and returns the record it created. The store numbers its orders in sequence, so an order the team enters takes the next number rather than one typed in the form:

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
    async fn create_using(data: FormData<Order>, _user: &User) -> laravel::Result<Order> {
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

The form has no number field. A model's create must write every column that is neither an `Option` nor `#[default]`, and the boot check fails a form that could leave one out, but a replaced create writes its columns itself, so the check doesn't ask the form for them.

## Replace an update or a delete

The three functions, each `async` or not, and each returning a `laravel::Result`:

| Function | Replaces | Receives | Returns |
|---|---|---|---|
| `create_using(data, user)` | The model's insert | The form's valid values, a `FormData<M>` | The created record |
| `save_using(record, data, user)` | The model's update | The record as stored, and the form's valid values | The saved record |
| `delete_using(record, user)` | The model's delete, or its move to the [trash](soft-deletes.md) | The record | `()` |

A customer who asks the shop to forget them is erased rather than deleted: their name and contact details go, and their orders stay for the accounts.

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
    async fn delete_using(mut customer: Customer, _user: &User) -> laravel::Result<()> {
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

The replacement serves every page and modal of the resource: the row's **Delete**, the edit page's, the bulk delete's for each selected record, and an [import's](imports.md) rows for a create or an update.

## What still runs around it

A replacement takes the place of the model's write and of nothing else, so no write skips the steps around it:

- The policy authorizes the write. An update checks the [locked form](create-and-edit-pages.md) and the record's [version](stale-saves.md), and the form and the resource's `rules` validate the input.
- `mutate_before_*` changes the data that the replacement receives, and the `before_*` hook runs.
- The write runs in the same transaction as the rest of the save, when the panel's `database_transactions()` or the resource's `database_transactions = true` gives it one, so an error from the replacement rolls back everything around it.
- On a resource whose records a [tenant](../panels/tenancy.md) owns through a column, the data holds the request's tenant's key in that column, whatever the form sent. Once the replacement returns, the panel checks that the tenant owns the record it wrote, and fails the write with a `403` when it doesn't.
- Once the replacement returns, the relationships that the form edits are synced with the record it returned, the counter of `version = ..` counts the save, the write's event is dispatched, the [activity log](../realtime-and-collaboration/activity-log.md) records it, and the `after_*` hook runs.

A [relation manager](relation-managers.md) declares `create_using`, `save_using` and `delete_using` in its own `impl` as a resource does, for the related records it writes.

## Replace the write of one action

`CreateAction::using`, `EditAction::using` and `DeleteAction::using` replace the write for one action alone, and leave the resource's pages and imports on theirs. Each takes an `async fn` or an async closure of the same shape as the resource's replacement, through `add_with`:

| Method | Where it runs |
|---|---|
| `CreateAction::using(write)` | A relation manager's header. The manager then relates the record that `write` returns to the owner: it attaches it through a `#[belongs_to_many]` relation, unless the owner has it already, or writes the owner's key into the manager's `foreign_key`. A manager that could do neither fails to boot. |
| `EditAction::using(write)` | Where the action edits in a modal: a relation manager's rows and a [simple resource's](simple-resources.md) list. A resource whose `EditAction` opens its edit page fails to boot with one, since that page saves through the resource's `save_using`. |
| `DeleteAction::using(write)` | The rows and headers that list it, between `before_delete` and `after_delete`. |

The customers list erases a customer from its rows, while the edit page's **Delete** keeps the model's delete:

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
                .add_with::<DeleteAction>(DeleteAction::using(Self::erase)),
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

`erase` is the resource's own function: the macro reads only the functions it knows by name, so any other function in the `impl` is yours to call. An action's write runs inside the same path as the resource's, with the same authorization, transaction, hooks, event and log. An import never writes through an action's replacement, only through the resource's.

## Know the limits

- A [nested resource](nested-resources.md) creates its records under the parent record that binds them, so `create_using` on one fails to compile.
- A resource over a [record store](record-stores.md) has no model write to replace: its store performs every write, and `create_using`, `save_using` and `delete_using` there fail to compile.
- A replacement runs once its record has passed the version check, so it never sees a stale save.

## See also

- How-to: [Run code before and after a write](lifecycle-hooks.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Build a resource over other data](record-stores.md)
