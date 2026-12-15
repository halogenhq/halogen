// Package admin holds the samples of the Go edition's page "Built-in
// actions" (docs/go/actions/built-in-actions.md).
package admin

//#region actions/built-in-actions/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderActions reads an order in a wide slide-over, edits it on its page,
// and deletes it under a label that names what goes.
func OrderActions(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Order, models.User] {
	return orders.RecordActions(action.NewActionGroup(
		action.NewViewAction().
			InModal().
			SlideOver().
			ModalWidth(schema.WidthLG).
			Icon(schema.IconEye),
		action.NewEditAction(),
		action.NewDeleteAction().Label("Delete order"),
	))
}

//#endregion actions/built-in-actions/1
