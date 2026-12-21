package admin

import (
	"halogenhq.dev/halogen"

	clusters "shop/docs/panels/navigation/clusters/admin"
	"shop/models"
)

// CatalogCluster and Products are the catalog's cluster and its products, as
// a reader's admin package holds them.
var CatalogCluster = clusters.CatalogCluster

func Products() *halogen.Resource[models.Product, models.User] { return clusters.Products() }
