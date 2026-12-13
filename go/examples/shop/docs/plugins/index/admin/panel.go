// Package admin holds the panel that places the Stock alerts notice of the
// Go edition's page "Plugins" (docs/go/plugins/index.md).
package admin

//#region plugins/index/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, whose admins read the low-stock count
// before the catalog's resources.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Plugins(plugins.New().RenderHook(schema.RenderHookSidebarNavStart))
}

//#endregion plugins/index/1
