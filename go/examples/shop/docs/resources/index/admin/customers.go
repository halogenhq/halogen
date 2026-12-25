// Package admin defines the customer resource for the Resources guide.
package admin

//#region resources/index/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

// Customers lets the team maintain contact details and compare order counts.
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
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	)
}

func customerTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name).Sortable().Searchable(),
		table.NewTextColumn(&c.Country).Sortable(),
		table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
	)
}

//#endregion resources/index/2
