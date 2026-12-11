---
title: Delete, trash and restore records
description: Configure a trash, restore deleted records and authorize permanent deletion through built-in actions.
type: how-to
related:
  - tables/trashed-filter
  - actions/built-in-actions
  - actions/undo
  - users-and-access/policies
prerequisites:
  - core-concepts/authorization
filament: Soft deletes
---

Keep deleted customers in a recoverable trash and reserve permanent deletion for authorized users.

Before you start: define restore and permanent-delete access in the resource's [policy](../users-and-access/policies.md).

## Add the trash's column

Use a nullable deletion timestamp, conventionally `deleted_at`:

```rust,standalone_crate {title="database/migrations/2026_12_10_004000_add_deleted_at_to_customers_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.soft_deletes();
        })
        .await
}
# fn main() {}
```

Add `pub deleted_at: Option<Timestamp>` to the model.

## Let the policy restore and delete for good

Implement `restore(user, record)` and `force_delete(user, record)`. This policy reserves both for admins:

```rust,standalone_crate {title="src/models/customer.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Customer, User};

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _customer: &Customer) -> bool {
        true
    }

    pub fn delete(user: &User, _customer: &Customer) -> Access {
        admin(user, "Only an admin deletes a customer.")
    }

    pub fn restore(user: &User, _customer: &Customer) -> Access {
        admin(user, "Only an admin restores a customer.")
    }

    pub fn force_delete(user: &User, _customer: &Customer) -> Access {
        admin(user, "Only an admin deletes a customer for good.")
    }
}

fn admin(user: &User, denial: &'static str) -> Access {
    match user.is_admin() {
        true => Access::allow(),
        false => Access::deny(denial),
    }
}
# fn main() {}
```

These methods support the same return types as other abilities. A resource using soft deletes fails compilation if either method is absent.

## Put deleted records in the trash

Set `soft_deletes` to the nullable timestamp column and add the trash filter and actions:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Customers list with a Filters button and each customer’s name over their email."}
# use app::*;
use halogen::action::{
    ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction,
    ForceDeleteAction, ForceDeleteBulkAction, RestoreAction, RestoreBulkAction,
};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn, TrashedFilter};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name,
    soft_deletes = Customer::deleted_at
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name)
                .description(Customer::email)
                .searchable(),))
            .filters((TrashedFilter::new().label("Deleted customers"),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add::<DeleteAction>()
                .add::<RestoreAction>()
                .add::<ForceDeleteAction>(),
        )
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<DeleteBulkAction>()
            .add::<RestoreBulkAction>()
            .add::<ForceDeleteBulkAction>()
    }
}
# fn main() {}
```

The column must be `Option<Timestamp>`. **Delete** sets its time through the model setter instead of removing the row. [`TrashedFilter`](../tables/trashed-filter.md) controls which rows the list includes.

## What the user sees

| Operation | Available on | Result |
|---|---|---|
| **Delete** | Records outside the trash | Move to trash; persistent toast offers **Restore** when authorized |
| **Restore** | Trashed records | Clear the timestamp; show "Restored." |
| **Force delete** | Trashed records | Confirm, remove the row and show "Deleted permanently." |

Soft deletion needs no confirmation because the toast offers recovery. Permanent deletion from a record page returns to the list. Bulk actions apply the same rules per record and skip records in the wrong trash state.

The filter offers **Without deleted records**, **With deleted records** and **Only deleted records**. The first is the default.

Trash moves and permanent deletions dispatch `RecordDeleted`; restores dispatch `RecordUpdated`. The [activity log](../realtime-and-collaboration/activity-log.md) records those events. Delete [hooks](lifecycle-hooks.md) surround the trash move, and [`delete_record`](replacing-writes.md) can replace it.

## What leaves the trash out

Normal lists, tab counts, matching selections and scoped queries omit trashed records. Relationship pickers and manager rows do too. Related aggregates and `RepeatableEntry::relationship` count or list only records outside the trash.

Record pages and actions can still find a trashed key within the scope and tenant. That permits restoration and permanent deletion from Edit.

Application queries must add their own condition, such as `Customer::query().filter(Customer::deleted_at.is_null())`. Laravel for Rust models don't apply Halogen's trash boundary automatically.

## Restore from a relation manager

A manager inherits soft-delete behavior from the related resource. Deleting there moves the record to its trash, and the toast offers restoration under that resource's policy.

## Know the limits

A [nested resource](nested-resources.md) rejects `soft_deletes`; a [record store](record-stores.md) performs its store's deletion without a trash. A `TrashedFilter` without a soft-delete column prevents boot.

Permanent deletion is subject to database foreign keys. Shop can't remove a customer while orders still reference them unless the schema permits that operation. Align `force_delete` with the application's retention rules.

## Test the trash

Use `call_action::<CustomerResource, DeleteAction>(key, ())`, inspect the toast's restore action, and read the list with the trash filter. [Test actions](../testing/actions.md) covers these requests.

## See also

- Reference: [`TrashedFilter`](../tables/trashed-filter.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Let users undo](../actions/undo.md)
- Testing: [Test actions](../testing/actions.md)
