// Package warehouse holds the warehouse's panel with its own options of a
// shared page, of the Go edition's page "Run several panels"
// (docs/go/panels/multiple-panels.md).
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
	//#region panels/multiple-panels/7
	return halogen.NewPanel("warehouse", policies.ViewPanel()).
		Renderer(react.New()).
		Pages(admin.SettingsPage().Slug("rates").NavigationLabel("Rates"))
	//#endregion panels/multiple-panels/7
}
