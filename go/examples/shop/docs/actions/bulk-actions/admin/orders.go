package admin

//#region actions/bulk-actions/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// Orders ships the selected orders from the selection bar, and deletes them
// from its menu.
func Orders() *halogen.Resource[models.Order, models.User] {
	return orders().ToolbarActions(
		action.NewBulkAction(MarkSelectedAsShipped{}),
		action.NewActionGroup(action.NewDeleteBulkAction()),
	)
}

//#endregion actions/bulk-actions/2
