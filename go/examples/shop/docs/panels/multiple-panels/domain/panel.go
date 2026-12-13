// Package warehouse holds the warehouse's panel on a host of its own, of the
// Go edition's page "Run several panels" (docs/go/panels/multiple-panels.md).
package warehouse

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel answers at the root of warehouse.example.com.
func Panel() *halogen.Panel[models.User] {
	//#region panels/multiple-panels/5
	return halogen.NewPanel("warehouse", policies.ViewPanel()).
		Domain("warehouse.example.com").
		Path("/").
		Renderer(react.New())
	//#endregion panels/multiple-panels/5
}
