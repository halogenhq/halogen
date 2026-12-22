// Package admin holds the customers whose import asks for a discount of the
// page "Importing" (docs/resources/importing.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region resources/exports/imports-4

// CustomerImportOptions is what the team chooses as it imports customers.
type CustomerImportOptions struct {
	// Discount is the percent off every order of the customers that the
	// file adds.
	Discount int `json:"discount"`
}

// customersImport adds a trade fair's customers with the discount that the team chose.
func customersImport(c *models.Customer) *imports.Importer {
	return imports.New(
		imports.NewColumn(&c.Name).RequiredMapping(),
		imports.NewColumn(&c.Email).RequiredMapping(),
		imports.NewColumn(&c.Country).RequiredMapping(),
	).
		ResolveRecord(&c.Email).
		FillOnCreateFunc(&c.Discount, func(options CustomerImportOptions) int { return options.Discount }).
		Options(func(in *CustomerImportOptions) []form.Component {
			return []form.Component{
				form.NewSlider(&in.Discount).
					MaxValue(30).
					Step(5).
					HelperText("Percent off every order of the customers that the file adds."),
			}
		})
}

//#endregion resources/exports/imports-4

// Customers is the shop's customers, whom a trade fair's list adds.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Import(customersImport).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
				form.NewSlider(&c.Discount).MaxValue(30).Step(5),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		})
}
