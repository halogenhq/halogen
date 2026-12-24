package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the station's component.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/pages/asset-module
		CustomPages(ScanToShipPage()).
		AssetModules(
			halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
				Pages("ScanToShip"),
		)
	//#endregion panels/pages/asset-module
}
