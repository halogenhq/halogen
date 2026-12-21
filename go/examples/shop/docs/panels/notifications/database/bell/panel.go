// Package admin holds the panel for docs/panels/notifications.md.
package admin

//#region panels/notifications/database-11
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose bell sits in the sidebar.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		DatabaseNotificationsPosition(schema.DatabaseNotificationsPositionSidebar)
}

//#endregion panels/notifications/database-11
