# Deleting Records

Move records to the trash, find deleted records and decide who may restore or permanently delete them.

## Introduction

By default, deleting a record removes it from the database. If your team might delete the wrong customer, you may keep deleted records in a trash instead. This is called soft deleting.

Use `SoftDeletes` to tell Halogen which column holds the deletion time. To let your team find deleted customers again, add a `NewTrashedFilter` to the table:

```go title="admin/customers.go" preview="The Customers list with Filters open and a Deleted customers filter above two customer names and email addresses."
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers keeps a deleted customer in the trash, with their orders,
// until an admin restores them or deletes them for good.
func Customers() *halogen.Resource[models.Customer, models.User] {
	customers := panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny:     policies.ViewAnyCustomers,
			Create:      policies.CreateCustomer,
			Update:      policies.UpdateCustomer,
			Delete:      policies.DeleteCustomer,
			Restore:     policies.RestoreCustomer,
			ForceDelete: policies.ForceDeleteCustomer,
		}).
		SoftDeletes(func(c *models.Customer) **time.Time { return &c.DeletedAt }).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Description(&c.Email).Searchable()).
				Filters(table.NewTrashedFilter().Label("Deleted customers"))
		})
	customers.
		RecordActions(action.NewActionGroup(
			action.NewEditAction(),
			action.NewDeleteAction(),
			action.NewRestoreAction(),
			action.NewForceDeleteAction(),
		)).
		ToolbarActions(
			action.NewDeleteBulkAction(),
			action.NewRestoreBulkAction(),
			action.NewForceDeleteBulkAction(),
		)

	return customers
}

```

Deleting a customer sets the timestamp and takes the customer off the usual list. The row and its files stay. Restoring the customer clears the timestamp.

## Storing the deletion time

Add a nullable timestamp to the customers table in a migration:

```go title="database/migrations/migrations.go"

func addDeletedAtToCustomersTable(ctx context.Context) error {
	return schema.Alter(ctx, "customers", func(table *schema.Blueprint) {
		// When a customer was deleted, which keeps them in the trash, with
		// their orders.
		table.Timestamp("deleted_at").Nullable()
	})
}

```

Then add the column to the model as `DeletedAt *time.Time`.

## Deciding who can delete and restore records

Three abilities of the policy control the trash. `Delete` decides who may move a customer there, `Restore` who may bring one back, and `ForceDelete` who may remove one for good. In this example, all three are for admins:

```go title="policies/policies.go"


// ViewAnyCustomers lets the whole team list the customers.
func ViewAnyCustomers() auth.Ability[models.User] {
	return everyone
}

// CreateCustomer lets the whole team add a customer.
func CreateCustomer() auth.Ability[models.User] {
	return everyone
}

// UpdateCustomer lets the whole team change a customer.
func UpdateCustomer(*models.Customer) auth.Ability[models.User] {
	return everyone
}

// DeleteCustomer lets an admin delete a customer.
func DeleteCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes a customer.")
	}
}


// RestoreCustomer lets an admin take a customer out of the trash.
func RestoreCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin restores a customer.")
	}
}

// ForceDeleteCustomer lets an admin delete a customer for good.
func ForceDeleteCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes a customer for good.")
	}
}

```

A resource with soft deletes needs both recovery and permanent deletion abilities, even if you leave the buttons out.

## Offering actions on the list

You may choose the actions of each row using the `RecordActions` method, and those of a selection using `ToolbarActions`. The first example offers three pairs:

- `NewDeleteAction` and `NewDeleteBulkAction` move customers to the trash.
- `NewRestoreAction` and `NewRestoreBulkAction` bring deleted customers back.
- `NewForceDeleteAction` and `NewForceDeleteBulkAction` permanently remove customers that are already in the trash.

:::warning
Permanent deletion also removes the record's files, unless another record uses them. Your team can't undo it.
:::

