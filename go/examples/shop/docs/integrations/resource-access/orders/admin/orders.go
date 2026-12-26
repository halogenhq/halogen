package admin

//#region integrations/resource-access/orders
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the resource of the orders, which AI reads, ships and deletes.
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
			return form.New(form.NewTextarea(&o.Notes))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Status))
		}).
		RecordActions(action.NewRecordAction(MarkAsShipped{}), action.NewDeleteAction()).
		ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{})).
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().
				Description("Orders awaiting shipment or already with the carrier.").
				Delete().
				Action[MarkAsShipped]().
				BulkAction[MarkSelectedAsShipped]().
				WithoutFields(&o.Notes)
		})
}

//#endregion integrations/resource-access/orders
