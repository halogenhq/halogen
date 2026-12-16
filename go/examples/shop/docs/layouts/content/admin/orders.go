// Package admin holds the samples of the Go edition's page "Content
// components" (docs/go/layouts/content.md) that a panel's package holds.
package admin

//#region layouts/content/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose form warns about a delivery to the
// United States and reminds the team what the total holds.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewCallout("Check the shipping address").
					Description("Confirm the state and ZIP code before buying a shipping label.").
					Status(schema.StatusWarning).
					VisibleWhen(form.Field(&o.ShippingCountry).Eq("United States")),
				form.NewTextInput(&o.Number).Prefix("#").Required().Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewText("The total includes shipping."),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion layouts/content/1

var panels = halogen.For[models.User]()
