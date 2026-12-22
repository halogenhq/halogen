package admin

//#region actions/index/group-trigger
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderDocuments gathers the order's documents under a button of their own.
func OrderDocuments() *halogen.Resource[models.Order, models.User] {
	return orders().RecordActions(
		action.NewActionGroup(
			action.NewRecordAction(DownloadPackingSlip{}),
			action.NewRecordAction(ResendConfirmation{}),
		).
			Label("Documents").
			Icon(schema.IconFiles).
			Button(),
	)
}

//#endregion actions/index/group-trigger
