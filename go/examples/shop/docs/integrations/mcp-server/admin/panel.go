// Package admin holds the panel for "MCP Server".
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves Shop's resources to the AI apps, for the tests that boot it.
func Panel() *halogen.Panel[models.User] {
	return WithMCP(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Resources(Orders(), Customers(), OrderItems(), Products(), Categories(), Tags()))
}
