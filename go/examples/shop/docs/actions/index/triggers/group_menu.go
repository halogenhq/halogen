package admin

//#region actions/index/group-menu
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderMenu opens a menu from the start of its button, as wide as it is told.
func OrderMenu() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewActionGroup(
			action.NewRecordAction(DownloadPackingSlip{}),
			action.NewRecordAction(ResendConfirmation{}),
		).
			DropdownPlacement(schema.DropdownPlacementBottomStart).
			DropdownWidth(schema.WidthSM).
			MaxHeight(240),
	)
}

//#endregion actions/index/group-menu
