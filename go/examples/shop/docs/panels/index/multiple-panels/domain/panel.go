// Package warehouse holds the warehouse's panel on a host of its own for
// docs/panels/index.md.
package warehouse

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel answers at the root of warehouse.example.com.
func Panel() *halogen.Panel[models.User] {
	//#region panels/index/multiple-panels-5
	return halogen.NewPanel("warehouse", policies.ViewPanel).
		Domain("warehouse.example.com").
		Path("/").
		Renderer(react.New())
	//#endregion panels/index/multiple-panels-5
}
