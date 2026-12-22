package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// PhoneOrders takes a customer's order in a modal that a stray click leaves
// open.
func PhoneOrders(customers *halogen.Resource[models.Customer, models.User], orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Customer, models.User] {
	//#region actions/modals/long-form
	return customers.RecordActions(
		action.NewRecordAction(TakePhoneOrder{Orders: orders}).
			StickyModalHeader().
			StickyModalFooter().
			WithoutClosingByClickingAway(),
	)
	//#endregion actions/modals/long-form
}

// RestockFromTheSide is Restock, whose fields slide over from the start of
// the page.
func RestockFromTheSide() *action.RecordAction[models.Product, models.User, RestockInput] {
	//#region actions/modals/slide-over
	return action.NewRecordAction(Restock{}).
		SlideOver().
		SlideOverPosition(schema.SlideOverPositionStart)
	//#endregion actions/modals/slide-over
}
