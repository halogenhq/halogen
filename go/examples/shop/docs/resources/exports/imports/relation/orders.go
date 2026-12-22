// Package admin holds the orders that a customer's page imports of the page
// "Exports and imports" (docs/resources/exporting.md).
package admin

//#region resources/exports/imports-3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersManager lists a customer's orders under the customer, and takes
// those of a spreadsheet.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Import(func(o *models.Order) *imports.Importer {
			return imports.New(
				imports.NewColumn(&o.Number).RequiredMapping(),
				imports.NewColumn(&o.Total).RequiredMapping(),
				imports.NewColumn(&o.ShippingCountry).RequiredMapping(),
				imports.NewColumn(&o.PlacedAt).RequiredMapping(),
			)
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewTextInput(&o.Total).Required(),
				form.NewTextInput(&o.ShippingCountry).Required(),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/exports/imports-3
