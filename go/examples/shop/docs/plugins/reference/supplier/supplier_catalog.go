// Package plugins holds the Supplier catalog plugin of the Go edition's
// page "Plugin registration and lifecycle" (docs/go/plugins/reference.md).
package plugins

//#region plugins/reference/7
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
		NavigationItems(navigation.NewItem[models.User]("Supplier catalog").
			URL("https://supplier.example/catalog").
			Icon(schema.IconTruck).
			Group("Catalog").
			OpenURLInNewTab()).
		ContentSecurityPolicy(halogen.DirectiveImgSrc, "https://images.supplier.example")
}

//#endregion plugins/reference/7
