package admin

//#region actions/index/trigger-size
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// CompactShip ships an order from a small outlined button.
func CompactShip() action.Item {
	return action.NewRecordAction(MarkAsShipped{}).
		Button().
		Outlined().
		Size(schema.ActionSizeXS).
		IconPosition(schema.IconPositionAfter)
}

//#endregion actions/index/trigger-size
