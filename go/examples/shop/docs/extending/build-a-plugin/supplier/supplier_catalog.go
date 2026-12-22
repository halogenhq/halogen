// Package plugins contains the examples for docs/extending/build-a-plugin.md.
package plugins

//#region extending/build-a-plugin/reference-7
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SupplierCatalog links the catalog to the supplier's, whose product photos
// the team pastes into descriptions.
type SupplierCatalog struct{}

func (SupplierCatalog) ID() string { return "supplier-catalog" }

func (SupplierCatalog) Schema() int { return 1 }

func (SupplierCatalog) Register(panel *halogen.Panel[models.User]) {
	panel.
		NavigationGroups(navigation.NewGroup("Catalog").Icon(schema.IconPackage)).
		NavigationItems(navigation.NewItem("Supplier catalog").
			URL("https://supplier.example/catalog").
			Icon(schema.IconTruck).
			Group("Catalog").
			OpenURLInNewTab()).
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://images.supplier.example")
}

//#endregion extending/build-a-plugin/reference-7
