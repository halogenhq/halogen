package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// WithoutPolling is the panel whose bell reloads on visits alone.
func WithoutPolling() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/notifications/without-polling
		DatabaseNotifications(Notifications).
		WithoutDatabaseNotificationsPolling()
	//#endregion panels/notifications/without-polling
}
