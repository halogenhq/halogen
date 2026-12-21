// Package admin contains the examples for docs/extending/plugins.md.
package admin

//#region extending/plugins/1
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
		Plugins(plugins.New())
}

//#endregion extending/plugins/1
