// Package admin holds the panel that shows the shop's own mark beside its
// home of the Go edition's page "Icons" (docs/go/panels/icons.md).
package admin

//#region panels/icons/2
import (
	_ "embed"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//go:embed icons.json
var drawings []byte

// shopIcons is the shop's own icon set, which draws its mark from the
// server and gives it to the dashboard's item in the sidebar.
var shopIcons = halogen.NewIconSet("shop-icons", drawings).Icons(map[schema.IconAlias]schema.Icon{
	schema.IconAliasDashboardNavigationItem: schema.CustomIcon("shop-icons-mark"),
})

// Panel returns the shop's panel, with its mark beside its home.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		IconSet(shopIcons)
}

//#endregion panels/icons/2
