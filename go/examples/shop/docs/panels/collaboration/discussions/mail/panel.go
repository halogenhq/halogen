// Package admin holds the panel that mails the discussions' mentions for
// docs/panels/collaboration.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	discussed "shop/docs/panels/collaboration/discussions/admin"
	"shop/models"
	"shop/policies"
)

// Panel mails a mention too, once the queue delivers its notification.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/collaboration/discussions-6
		DatabaseNotifications(discussed.Notifications).
		Discussions(discussed.Discussions).
		DiscussionMail(halogen.DiscussionReasonMention)
	//#endregion panels/collaboration/discussions-6
}
