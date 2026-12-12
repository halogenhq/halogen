// Package admin holds the panel of the Go edition's page "Keep database
// notifications" (docs/go/notifications/database.md) whose bell sits in the
// sidebar.
package admin

//#region notifications/database/11
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose bell sits in the sidebar.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		DatabaseNotificationsPosition(schema.DatabaseNotificationsPositionSidebar)
}

//#endregion notifications/database/11
