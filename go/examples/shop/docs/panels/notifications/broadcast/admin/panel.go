// Package admin holds the panel and the stock alerts for
// docs/panels/notifications.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose pages show each notification
// broadcast to their member at once and keep it under the bell.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/notifications/broadcast-1
		DatabaseNotifications(Notifications).
		Broadcasting()
	//#endregion panels/notifications/broadcast-1
}
