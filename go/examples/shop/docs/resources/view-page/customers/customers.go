// Package admin holds the customers resource of the Go edition's page "Add a
// View page" (docs/go/resources/view-page.md), whose pages lead to no other
// customer.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers opens a customer for the call that the user is on.
func Customers() *Resource[models.Customer] {
	//#region resources/view-page/without-record-navigation
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		WithoutRecordNavigation().
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		//#endregion resources/view-page/without-record-navigation
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}
