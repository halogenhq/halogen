// Package admin holds the panels for "HTTP API": the admin panel with its
// API, and a panel of the API alone.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel serves the orders to the scripts, for the tests that boot it.
func Panel() *halogen.Panel[models.User] {
	return WithAPI(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Resources(orders(), Customers(), OrderItems(), admin.Products(), Categories(), Tags()))
}
