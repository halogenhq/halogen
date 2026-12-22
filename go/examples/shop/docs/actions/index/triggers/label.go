package admin

//#region actions/index/trigger-label
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// Ship ships an order from a green button.
func Ship() action.Item {
	return action.NewRecordAction(MarkAsShipped{}).
		Label("Ship").
		Icon(schema.IconPackageCheck).
		Color(schema.ColorSuccess)
}

//#endregion actions/index/trigger-label
