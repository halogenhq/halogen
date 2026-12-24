// Package admin holds the panel that chooses a plugin's cluster for
// docs/panels/navigation.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	catalog "shop/docs/panels/navigation/clusters/admin"
	"shop/docs/panels/navigation/clusters/plugins"
	"shop/models"
	"shop/policies"
)

// CatalogCluster is the page's own, as a reader's admin package holds it.
var CatalogCluster = catalog.CatalogCluster

// Panel puts the plugin's list in the catalog.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/plugin-cluster
		Plugins(new(plugins.LowStock).Cluster(CatalogCluster))
	//#endregion panels/navigation/plugin-cluster
}
