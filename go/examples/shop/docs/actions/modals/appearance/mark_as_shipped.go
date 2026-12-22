// Package admin holds the action samples for docs/actions/modals.md.
package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/models"
)

// MarkAsShipped hands an order to the carrier.
type MarkAsShipped struct{ shop.MarkAsShipped }

//#region actions/modals/appearance

// Definition asks in a small centered modal with a green parcel.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		RequiresConfirmation().
		ModalHeading("Is the parcel packed?").
		ModalDescription("The carrier collects it this afternoon.").
		ModalIcon(schema.IconPackageCheck).
		ModalIconColor(schema.ColorSuccess).
		ModalWidth(schema.WidthSM).
		ModalAlignment(schema.AlignmentCenter)
}

//#endregion actions/modals/appearance
