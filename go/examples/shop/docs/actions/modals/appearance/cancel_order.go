package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	confirmation "shop/docs/actions/modals/confirmation"
	"shop/models"
)

// CancelOrder cancels an open order before dispatch.
type CancelOrder struct{ confirmation.CancelOrder }

//#region actions/modals/destructive

// Definition makes other clients ask before they cancel.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Color(schema.ColorDanger).
		RequiresConfirmation().
		Destructive()
}

//#endregion actions/modals/destructive
