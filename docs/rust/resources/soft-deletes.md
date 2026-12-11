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

Retain deleted records in a recoverable trash and reserve permanent deletion for an explicit ability.

Read [Authorization](../concepts/authorization.md) and define the resource policy before exposing recovery controls.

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

The model field is `Option<Timestamp>`. Application model queries don't inherit Halogen's trash condition; add it explicitly outside resource queries.

## Authorize recovery and erasure

Soft-delete resources require both policy abilities:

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

Missing methods fail compilation. The policy can return the same denial types as other abilities.

## Configure the resource

Select the timestamp and add the filter and actions:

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

**Delete** sets the timestamp. **Restore** clears it, while **Force delete** confirms permanent removal. Bulk operations check each record and skip records in an inapplicable trash state.

The trash filter offers **Without deleted records**, **With deleted records** and **Only deleted records**. Normal lists omit trash. A soft deletion offers a persistent recovery toast when restore is authorized; permanent deletion from a record page returns to List.

## Retain write history

Trash moves and permanent deletion dispatch `RecordDeleted`; restoration dispatches `RecordUpdated`. Delete hooks surround the trash move, and a delete replacement can change it. Activity logging records the corresponding events.

Normal scoped queries, relationship options, manager rows, related aggregates and repeatable relationship entries exclude trashed records. Record pages and action lookups can still find trashed keys inside user and tenant boundaries, permitting recovery.

## Check configuration and retention rules

A manager inherits trash behaviour from its related resource. Nested resources reject soft deletes; record stores use their own delete operation. A trash filter without a configured deletion column fails boot.

Foreign keys still constrain permanent deletion. Shop can't erase a referenced customer unless its database schema permits it. Align `force_delete` with retention rules and relationships rather than treating it as an unconditional delete.

Use [action assertions](../testing/actions.md) to delete, inspect the restore control, recover and then query each trash-filter state. Also test a user denied recovery and permanent deletion.


## See also

- Reference: [TrashedFilter](../tables/trashed-filter.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
