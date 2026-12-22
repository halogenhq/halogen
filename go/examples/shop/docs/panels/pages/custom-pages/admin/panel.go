package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the station's component.
func Panel() *halogen.Panel[models.User] {
	//#region panels/pages/asset-module
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		CustomPages(ScanToShipPage()).
		AssetModules(
			halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
				Pages("ScanToShip"),
		)
	//#endregion panels/pages/asset-module
}
