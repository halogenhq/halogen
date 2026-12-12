// Package admin holds the samples of the Go edition's page "Customize the
// Edit page" (docs/go/resources/edit-page.md) that a panel's package holds.
package admin

//#region resources/edit-page/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers is the people who buy from the shop, whose edit page goes back
// to the list once it saves one.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return halogen.NewResource[models.Customer, models.User]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		EditPageRedirectFunc(func(*models.Customer) halogen.RedirectPage {
			return halogen.RedirectPageIndex
		}).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}

//#endregion resources/edit-page/1

//#region resources/edit-page/4

// NarrowForm keeps the customer's short form at a readable width.
func NarrowForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	).MaxWidth(schema.Width4XL)
}

//#endregion resources/edit-page/4
