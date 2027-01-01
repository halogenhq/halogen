// Package admin holds the panel for docs/production/security.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/test-and-deploy/security/network"
	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, which opens from the shop's network alone.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region production/security/network
		Middleware(network.OnlyFromTheShop{})
	//#endregion production/security/network
}
