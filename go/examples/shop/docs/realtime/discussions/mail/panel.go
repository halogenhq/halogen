// Package admin holds the panel that mails the discussions' mentions, of the
// Go edition's page "Discuss records and pages"
// (docs/go/realtime/discussions.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	discussed "shop/docs/realtime/discussions/admin"
	"shop/models"
	"shop/policies"
)

//#region realtime/discussions/6

// Panel mails a mention too, once the queue delivers its notification.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseNotifications(discussed.Notifications).
		Discussions(discussed.Discussions).
		DiscussionMail(halogen.DiscussionReasonMention)
}

//#endregion realtime/discussions/6
