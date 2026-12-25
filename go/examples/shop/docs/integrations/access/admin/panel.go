// Package admin holds the panel and the grants for "Access Tokens".
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves Shop's resources to the clients, for the tests that boot it.
func Panel() *halogen.Panel[models.User] {
	return WithTokens(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Resources(Orders(), Customers(), OrderItems(), Products(), Categories(), Tags()))
}
