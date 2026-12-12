// Package admin holds the samples of the Go edition's page "Add a View page"
// (docs/go/resources/view-page.md).
package admin

//#region resources/view-page/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders reads each order on its View page: who placed it, where it stands,
// what it holds and where it goes.
func Orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(
				entries.NewRelationshipTextEntry(&o.Customer, "name").Label("Customer"),
				entries.NewTextEntry(&o.Status).
					Badge().
					Labels(statusLabels()...).
					Colors(statusColors()...),
				entries.NewTextEntry(&o.Total).Money("USD"),
				entries.NewTextEntry(&o.PlacedAt).Label("Placed").DateTime(),
				entries.NewTextEntry(&o.ShippingCountry).Label("Ships to"),
				entries.NewTextEntry(&o.ShippedAt).
					DateTime().
					Placeholder("Not shipped yet"),
				entries.NewRelationshipRepeatableEntry(&o.Items).
					Label("Items").
					Grid(2).
					Schema(func(item *models.OrderItem) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&item.Quantity),
							entries.NewTextEntry(&item.UnitPrice).Label("Each").Money("USD"),
						}
					}).
					ColumnSpanFull(),
				entries.NewTextEntry(&o.Notes).
					Placeholder("No notes").
					ColumnSpanFull(),
			).Columns(2)
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// statusLabels are the words of the order's statuses.
func statusLabels() []schema.ValueLabel {
	labels := make([]schema.ValueLabel, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		labels = append(labels, table.ValueLabel(status, status.Label()))
	}

	return labels
}

// statusColors are the colors of the order's statuses.
func statusColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		colors = append(colors, table.ValueColor(status, status.Color()))
	}

	return colors
}

//#endregion resources/view-page/1
