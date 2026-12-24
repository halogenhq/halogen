package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the application's custom elements, the stock stepper among
// them.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/custom-elements/5
		AssetModules(halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
			Components("StockStepper"))
	//#endregion extending/custom-elements/5
}
