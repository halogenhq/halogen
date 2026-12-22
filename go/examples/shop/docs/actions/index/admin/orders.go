package admin

//#region actions/index/write-an-action-3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// Orders ships an order from its row, and cancels, edits or deletes it from
// the row's menu.
func Orders() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewRecordAction(MarkAsShipped{}),
		action.NewActionGroup(
			action.NewRecordAction(CancelOrder{}), // [!code ++]
			action.NewEditAction(),
			action.NewDeleteAction(),
		),
	)
}

//#endregion actions/index/write-an-action-3
