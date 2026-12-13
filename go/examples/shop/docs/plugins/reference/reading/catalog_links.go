// Package plugins holds the Catalog links plugin that reads its value, of
// the Go edition's page "Plugin registration and lifecycle"
// (docs/go/plugins/reference.md).
package plugins

//#region plugins/reference/2
import (
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
)

// CatalogLinks files the panel's Storefront link under its group.
type CatalogLinks struct {
	Group string
}

func (*CatalogLinks) ID() string { return "catalog-links" }

func (*CatalogLinks) Schema() int { return 1 }

func (*CatalogLinks) Register(panel *halogen.Panel[models.User]) {
	panel.AuthenticatedRoutes(func(route *routing.Router) {
		route.Get("/catalog-links/group", group)
	})
}

// group is GET /admin/catalog-links/group: the sidebar group of this
// panel's Storefront link.
func group(r *web.Request) *web.Response {
	links, err := halogen.PluginOf[*CatalogLinks](r)
	if err != nil {
		return web.Fail(err)
	}

	return web.Text(links.Group)
}

//#endregion plugins/reference/2
