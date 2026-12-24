// Package admin holds the panel for docs/panels/notifications.md.
package admin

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
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/notifications/database-10
		DatabaseNotifications(Notifications).
		DatabaseNotificationsPollingInterval(time.Minute)
	//#endregion panels/notifications/database-10
}
