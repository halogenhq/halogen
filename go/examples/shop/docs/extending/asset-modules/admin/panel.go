// Package admin contains the examples for docs/customization/custom-components.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the application's React components and its custom elements.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/asset-modules/1
		AssetModules(
			halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
				Components("StockStepper", "StockLevel", "StockLevelEntry").
				Pages("Restock"),
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("LoginHelp"),
		)
	//#endregion extending/asset-modules/1
}
