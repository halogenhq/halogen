// Package admin holds the catalog's cluster and its members of the Go
// edition's page "Group resources in a cluster" (docs/go/panels/clusters.md).
package admin

//#region panels/clusters/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// CatalogCluster is the catalog: the products, their categories, and what
// runs low.
var CatalogCluster = halogen.NewCluster("Catalog").NavigationIcon(schema.IconStore).NavigationSort(2)

//#endregion panels/clusters/1
