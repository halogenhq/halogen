package admin

//#region panels/navigation/clusters-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Products lists the catalog's products first among its members.
func Products() *halogen.Resource[models.Product, models.User] {
	return shopProducts().
		Cluster(CatalogCluster).
		NavigationIcon(schema.IconPackage).
		NavigationSort(1)
}

// Categories files the products' shelves in the catalog after them.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		Cluster(CatalogCluster).
		NavigationIcon(schema.IconFolderTree).
		NavigationSort(2)
}

//#endregion panels/navigation/clusters-2
