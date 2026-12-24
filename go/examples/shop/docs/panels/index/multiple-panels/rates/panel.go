// Package warehouse holds the warehouse's panel with its own options of a
// shared page for docs/panels/index.md.
package warehouse

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel serves the store's settings as the warehouse's Rates, at
// /warehouse/rates.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("warehouse", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/index/multiple-panels-7
		Pages(admin.SettingsPage().Slug("rates").NavigationLabel("Rates"))
	//#endregion panels/index/multiple-panels-7
}
