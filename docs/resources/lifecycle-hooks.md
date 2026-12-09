---
title: Run code before and after a write
description: Refuse a create, save or delete, change the form's values before they're written, and run work once a record is saved or deleted.
type: how-to
related:
  - core-concepts/writes
  - resources/replacing-writes
  - forms/transforming-values
  - resources/resource-attribute
prerequisites:
  - core-concepts/writes
filament: Lifecycle hooks
---

Refuse to delete a customer whose orders are still open, date an order the moment it ships, and clean up a product's photos once it's deleted.

Before you start: the steps of a write, and where each hook runs among them, are in [The life of a write](../core-concepts/writes.md).

## Refuse a write

A `before_*` hook runs once the policy has allowed the write and the input is valid, and an error from it stops the write. A customer with an order still to ship stays:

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

The user stays where they were, and the message shows in a danger toast. A client error such as `abort_with(409, ..)` returns a create or edit form with the user's input still in place. A bulk delete goes on past a record whose `before_delete` fails: that record stays, the others are deleted, and the toast counts it among the failed.

There is a hook before each kind of write:

| Hook | Receives | Runs |
|---|---|---|
| `before_create` | the user | Before a create |
| `before_save` | the record as stored, the user | Before an update, with the record before the save |
| `before_delete` | the record, the user | Before a delete, a bulk delete's of each record |

A refusal that only depends on who the user is belongs in the [policy](authorization.md), which also hides the button. A `before_*` hook is for what the policy can't see: the record's other data, counts, or what the user changed.

## Run work after a write

An `after_*` hook receives the saved record. When a product is deleted, its photos leave the `public` disk:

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

| Hook | Receives | Runs |
|---|---|---|
| `after_create` | the created record, the user | After a create, once its relationships are synced and its event dispatched |
| `after_save` | the saved record, the user | After an update, likewise |
| `after_delete` | a copy of the record as it was, the user | After a delete, a bulk delete's of each record |

The write's [event](../reference/events.md) is dispatched before the `after_*` hook runs. Work that other parts of the application react to, such as an email or a search index, often reads better as a listener of that event, since it then follows writes from every page, modal and import.

## Change the form's values before they're written

`mutate_before_create` and `mutate_before_save` receive the form's valid values as a `&mut FormData<M>`, and change what the model's setters write. An order that the team marks as shipped without a time is dated with the time of the save:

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

`data.get(Order::status)` is `None` when the form has no value for the column, and the column's value otherwise, so an `Option` column reads as `Some(None)` when it's empty. `data.set` takes a value of the column's type. The write takes the form's columns and no others: a value set on a column that no field of the form writes is dropped, and so is the column that holds a record's tenant, which the panel writes itself.

These hooks run after validation, so what they set isn't validated again. Keep them to values you compute, not values you take from elsewhere in the input.

## Change what the form shows

`mutate_before_fill(data, record, user)` runs before the edit page, the View page or a simple resource's edit modal shows a record. It changes the values the form starts from, so the user sees the change and a save writes it. Orders brought over from the shop's old system were shipped without a time; one of them opens with the time it was placed, for the team to correct and save:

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

## Where the hooks run

A create or an update goes through these steps, each hook in its own:

1. The policy authorizes the write. An update then refuses a record whose [form is locked](create-and-edit-pages.md), locks the record's row and compares its [version](stale-saves.md).
2. The form's fields and the resource's `rules` validate the input. Relationship choices are checked against the related resource's scope, [extra inputs](../forms/extra-inputs.md) are decoded, and uploads are stored.
3. `mutate_before_create(data, user)` or `mutate_before_save(data, record, user)` changes the data.
4. `before_create(user)` runs, or `before_save(record, user)` with the record as it stood before the save.
5. The model's setters write the record, one per field, so the model's own events run as for any other write. A [replaced write](replacing-writes.md) writes it in their place. A tenant-owned resource writes the request's tenant in and checks that the tenant owns what was written. The relationships the form edits are then synced.
6. The write's event is dispatched: `RecordCreated`, or `RecordUpdated` when the save changed something.
7. `after_create(record, user)` or `after_save(record, user)` receives the saved record.

A delete runs `before_delete(record, user)`, deletes the record through the model, a `delete_using` or into the [trash](soft-deletes.md), dispatches `RecordDeleted`, and runs `after_delete(record, user)`.

The same steps run wherever the resource writes: its pages, a [simple resource's](simple-resources.md) modals, an [import's](imports.md) rows, and the built-in actions. An action's own `handle` is the action's write, and runs none of the resource's hooks.

## Errors and transactions

Every hook returns `laravel::Result<()>`, and every one may be `async`. An error stops the write, and inside a transaction rolls it back.

With the panel's `database_transactions()`, each write runs in one database transaction with its hooks, its relationship syncs and the listeners of its event marked `at_dispatch`, so an `after_save` that fails undoes the save. `database_transactions = false` or `true` on the resource decides for it alone: a resource whose `after_create` sends mail or calls another service can opt out, so the write doesn't hold its transaction open while it waits. Listeners that aren't `at_dispatch` run after the transaction commits.

Some writes run in a transaction whatever you set: a save that syncs a many-to-many field or a has-many repeater, an update with a version to check, and every update of a resource with `form_locked` or a tree in its form.

## Take the extra inputs

On a resource with `input = ..`, the hooks that run around a create or an update may take the [extra inputs](../forms/extra-inputs.md) as the argument before the user, typed as the input struct: `before_create(input, user)`, `after_save(record, input, user)`, `mutate_before_save(data, record, input, user)`. Without `input`, that extra argument fails to compile:

```text
`after_save` takes the resource's extra input before the user, which needs `#[halogen::resource(.., input = PostInput)]`
```

## Keep a hook's queries to the tenant

A hook's own queries run as you write them, across every tenant. In a panel with [tenants](../panels/tenancy.md), narrow them with `halogen::tenancy::key::<Tenant>()`, or start from the resource's `scoped_query(user)`, as in `OrderResource::scoped_query(user)?`, which holds the resource's `query` scope, the request's tenant and nothing from the trash. A count or a lookup then stays within the request's tenant.

## Use something else when it fits

| You want | Use |
|---|---|
| A value set from who creates the record | `Hidden::fill_on_create`, on the field ([`Hidden`](../forms/hidden.md)) |
| One field's value cleaned or derived | The field's own transform ([Transform values on the way in and out](../forms/transforming-values.md)) |
| A rule that needs the user or the record | The resource's `rules` ([Validate input](../forms/validation.md)) |
| A form nobody may save, with a reason | `form_locked` ([Customize the Create and Edit pages](create-and-edit-pages.md)) |
| A different write altogether | `create_using`, `save_using`, `delete_using` ([Replace a write](replacing-writes.md)) |

## Troubleshooting

### My hook never runs

The macro recognizes a hook by its name, so a misspelt one would be an ordinary method that nothing calls. A name close to a hook's fails to compile instead:

```text
`after_saved` isn't a function that the resource reads: did you mean `after_save`?
```

A hook doesn't run for an action's own `handle`, such as **Mark as shipped**, which writes the record itself.

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- How-to: [Replace a write](replacing-writes.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md#functions)
- Reference: [Events](../reference/events.md)
