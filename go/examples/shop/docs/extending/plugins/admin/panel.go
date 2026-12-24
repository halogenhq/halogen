// Package admin contains the examples for docs/plugins/index.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin/plugins"
	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, whose admins read the low-stock count
// after the catalog's resources.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/plugins/1
		Plugins(plugins.New())
	//#endregion extending/plugins/1
}
