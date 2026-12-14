// Package admin holds the panel with the application's asset modules, of
// the Go edition's page "Register and serve asset modules"
// (docs/go/extending/asset-modules.md).
package admin

//#region extending/asset-modules/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the application's React components and its custom elements.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		AssetModules(
			halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").
				Components("StockStepper", "StockLevel", "StockLevelEntry").
				Pages("Restock"),
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("LoginHelp"),
		)
}

//#endregion extending/asset-modules/1
