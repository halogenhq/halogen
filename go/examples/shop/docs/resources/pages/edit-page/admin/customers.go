// Package admin holds the samples of the page "Resource pages"
// (docs/resources/listing-records.md) that a panel's package holds.
package admin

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
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		//#region resources/pages/edit-page-1
		EditPageRedirectFunc(func(*models.Customer) halogen.RedirectPage {
			return halogen.RedirectPageIndex
		}).
		//#endregion resources/pages/edit-page-1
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

//#region resources/pages/edit-page-4

// NarrowForm keeps the customer's short form at a readable width.
func NarrowForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Country).Required().MaxLength(100),
	).MaxWidth(schema.Width4XL)
}

//#endregion resources/pages/edit-page-4

//#region resources/editing-records/unchecked

func allowOverwrites(customers *Resource[models.Customer]) {
	customers.WithoutVersionCheck()
}

//#endregion resources/editing-records/unchecked
