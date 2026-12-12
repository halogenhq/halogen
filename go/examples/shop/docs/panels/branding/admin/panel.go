// Package admin holds the panel with its logos and browser metadata of the
// Go edition's page "Brand a panel" (docs/go/panels/branding.md).
package admin

//#region panels/branding/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, with its logos, its icons in the browser
// and on a phone's home screen, and its blue.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		BrandLogoCollapsed("/logo-mark.svg").
		Favicon("/favicon.svg").
		TouchIcon("/apple-touch-icon.png").
		ThemeColor(halogen.NewThemeColor("#f8f9fb").Dark("#0d0e11")).
		Manifest().
		Colors(halogen.NewColors().Primary("#3654d5"))
}

//#endregion panels/branding/1
