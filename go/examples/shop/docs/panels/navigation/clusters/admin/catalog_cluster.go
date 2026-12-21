// Package admin holds the catalog's cluster and its members for
// docs/panels/navigation.md.
package admin

//#region panels/navigation/clusters-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// CatalogCluster is the catalog: the products, their categories, and what
// runs low.
var CatalogCluster = halogen.NewCluster("Catalog").NavigationIcon(schema.IconStore).NavigationSort(2)

//#endregion panels/navigation/clusters-1
