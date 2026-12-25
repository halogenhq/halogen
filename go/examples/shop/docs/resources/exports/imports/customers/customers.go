// Package admin holds the customers that a spreadsheet adds and updates of the
// page "Importing" (docs/resources/importing.md).
package admin

//#region resources/exports/imports-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the shop's customers, whom a spreadsheet adds and updates.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Import(func(c *models.Customer) *imports.Importer {
			return imports.New(
				imports.NewColumn(&c.Name).RequiredMapping().Example("Olivia Martin"),
				imports.NewColumn(&c.Email).
					RequiredMapping().
					Guess("E-mail", "Email address").
					Example("olivia@example.com"),
				imports.NewColumn(&c.Phone).Sensitive().IgnoreBlankState(),
				imports.NewColumn(&c.Country).RequiredMapping().Example("Canada"),
			).ResolveRecord(&c.Email)
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable(), table.NewTextColumn(&c.Email))
		})
}

//#endregion resources/exports/imports-1
