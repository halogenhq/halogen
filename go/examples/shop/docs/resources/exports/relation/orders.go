// Package admin holds the orders that a customer's page exports of the Go edition's page "Export records"
// (docs/go/resources/exports.md).
package admin

//#region resources/exports/8
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersManager lists a customer's orders under the customer, and downloads
// when each was placed and what it came to.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Export(func(o *models.Order) *export.Exporter {
			return export.New(export.NewColumn(&o.PlacedAt), export.NewColumn(&o.Total))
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

//#endregion resources/exports/8
