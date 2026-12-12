package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Orders adds shipping and an order summary to the list.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := OrderList()
	//#region tutorial/view-page/1
	orders.Infolist(func(o *models.Order) *entries.Infolist {
		return entries.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
			form.NewSection("Order").Columns(2).Schema(
				entries.NewTextEntry(&o.Number).Prefix("#"),
				entries.NewRelationshipTextEntry(&o.Customer, "name").Label("Customer"),
				entries.NewTextEntry(&o.Total).Money("USD"),
				entries.NewTextEntry(&o.ShippingCountry),
				entries.NewTextEntry(&o.PlacedAt).Label("Placed").DateTime(),
				entries.NewTextEntry(&o.Notes).Placeholder("No notes").ColumnSpanFull(),
			),
			form.NewSection("Status").WithoutGrow().Schema(
				entries.NewTextEntry(&o.Status).
					Badge().
					Labels(statusLabels(models.OrderStatuses)...).
					Colors(statusColors(models.OrderStatuses)...),
				entries.NewTextEntry(&o.ShippedAt).
					Label("Shipped").
					Since().
					Placeholder("Not shipped"),
			),
		))
	})

	//#endregion tutorial/view-page/1
	//#region tutorial/view-page/2
	orders.RecordActions(
		action.NewRecordAction(MarkAsShipped{}),
		action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
	)

	//#endregion tutorial/view-page/2
	//#region tutorial/actions/5
	orders.ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{}), action.NewDeleteBulkAction())

	//#endregion tutorial/actions/5
	//#region tutorial/view-page/6
	orders.RelationManagers(OrderItemsManager())

	//#endregion tutorial/view-page/6
	return orders
}