To keep an upload after its record is gone, call `WithoutDeletingFilesWithRecord` on the [file field](../forms/file-upload.md#keep-or-remove-stored-files). If the disk fails to delete a file, Halogen dispatches [`FilesNotDeleted`](../reference/events.md).

After a delete, the [notification](../actions/results-and-undo.md) offers **Restore** to a user who may restore the customer. Deleting a record dispatches `RecordDeleted`, and restoring it dispatches `RecordUpdated`. You may [listen for these events](../reference/events.md) in your application.

If you [replace the delete](lifecycle-hooks.md#replacing-writes) with a write of your own, that write also decides whether to set the timestamp.

## When other records still use one

Your database may refuse a delete. For example, each order belongs to a customer. Unless the foreign key says what to do with the orders, the database keeps the customer.

Your team then sees "Other records use it. Change those first." and nothing changes. In a selection, the other records are deleted, and the message names the ones that stayed. An AI app gets the same reason with the error `refused`, and a script gets it with the status `409`.

You choose this behavior in the migration:

- To protect a record that others need, leave the foreign key without a rule or restrict it.
- To delete the other records too, use `CascadeOnDelete`.
- To empty their column instead, use `NullOnDelete`.

To explain what your team should do first, check it in a `BeforeDelete` [hook](lifecycle-hooks.md) or in your policy. The foreign key only matters for a permanent delete. A soft delete keeps the row.

## Finding deleted records

The trash filter reads the column you chose on the resource. If you add it to a resource without soft deletes, the panel refuses to boot.

You may change the filter's label using `Label`, and its key in the address using `Name`. The `FiltersLayout` method puts the [filters](../tables/filters.md) above the table, and `AlwaysVisible` shows this one even when the user hasn't picked it:

```go title="admin/products.go" preview="A Products list with the Deleted products filter open and set to Without deleted records."
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products keeps deleted products until an admin removes them permanently.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny:     policies.ViewAnyProducts,
			View:        policies.ViewProduct,
			Create:      policies.CreateProduct,
			Update:      policies.UpdateProduct,
			Delete:      policies.DeleteProduct,
			Restore:     policies.RestoreProduct,
			ForceDelete: policies.ForceDeleteProduct,
		}).
		SoftDeletes(func(p *models.Product) **time.Time { return &p.DeletedAt }).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable()).
				FiltersLayout(schema.FiltersLayoutAboveContent).
				Filters(table.NewTrashedFilter().Name("deleted").Label("Deleted products").AlwaysVisible())
		}).
		RecordActions(action.NewActionGroup(
			action.NewDeleteAction(),
			action.NewRestoreAction(),
			action.NewForceDeleteAction(),
		))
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

```go title="policies/policies.go"

// RestoreProduct lets an admin return a product to the catalog.
func RestoreProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

// ForceDeleteProduct lets an admin permanently remove a deleted product.
func ForceDeleteProduct(*models.Product) auth.Ability[models.User] {
	return keepsCatalog
}

```

## Keeping deleted records out of related data

An order still shows the name of a deleted customer, so your team knows who placed it. But nobody can choose that customer for another order.

Relationship selects, relation managers and [columns that list several related records](../tables/relationship-columns.md) leave out deleted records. So do columns that count, check, total or average them: `NewCountTextColumn`, `NewExistsTextColumn` or `NewExistsIconColumn`, `NewSumTextColumn` and `NewAvgTextColumn`. To get the same result in your own code, use the [scoped query](../users/authorization.md).

A [nested resource](nested-resources.md) keeps a trash for each parent record. Its trash filter finds the deleted records of the parent you opened. While the parent itself is in the trash, its own page still opens, but its nested pages and its [record pages](record-pages.md) answer `404` until you restore it.

A [record store](custom-data-sources.md) decides how to delete its own records.

## Available methods

These methods control which records your team can delete, find and restore.

| Option | Method | Does |
|---|---|---|
| Timestamp | `SoftDeletes` | Keep the record and set its deletion time. |
| Permissions | `Delete`, `Restore`, `ForceDelete` | Authorize each operation separately. |
| Placement | `RecordActions`, `ToolbarActions` | Offer actions for one row or a selection. |
| Trash | `NewDeleteAction`, `NewDeleteBulkAction` | Move active records to the trash. |
| Recovery | `NewRestoreAction`, `NewRestoreBulkAction` | Clear the deletion time. |
| Permanent deletion | `NewForceDeleteAction`, `NewForceDeleteBulkAction` | Remove deleted records and their files. |
| Files | `WithoutDeletingFilesWithRecord` | Keep an upload after permanent deletion. |
| Filter | `NewTrashedFilter` | Show active records, deleted records or both. |
| Filter display | `Name`, `Label`, `FiltersLayout`, `AlwaysVisible` | Set the key, label and placement. |
| Related records | `NewCountTextColumn`, `NewExistsTextColumn`, `NewExistsIconColumn` | Count active records or check for one. |
| Related values | `NewSumTextColumn`, `NewAvgTextColumn`, `NewMaxTextColumn`, `NewMinTextColumn` | Total, average or compare active records' values. |
