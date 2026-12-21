package admin

//#region actions/index/write-an-action-3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders ships an order from its row, and cancels, edits or deletes it from
// the row's menu.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		}).
		RecordActions(
			action.NewRecordAction(MarkAsShipped{}),
			action.NewActionGroup(
				action.NewRecordAction(CancelOrder{}), // [!code ++]
				action.NewEditAction(),
				action.NewDeleteAction(),
			),
		)
}

//#endregion actions/index/write-an-action-3

var panels = halogen.For[models.User]()
