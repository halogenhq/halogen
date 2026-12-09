---
title: Delete, trash and restore records
description: Put deleted records in a trash, list it with a filter, restore a record from the delete's toast, and delete for good under the policy.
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

Send a deleted customer to the trash with their orders kept, let an admin restore them from the delete's own toast, and delete them for good when they ask to be forgotten.

Before you start: who may restore and delete for good is the resource's [policy](../users-and-access/policies.md), as for every other write.

## Add the trash's column

A record in the trash has its deletion time in a nullable column, `deleted_at` by convention. Add it with the schema builder's `soft_deletes()`:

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

Then give the model the field, after its other columns: `pub deleted_at: Option<Timestamp>`.

## Let the policy restore and delete for good

A resource with a trash asks its policy two more questions, and fails to compile without them: `restore(user, record)` and `force_delete(user, record)`, each returning what the policy's other methods may, a `bool` or an `Access`. Only an admin restores a customer or deletes one for good:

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

## Put deleted records in the trash

Name the column in `soft_deletes`, and give the list the [`TrashedFilter`](../tables/trashed-filter.md) and the actions that serve the trash:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

The column must be an `Option<Timestamp>`, or the resource fails to compile. A delete then sets it to the current time through the model's setter, rather than deleting the row.

## What the user sees

- **Delete** asks for no confirmation, since its toast takes it back. The toast stays until the user closes it, and offers **Restore** to a user whom the policy's `restore` allows. **Delete** doesn't show on a record in the trash.
- The filter offers **Without deleted records**, which is where the list starts, **With deleted records** and **Only deleted records**.
- **Restore** shows on the records in the trash alone, clears their column under the policy's `restore`, and its toast reads "Restored.".
- **Force delete** shows on the records in the trash alone. Once the user confirms, it deletes the row under the policy's `force_delete`, its toast reads "Deleted permanently.", and from the record's page it returns to the list.

The bulk forms do the same for each selected record. A record outside the trash refuses **Restore** and **Force delete**, as one inside refuses **Delete**; a bulk run skips each such record and goes on with the others.

Each write dispatches its event, so the [activity log](../realtime-and-collaboration/activity-log.md) shows it: a delete into the trash and a force delete dispatch `RecordDeleted`, and a restore dispatches `RecordUpdated`. The [hooks](lifecycle-hooks.md) `before_delete` and `after_delete` run around the move into the trash, and a resource's `delete_using` [replaces](replacing-writes.md) it.

## What leaves the trash out

The trash is out of sight wherever the panel reads the resource's records:

- the list, its tab counts, and the selection of every matching record;
- the resource's scoped query, which widgets and global search read;
- a relationship select's options of the model, and a relation manager's rows;
- a relationship's count, sum, average and existence columns, and `RepeatableEntry::relationship`, which count and list only the related records outside the trash.

A record's own pages and actions still reach a record in the trash by its key, within the resource's scope and the tenant, so **Restore** and **Force delete** work from its edit page too.

Your own queries of the model, such as the storefront's, leave the trash out themselves: `Customer::query().filter(Customer::deleted_at.is_null())`. laravel-rust's models have no soft deletes of their own, so Halogen keeps the trash through the model's public query and update API.

## Restore from a relation manager

When a relation manager's related resource soft-deletes its records, the manager's **Delete** puts a related record in the trash too, and its toast offers **Restore** under the related resource's policy, as the resource's own list does.

## Know the limits

- A [nested resource](nested-resources.md) deletes its records for good, so `soft_deletes` beside `parent` fails to compile: "a nested resource deletes its records for good: remove `soft_deletes`".
- A `TrashedFilter` on a resource without `soft_deletes` fails the boot, since there is no trash to list.
- A resource over a [record store](record-stores.md) has no trash: its store's delete is final.
- A force delete removes the row, so the database's foreign keys apply: the shop's orders reference their customer, and the database refuses to delete a customer who still has orders. Keep the policy's `force_delete` to records that nothing references, or let the foreign key cascade.

## Test the trash

Run the built-in actions as the panel does with `call_action::<CustomerResource, DeleteAction>(key, ())`, then read the list with a trashed filter and the toast's actions. [Test actions](../testing/actions.md) shows the requests and assertions.

## See also

- Reference: [`TrashedFilter`](../tables/trashed-filter.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Let users undo](../actions/undo.md)
- Testing: [Test actions](../testing/actions.md)
