// Package admin holds the samples of the page "Layout" (docs/forms/layout.md)
// about grids and rows.
package admin

//#region forms/layout/grid-and-flex-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers puts a customer's fields on a grid.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
				form.NewGrid().Schema(
					form.NewTextInput(&c.Email).Email().Required(),
					form.NewTextInput(&c.Phone).Tel(),
				),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

//#endregion forms/layout/grid-and-flex-1

var panels = halogen.For[models.User]()
