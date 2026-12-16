package admin

//#region tutorial/set-up/13
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// panels declares what this package's panel shows its users.
var panels = halogen.For[models.User]()

type (
	// Resource is a resource of the records M in this package's panel.
	Resource[M any] = halogen.Resource[M, models.User]
	// Policy is what the panel's users may do with the records M.
	Policy[M any] = halogen.Policy[M, models.User]
)

// Panel returns the team's panel at /admin.
func Panel() *halogen.Panel[models.User] {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		BrandName("Shop").
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		Favicon("/favicon.svg").
		Colors(halogen.NewColors().Primary("#3654d5")).
		Dashboards(ShopDashboard())

	return panel
}

//#endregion tutorial/set-up/13
