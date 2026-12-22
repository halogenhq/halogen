// Package admin holds the samples of docs/infolists/repeatable-entry.md.
package admin

//#region infolists/repeatable-entry/1
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrdersInfolist shows a customer's orders as the rows of a table.
func OrdersInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRelationshipRepeatableEntry(&c.Orders).
			Label("Orders").
			Schema(func(o *models.Order) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&o.Number).Prefix("#"),
					entries.NewTextEntry(&o.Status).
						Badge().
						EnumLabels(models.OrderStatuses...).
						EnumColors(models.OrderStatuses...),
					entries.NewTextEntry(&o.Total).Money("USD"),
					entries.NewTextEntry(&o.PlacedAt).Date(),
				}
			}).
			Table(
				entries.NewTableColumn("Order"),
				entries.NewTableColumn("Status"),
				entries.NewTableColumn("Total").Alignment(schema.AlignmentEnd).Width("8rem"),
				entries.NewTableColumn("Placed"),
			),
	)
}

//#endregion infolists/repeatable-entry/1
