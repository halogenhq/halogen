// Package admin contains the examples for docs/extending/plugins.md.
package admin

//#region extending/plugins/install-2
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
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Plugins(plugins.New().RenderHook(schema.RenderHookSidebarNavStart))
}

//#endregion extending/plugins/install-2
