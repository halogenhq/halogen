// Package admin contains the examples for docs/plugins/index.md.
package admin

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
		//#region extending/plugins/install-2
		Plugins(plugins.New().RenderHook(schema.RenderHookSidebarNavStart))
	//#endregion extending/plugins/install-2
}
