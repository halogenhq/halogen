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
  - concepts/authorization
filament: Soft deletes
---

Keep deleted records in a trash that the team recovers from, and reserve permanent deletion for an explicit ability.

Read [Authorization](../concepts/authorization.md) and define the resource's policy before you show the recovery controls.

## Store the deletion time

Add a nullable deletion timestamp:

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

The model's field is `Option<Timestamp>`. Your application's own model queries don't inherit Halogen's trash condition; add it yourself outside the resource's queries.

## Authorize recovery and erasure

A resource with a trash requires both policy abilities:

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

A missing method fails compilation. Each ability returns the same denial types as the others.

## Configure the resource

Name the timestamp and add the filter and the actions:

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

**Delete** sets the timestamp. **Restore** clears it, and **Force delete** confirms a permanent removal. A bulk action checks each record and skips the records whose trash state it doesn't apply to.

The trash filter offers **Without deleted records**, **With deleted records** and **Only deleted records**, and a list without it leaves the trash out. A permanent deletion from a record page returns to the list.

## Restore from the delete's toast

A delete's toast offers **Restore** for a user whom `restore` allows, and stays until that user closes it. A user whom `restore` refuses gets the toast without it. The bulk delete's Restore puts back the records that it deleted, in one transaction.

A [relation manager](relation-managers.md) deletes through its related resource, so deleting a customer's order from the customer's Orders tab puts the order in the trash too. Its toast offers the same Restore, which the orders' resource holds under its own slug and checks against its own policy. [Let users undo](../actions/undo.md#restore-a-deleted-record) covers the offer and its expiry.

## Keep the trash out of related data

Every read that goes through the resource leaves its trash out: its scoped queries, the options of a relationship select or filter, a relation manager's rows and a View page's relationship entries.

A table of another resource leaves the trash out of its aggregates over this resource's records. The customers' list, for example, counts each customer's orders without the orders in the trash:

- `TextColumn::count`, `exists`, `sum` and `avg`, and `IconColumn::exists`.
- A sort by a count, which orders the rows by the count they show.

A [relationship column](../tables/relationship-columns.md) reads its related records without the trash condition: an order whose customer is in the trash still shows the customer's name, since the order points at it.

## Keep write history

A move to the trash and a permanent deletion dispatch `RecordDeleted`; a restore dispatches `RecordUpdated`. The delete hooks surround the move to the trash, and a replaced delete changes it. The activity log records each event. Record pages and action lookups still find a record in the trash inside the user's and the tenant's boundaries, which makes its recovery possible.

## Check configuration and retention rules

A manager takes its trash from its related resource. A nested resource refuses soft deletes, and a record store uses its own delete. A trash filter on a resource without a deletion column fails the boot check.

Foreign keys still constrain a permanent deletion. Shop can't erase a customer that an order references unless its database schema allows it. Align `force_delete` with your retention rules and relationships rather than treating it as an unconditional delete.

## Test the trash

Use [action assertions](../testing/actions.md) to delete, read the toast's restore control, recover the record and then query each state of the trash filter. Also test a user whom the policy refuses recovery and permanent deletion.

## See also

- Reference: [TrashedFilter](../tables/trashed-filter.md)
- How-to: [Let users undo](../actions/undo.md)
- How-to: [Manage related records](relation-managers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
