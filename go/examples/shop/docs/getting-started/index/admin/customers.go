// Package admin holds the customers resource of the Go edition's page
// "Introduction" (docs/go/getting-started/index.md).
package admin

//#region getting-started/index/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers lists the shop's customers with how many orders each placed,
// and writes their name, email and country.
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
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
				table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
			)
		})
}

//#endregion getting-started/index/1

var panels = halogen.For[models.User]()
