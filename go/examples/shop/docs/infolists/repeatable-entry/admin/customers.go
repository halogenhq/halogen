// Package admin holds the infolists of the Go edition's page
// "RepeatableEntry" (docs/go/infolists/repeatable-entry.md).
package admin

//#region infolists/repeatable-entry/1
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersInfolist shows a customer's name over their orders, as the rows of
// a table.
func OrdersInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&c.Name).ColumnSpanFull(),
		entries.NewRelationshipRepeatableEntry(&c.Orders).
			Label("Orders").
			Placeholder("No orders yet").
			Schema(func(o *models.Order) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&o.Number).Prefix("#"),
					entries.NewTextEntry(&o.Status).
						Badge().
						Labels(
							table.ValueLabel(models.OrderStatusPending, "Pending"),
							table.ValueLabel(models.OrderStatusProcessing, "Processing"),
							table.ValueLabel(models.OrderStatusShipped, "Shipped"),
							table.ValueLabel(models.OrderStatusDelivered, "Delivered"),
							table.ValueLabel(models.OrderStatusCancelled, "Cancelled"),
						).
						Colors(
							table.ValueColor(models.OrderStatusPending, schema.ColorWarning),
							table.ValueColor(models.OrderStatusProcessing, schema.ColorInfo),
							table.ValueColor(models.OrderStatusShipped, schema.ColorPrimary),
							table.ValueColor(models.OrderStatusDelivered, schema.ColorSuccess),
							table.ValueColor(models.OrderStatusCancelled, schema.ColorDanger),
						),
					entries.NewTextEntry(&o.Total).Money("USD"),
					entries.NewTextEntry(&o.PlacedAt).Date(),
				}
			}).
			Table(
				entries.NewTableColumn("Order"),
				entries.NewTableColumn("Status"),
				entries.NewTableColumn("Total").Alignment(schema.AlignmentEnd).Width("8rem"),
				entries.NewTableColumn("Placed"),
			).
			ColumnSpanFull(),
	)
}

//#endregion infolists/repeatable-entry/1
