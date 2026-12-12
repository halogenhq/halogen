// Package admin holds the panel and the stock alerts of the Go edition's page
// "Keep database notifications" (docs/go/notifications/database.md).
package admin

//#region notifications/database/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Notifications is the team's notifications, kept in the notifications
// table, which bootstrap/app.go lists among the application's packages.
var Notifications = databasenotifications.New("notifications")

// Panel returns the shop's panel, whose bell holds each member's
// notifications.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseNotifications(Notifications)
}

//#endregion notifications/database/3
