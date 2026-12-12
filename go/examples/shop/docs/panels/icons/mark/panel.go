// Package admin holds the panel that shows the shop's own mark beside its
// home of the Go edition's page "Icons" (docs/go/panels/icons.md).
package admin

//#region panels/icons/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// shopMark is the shop's mark, which the panel's asset module registers.
var shopMark = schema.CustomIcon("shop-mark")

// Panel returns the shop's panel, with its mark beside its home.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Icons(map[halogen.IconAlias]schema.Icon{halogen.IconAliasDashboardNavigationItem: shopMark})
}

//#endregion panels/icons/2
