package admin

//#region extending/custom-components/7
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the application's React components, the stock's and the shelf
// tag.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AssetModules(halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
			Components("StockStepper", "StockLevel", "StockLevelEntry", "StockSlider", "ShelfTag"))
}

//#endregion extending/custom-components/7
