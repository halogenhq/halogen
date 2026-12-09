---
title: Run code before and after a write
description: Validate write conditions, mutate form data, and run lifecycle hooks with the resource’s transaction and event handling.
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

Run checks and computed changes around resource writes, and perform follow-up work with the saved record.

Before you start: [The life of a write](../core-concepts/writes.md) explains the complete save path.

## Refuse a write

Return an error from a `before_*` hook to stop an authorized, validated operation. This customer can't be deleted while they have open orders:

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

The error appears in a danger toast. A client error preserves create or edit input. During a bulk delete, a refused record remains while processing continues for the others.

| Hook | Arguments | Operation |
|---|---|---|
| `before_create` | user | Create |
| `before_save` | stored record, user | Update |
| `before_delete` | record, user | Delete, including each bulk record |

Use the [policy](authorization.md) for access checks that should also hide the button. Hooks are appropriate for checks involving other application data.

## Run work after a write

An `after_*` hook receives the result of the operation. This hook removes a deleted product's photos:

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

| Hook | Record received |
|---|---|
| `after_create` | Created record, after relationship sync and event dispatch |
| `after_save` | Saved record, after relationship sync and event dispatch |
| `after_delete` | Copy of the deleted record, including each bulk deletion |

Each also receives the user. The [record event](../reference/events.md) is dispatched before the hook. Use listeners for work shared across application features.

## Change the form's values before they're written

Mutate validated values through `&mut FormData<M>`:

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

`mutate_before_create` receives data and the user. `mutate_before_save` also receives the stored record. `data.get` distinguishes a missing field from an empty optional value: those return `None` and `Some(None)` respectively. `data.set` requires the column's value type.

Only writable form columns reach the model setters. Other values are dropped, and the panel supplies tenant ownership itself. These mutations aren't validated again, so use them for computed values you trust.

## Change what the form shows

`mutate_before_fill(data, record, user)` changes initial values for Edit, View and simple-resource edit modals:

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

The user sees the resulting values; an edit can save them. This hook doesn't itself write the record.

## Where the hooks run

A resource create or update follows this order:

1. Authorize the operation; for updates, check form locks and the [version](stale-saves.md).
2. Validate fields and resource rules, check relationship choices, decode [extra inputs](../forms/extra-inputs.md) and store uploads.
3. Run `mutate_before_create` or `mutate_before_save`.
4. Run `before_create` or `before_save`.
5. Apply model setters or the [replacement write](replacing-writes.md), enforce tenant ownership and sync relationships.
6. Dispatch `RecordCreated`, or `RecordUpdated` when an update changed data.
7. Run `after_create` or `after_save`.

A delete runs `before_delete`, performs the deletion or move to the [trash](soft-deletes.md), dispatches `RecordDeleted`, then runs `after_delete`.

Resource pages, [simple-resource modals](simple-resources.md), built-in actions and [imports](imports.md) use this path. A custom action's `handle` performs its own write and doesn't invoke resource hooks.

## Errors and transactions

All hooks return `laravel::Result<()>` and may be async. An error stops the operation. Within a transaction it rolls back the write, including errors from an after hook.

Panel `database_transactions()` wraps hooks, relationship syncs and `at_dispatch` event listeners in the write transaction. Resource `database_transactions = true` or `false` overrides that preference. Other listeners run after commit. External effects such as mail aren't undone by database rollback.

Some operations require transactions regardless of that preference: many-to-many and has-many form syncs, version-checked updates, and updates on resources with a form lock or tree field.

## Take the extra inputs

With `input = ..`, create and update hooks can receive the typed input before the user. Examples include `before_create(input, user)` and `after_save(record, input, user)`. Without `input`, that argument fails compilation:

```text
`after_save` takes the resource's extra input before the user, which needs `#[halogen::resource(.., input = PostInput)]`
```

## Keep a hook's queries to the tenant

Custom queries don't inherit resource boundaries. In a panel with [tenants](../panels/tenancy.md), use `halogen::tenancy::key::<Tenant>()` to filter them or start from `OrderResource::scoped_query(user)?`. That helper includes tenant ownership, the query hook and exclusion of trashed records.

## Use something else when it fits

| Task | API |
|---|---|
| Fill a value from the creator | [`Hidden::fill_on_create`](../forms/hidden.md) |
| Clean or derive a field value | [Field transforms](../forms/transforming-values.md) |
| Validate using the record or user | Resource `rules`; see [Validate input](../forms/validation.md) |
| Prevent all form saves with a reason | [`form_locked`](create-and-edit-pages.md) |
| Perform a different insert, update or delete | [Replacement writes](replacing-writes.md) |

## Troubleshooting

### My hook never runs

Check its name and the operation being performed. The macro rejects close misspellings:

```text
`after_saved` isn't a function that the resource reads: did you mean `after_save`?
```

A custom action handler must perform or invoke its own application work.

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- How-to: [Replace a write](replacing-writes.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md#functions)
- Reference: [Events](../reference/events.md)
