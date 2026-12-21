package admin

//#region panels/notifications/toasts-3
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
		NotificationsPosition(schema.NotificationsPositionTopCenter)
}

//#endregion panels/notifications/toasts-3
