// Package admin holds the customers' trash of the page "Soft deletes"
// (docs/resources/deleting-records.md).
package admin

//#region resources/soft-deletes/3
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
	//#region resources/listing-records/restore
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
	//#endregion resources/listing-records/restore

	return customers
}

//#endregion resources/soft-deletes/3

var panels = halogen.For[models.User]()
