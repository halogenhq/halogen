// Package admin holds the panel of the Go edition's page "Keep database
// notifications" (docs/go/notifications/database.md) whose bell reloads its
// count every minute.
package admin

//#region notifications/database/10
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose bell reloads the unread count every
// minute.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		DatabaseNotificationsPollingInterval(time.Minute)
}

//#endregion notifications/database/10
