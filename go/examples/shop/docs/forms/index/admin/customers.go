// Package admin holds the customers' resource of the page "Forms"
// (docs/forms/index.md).
package admin

//#region forms/index/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers lets the team manage the shop's customers.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(customerForm).
		Table(customerTable)
}

func customerForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Phone).Tel().MaxLength(32),
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	)
}

func customerTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable())
}

//#endregion forms/index/2

var panels = halogen.For[models.User]()
