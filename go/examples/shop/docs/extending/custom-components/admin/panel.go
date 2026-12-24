package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the application's React components.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/custom-components/7
		AssetModules(halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
			Components("StockStepper"))
	//#endregion extending/custom-components/7
}
