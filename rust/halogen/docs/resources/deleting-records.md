# Deleting Records

Move records to the trash, find deleted records and decide who may restore or permanently delete them.

## Introduction

By default, deleting a record removes it from the database. If your team might delete the wrong customer, you may keep deleted records in a trash instead. This is called soft deleting.

Use `soft_deletes` to tell Halogen which column holds the deletion time. To let your team find deleted customers again, add a `TrashedFilter::new` to the table:

```rs title="src/admin/resources/customers.rs" preview="The Customers list with Filters open and a Deleted customers filter above two customer names and email addresses."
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
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns([TextColumn::new(Customer::name)
                .description(Customer::email)
                .searchable()])
            .filters([TrashedFilter::new().label("Deleted customers")])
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
```

Deleting a customer sets the timestamp and takes the customer off the usual list. The row and its files stay. Restoring the customer clears the timestamp.

## Storing the deletion time

Add a nullable timestamp to the customers table in a migration:

```rs title="database/migrations/2026_12_10_004000_add_deleted_at_to_customers_table.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("customers", |table| {
            table.soft_deletes();
        })
        .await
}
```

Then add the column to the model as `deleted_at: Option<Timestamp>`.

## Deciding who can delete and restore records

Three abilities of the policy control the trash. `delete` decides who may move a customer there, `restore` who may bring one back, and `force_delete` who may remove one for good. In this example, all three are for admins:

```rs title="src/models/customer.rs"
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
    if user.is_admin() {
        Access::allow()
    } else {
        Access::deny(denial)
    }
}
```

A resource with soft deletes needs both recovery and permanent deletion abilities, even if you leave the buttons out.

## Offering actions on the list

You may choose the actions of each row using the `record_actions` method, and those of a selection using `toolbar_actions`. The first example offers three pairs:

- `DeleteAction` and `DeleteBulkAction` move customers to the trash.
- `RestoreAction` and `RestoreBulkAction` bring deleted customers back.
- `ForceDeleteAction` and `ForceDeleteBulkAction` permanently remove customers that are already in the trash.

:::warning
Permanent deletion also removes the record's files, unless another record uses them. Your team can't undo it.
:::

To keep an upload after its record is gone, call `without_deleting_files_with_record` on the [file field](../forms/file-upload.md#keep-or-remove-stored-files). If the disk fails to delete a file, Halogen dispatches [`FilesNotDeleted`](../reference/events.md).

After a delete, the [notification](../actions/results-and-undo.md) offers **Restore** to a user who may restore the customer. Deleting a record dispatches `RecordDeleted`, and restoring it dispatches `RecordUpdated`. You may [listen for these events](../reference/events.md) in your application.

If you [replace the delete](lifecycle-hooks.md#replacing-writes) with a write of your own, that write also decides whether to set the timestamp.

## When other records still use one

Your database may refuse a delete. For example, each order belongs to a customer. Unless the foreign key says what to do with the orders, the database keeps the customer.

Your team then sees "Other records use it. Change those first." and nothing changes. In a selection, the other records are deleted, and the message names the ones that stayed. An AI app gets the same reason with the error `refused`, and a script gets it with the status `409`.

You choose this behavior in the migration:

- To protect a record that others need, leave the foreign key without a rule or restrict it.
- To delete the other records too, use `cascade_on_delete`.
- To empty their column instead, use `null_on_delete`.

To explain what your team should do first, check it in a `before_delete` [hook](lifecycle-hooks.md) or in your policy. The foreign key only matters for a permanent delete. A soft delete keeps the row.

## Finding deleted records

The trash filter reads the column you chose on the resource. If you add it to a resource without soft deletes, the panel refuses to boot.

You may change the filter's label using `label`, and its key in the address using `name`. The `filters_layout` method puts the [filters](../tables/filters.md) above the table, and `always_visible` shows this one even when the user hasn't picked it:

```rs title="src/admin/resources/products.rs" preview="A Products list with the Deleted products filter open and set to Without deleted records."
use halogen::action::{
    ActionGroup, Actions, DeleteAction, ForceDeleteAction, RestoreAction,
};
use halogen::form::{Form, TextInput};
use halogen::table::{FiltersLayout, Table, TextColumn, TrashedFilter};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name,
    soft_deletes = Product::deleted_at
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns([TextColumn::new(Product::name).searchable()])
            .filters_layout(FiltersLayout::AboveContent)
            .filters([TrashedFilter::new()
                .name("deleted")
                .label("Deleted products")
                .always_visible()])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<DeleteAction>()
                .add::<RestoreAction>()
                .add::<ForceDeleteAction>(),
        )
    }
}
```

On a narrow screen, the filters open from the **Filters** button.

The list always starts with active records, and you can't change that. To link to deleted ones, add the filter to the address. Its key is `filter[trashed]`, or `filter[deleted]` in this example:

| Value | Records shown |
|---|---|
| Missing or unrecognized | Active records |
| `1` or `true` | Active and deleted records |
| `0` or `false` | Deleted records only |

As with customers, the product policy decides who may restore and permanently delete:

```rs title="src/models/product.rs"
use laravel::auth::{Access, policy};

use crate::models::{Product, User};

pub struct ProductPolicy;
#[policy]
impl ProductPolicy {
    // view_any, create, update and delete, then the two abilities of the trash:

    pub fn restore(user: &User, _product: &Product) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        }
    }

    pub fn force_delete(user: &User, _product: &Product) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        }
    }
}
```

## Keeping deleted records out of related data

An order still shows the name of a deleted customer, so your team knows who placed it. But nobody can choose that customer for another order.

Relationship selects, relation managers and [columns that list several related records](../tables/relationship-columns.md) leave out deleted records. So do columns that count, check, total or average them: `TextColumn::count`, `TextColumn::exists` or `IconColumn::exists`, `TextColumn::sum` and `TextColumn::avg`. To get the same result in your own code, use the [scoped query](../users/authorization.md).

A [nested resource](nested-resources.md) keeps a trash for each parent record. Its trash filter finds the deleted records of the parent you opened. While the parent itself is in the trash, its own page still opens, but its nested pages and its [record pages](record-pages.md) answer `404` until you restore it.

A [record store](custom-data-sources.md) decides how to delete its own records.

## Available methods

These methods control which records your team can delete, find and restore.

| Option | Method | Does |
|---|---|---|
| Timestamp | `soft_deletes` | Keep the record and set its deletion time. |
| Permissions | `delete`, `restore`, `force_delete` | Authorize each operation separately. |
| Placement | `record_actions`, `toolbar_actions` | Offer actions for one row or a selection. |
| Trash | `DeleteAction`, `DeleteBulkAction` | Move active records to the trash. |
| Recovery | `RestoreAction`, `RestoreBulkAction` | Clear the deletion time. |
| Permanent deletion | `ForceDeleteAction`, `ForceDeleteBulkAction` | Remove deleted records and their files. |
| Files | `without_deleting_files_with_record` | Keep an upload after permanent deletion. |
| Filter | `TrashedFilter::new` | Show active records, deleted records or both. |
| Filter display | `name`, `label`, `filters_layout`, `always_visible` | Set the key, label and placement. |
| Related records | `TextColumn::count`, `TextColumn::exists`, `IconColumn::exists` | Count active records or check for one. |
| Related values | `TextColumn::sum`, `avg`, `max`, `min` | Total, average or compare active records' values. |
