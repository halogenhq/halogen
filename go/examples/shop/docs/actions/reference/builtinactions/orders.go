// Package admin holds the action samples for docs/actions/built-in-actions.md.
package admin

//#region actions/reference/built-in-actions-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderActions reads an order in a wide slide-over, edits it on its page,
// and deletes it.
func OrderActions(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Order, models.User] {
	return orders.RecordActions(action.NewActionGroup(
		action.NewViewAction().
			InModal().
			SlideOver().
			ModalWidth(schema.WidthLG),
		action.NewEditAction(),
		action.NewDeleteAction(),
	))
}

//#endregion actions/reference/built-in-actions-1
