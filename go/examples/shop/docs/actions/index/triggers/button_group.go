package admin

//#region actions/index/button-group
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// JoinedOrders joins the shipping button and the documents' menu.
func JoinedOrders() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewActionGroup(
			action.NewRecordAction(MarkAsShipped{}).Label("Ship"),
			action.NewActionGroup(
				action.NewRecordAction(DownloadPackingSlip{}),
				action.NewRecordAction(ResendConfirmation{}),
			),
		).ButtonGroup(),
	)
}

//#endregion actions/index/button-group
