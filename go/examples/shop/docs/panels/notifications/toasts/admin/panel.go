package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose toasts show at the top center of
// the page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/notifications/toasts-3
		NotificationsPosition(schema.NotificationsPositionTopCenter)
	//#endregion panels/notifications/toasts-3
}
