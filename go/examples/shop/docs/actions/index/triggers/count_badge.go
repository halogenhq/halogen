package admin

//#region actions/index/count-badge
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
)

// BetaShip marks the action as a beta.
func BetaShip() action.Item {
	return action.NewRecordAction(MarkAsShipped{}).
		CountBadge(schema.NavigationBadge{Label: "Beta", Color: schema.ColorInfo})
}

//#endregion actions/index/count-badge
