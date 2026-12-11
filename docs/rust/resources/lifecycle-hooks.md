---
title: Run code around a write
description: Validate write conditions, mutate form data, and run lifecycle hooks with the resource’s transaction and event handling.
type: how-to
related:
  - concepts/writes
  - resources/replacing-writes
  - forms/transforming-values
  - resources/definition
prerequisites:
  - concepts/writes
filament: Lifecycle hooks
---

Run application checks and follow-up work around resource writes without replacing their authorization and validation.

Read [The life of a write](../concepts/writes.md) for the full pipeline. Use [policies](authorization.md) when a refusal should also hide an operation's control.

## Refuse a validated write

A before hook can reject an operation because of related application data:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    /// A customer whose order hasn't shipped yet stays, so the order keeps its address.
    async fn before_delete(customer: &Customer, _user: &User) -> laravel::Result<()> {
        let open = Order::query()
            .filter(Order::customer_id.eq(customer.id))
            .filter(Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]))
            .count()
            .await?;
        if open > 0 {
            return Err(laravel::abort_with(
                409,
                format!(
                    "{} has {open} orders to ship. Ship or cancel them first.",
                    customer.name
                ),
            ));
        }
        Ok(())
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

The error stops the write and produces a danger toast; client errors retain form input. Bulk deletion can retain a refused record while continuing other records.

| Hook | Arguments |
|---|---|
| `before_create` | user |
| `before_save` | stored record, user |
| `before_delete` | record, user |

## Run follow-up work

After hooks receive the resulting record, or the deleted record's copy:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::storage;

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    async fn after_delete(product: &Product, _user: &User) -> laravel::Result<()> {
        let disk = storage::disk("public")?;
        for path in product.images.iter().flat_map(|images| images.iter()) {
            disk.delete(path).await?;
        }
        Ok(())
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).sortable().searchable(),))
    }
}
# fn main() {}
```

`after_create`, `after_save` and `after_delete` also receive the user. Relationship synchronization and record event dispatch precede after hooks. Shared reactions belong in event listeners.

An external file deletion isn't rolled back with a database transaction. Choose after-commit or queued work when the effect must wait for committed data.

## Change validated values [#change-the-forms-values-before-theyre-written]

Use `FormData<M>` for typed mutation:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{DateTimePicker, Form, FormData, TextInput, ToggleButtons};
use halogen::table::{Table, TextColumn};
use laravel::time::Timestamp;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn mutate_before_create(
        data: &mut FormData<Order>,
        _user: &User,
    ) -> laravel::Result<()> {
        stamp_shipment(data);
        Ok(())
    }

    fn mutate_before_save(
        data: &mut FormData<Order>,
        _order: &Order,
        _user: &User,
    ) -> laravel::Result<()> {
        stamp_shipment(data);
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            ToggleButtons::new(Order::status).options(OrderStatus::options()),
            DateTimePicker::new(Order::shipped_at),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}

/// Dates an order that the form ships without a time.
fn stamp_shipment(data: &mut FormData<Order>) {
    if data.get(Order::status) == Some(OrderStatus::Shipped)
        && data.get(Order::shipped_at) == Some(None)
    {
        data.set(Order::shipped_at, Some(Timestamp::now()));
    }
}
# fn main() {}
```

`mutate_before_create(data, user)` and `mutate_before_save(data, record, user)` run before the write. `get` distinguishes absent input from an empty optional value; `set` requires the column's type. Mutations aren't validated again, so supply trusted computed values. Only writable form columns reach model setters; tenant ownership comes from the panel.

## Change initial form values [#change-what-the-form-shows]

`mutate_before_fill` changes what Edit, View and simple edit modals display:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, FormData, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn mutate_before_fill(
        data: &mut FormData<Order>,
        order: &Order,
        _user: &User,
    ) -> laravel::Result<()> {
        let left = matches!(order.status, OrderStatus::Shipped | OrderStatus::Delivered);
        if left && order.shipped_at.is_none() {
            data.set(Order::shipped_at, Some(order.placed_at));
        }
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20),
            DateTimePicker::new(Order::shipped_at),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

It doesn't write the record. The edited values can subsequently be saved through the normal path.

## Keep operation order explicit

Create and update authorize, check applicable locks/versions, validate and decode input, store uploads, mutate values, run before hooks, write, synchronize relationships, dispatch events and run after hooks. Updates dispatch `RecordUpdated` only when data changes.

Delete runs its before hook, deletes or moves to trash, dispatches `RecordDeleted` and runs its after hook. Resource pages, simple modals, built-in writes and import rows use this path. Custom action handlers perform their own work and don't automatically invoke resource hooks.

## Errors and transactions

Hooks return `laravel::Result<()>` and may be async. An error inside a transaction rolls back database work, including when an after hook fails. Panel transactions can be overridden per resource. Version checks, form locks and relationship synchronization can require transactions regardless of preference.

Listeners marked for dispatch run inside the write transaction; other listeners wait for commit. External side effects still need an explicit delivery strategy.

## Read extra input

A resource declaring `input` can pass its typed value immediately before the user in create/update hooks. Without that declaration, an extra hook argument is rejected:

```text
`after_save` takes the resource's extra input before the user, which needs `#[halogen::resource(.., input = PostInput)]`
```

Imports provide serde defaults for extra input. Tenant-sensitive application queries must establish their own boundary, using a scoped resource query or the identified tenant key.

## Troubleshooting

Near-miss hook names fail compilation rather than becoming unused callbacks:

```text
`after_saved` isn't a function that the resource reads: did you mean `after_save`?
```

If a hook doesn't run, check the operation and entry point. A custom action's handler doesn't become a resource save merely because it updates the same model.


## See also

- Reference: [Events](../reference/events.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
