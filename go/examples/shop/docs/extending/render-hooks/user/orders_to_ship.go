// Package admin contains the examples for docs/customization/render-hooks.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrdersToShipProps is what the count of orders to ship receives.
type OrdersToShipProps struct {
	Count int `json:"count"`
}

// OrdersToShip returns the render hook in which the OrdersToShip component
// of the asset module renders.
func OrdersToShip(hook schema.RenderHook) *halogen.RenderHook[models.User] {
	return panels.NewRenderHook(hook, "OrdersToShip")
}
