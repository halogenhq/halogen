// Package admin holds the panel and the stock alerts of the Go edition's page
// "Broadcast a notification" (docs/go/notifications/broadcast.md).
package admin

//#region notifications/broadcast/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose pages show each notification
// broadcast to their member at once and keep it under the bell.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Broadcasting()
}

//#endregion notifications/broadcast/1
