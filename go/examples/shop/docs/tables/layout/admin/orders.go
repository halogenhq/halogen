// Package admin holds the samples of the Go edition's page "Lay out a table
// on every screen" (docs/go/tables/layout.md).
package admin

//#region tables/layout/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders shows each order on a phone as a card of its number, its customer,
// its status and when and for how much it was placed.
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
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Prefix("#").CardTitle(),
				table.NewRelationshipTextColumn(&o.Customer, "name").
					Label("Customer").
					CardDescription(),
				table.NewTextColumn(&o.Status).
					Badge().
					Labels(statusLabels()...).
					Colors(statusColors()...).
					CardBadge(),
				table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
				table.NewTextColumn(&o.PlacedAt).Since().CardMeta(),
				table.NewTextColumn(&o.ShippingCountry),
			)
		})
}

// statusLabels are the order statuses' labels, as the badge shows them.
func statusLabels() []i18n.ValueLabel {
	var labels []i18n.ValueLabel
	for _, status := range models.OrderStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}
	return labels
}

// statusColors are the order statuses' colors, as the badge shows them.
func statusColors() []schema.ValueColor {
	var colors []schema.ValueColor
	for _, status := range models.OrderStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}
	return colors
}

//#endregion tables/layout/1

//#region tables/layout/3

// FulfilmentTable heads where each order ships to and when it shipped
// together.
func FulfilmentTable(o *models.Order) *table.Table {
	return table.New().ColumnGroup(table.NewColumnGroup(
		"Fulfilment",
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to"),
		table.NewTextColumn(&o.ShippedAt).DateTime().Placeholder("Not yet"),
	))
}

//#endregion tables/layout/3

//#region tables/layout/4

// ArrangedTable lets the user show, hide, order and size the status and
// total columns from a modal, over comfortable rows.
func ArrangedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Status).Toggleable(),
		table.NewTextColumn(&o.Total).Money("USD").Toggleable(),
	).
		ColumnManagerLayout(schema.ColumnManagerLayoutModal).
		ColumnManagerColumns(2).
		Density(schema.TableDensityComfortable)
}

//#endregion tables/layout/4

var panels = halogen.For[models.User]()
