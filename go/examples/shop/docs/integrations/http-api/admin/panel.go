// Package admin holds the panels for "HTTP API": the admin panel with its
// API, and a panel of the API alone.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

//#region integrations/http-api/1

// WithAPI lets the team's scripts call the panel at /admin/api with an access
// token.
func WithAPI(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AccessTokens(AccessTokens).API(api.New())
}

//#endregion integrations/http-api/1

// Panel serves the orders to the scripts, for the tests that boot it.
func Panel() *halogen.Panel[models.User] {
	return WithAPI(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Resources(orders(), Customers(), OrderItems(), admin.Products(), Categories(), Tags()))
}
