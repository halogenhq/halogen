package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region actions/modals/confirmation-2

// ReviewOrder shows the order before cancellation.
type ReviewOrder struct{ CancelOrder }

// Definition shows the total, destination and delivery notes.
func (ReviewOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("cancel-order").Icon(schema.IconCircleX).Color(schema.ColorDanger).
		VisibleFunc(func(o *models.Order) bool { return o.Status.IsOpen() }).
		ModalHeading("Cancel this order?").
		Content(func(o *models.Order) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&o.Total).Money("USD"),
				entries.NewTextEntry(&o.ShippingCountry),
				entries.NewTextEntry(&o.Notes),
			)
		}).ModalSubmitActionLabel("Cancel the order")
}

//#endregion actions/modals/confirmation-2

//#region actions/modals/confirmation-3

// ConfirmCancellation names the decision in the heading.
type ConfirmCancellation struct{ CancelOrder }

// Definition asks a fixed question on every open order.
func (ConfirmCancellation) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("cancel-order").Icon(schema.IconCircleX).Color(schema.ColorDanger).
		VisibleFunc(func(o *models.Order) bool { return o.Status.IsOpen() }).
		ModalHeading("Cancel this order?").RequiresConfirmation().
		ModalDescription("The customer gets no parcel; the order leaves the open tabs.").
		ModalSubmitActionLabel("Cancel the order")
}

//#endregion actions/modals/confirmation-3
