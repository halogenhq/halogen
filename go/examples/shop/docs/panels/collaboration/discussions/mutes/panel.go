// Package admin holds the panel whose users mute its discussions for
// docs/panels/collaboration.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	discussed "shop/docs/panels/collaboration/discussions/admin"
	"shop/models"
	"shop/policies"
)

// Panel lets each user mute a thread and turn the emails off.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/collaboration/mutes-2
		DatabaseNotifications(discussed.Notifications).
		Discussions(discussed.Discussions).
		DiscussionMail(halogen.DiscussionReasonMention, halogen.DiscussionReasonReply).
		DiscussionMutes(discussed.DiscussionMutes)
	//#endregion panels/collaboration/mutes-2
}
