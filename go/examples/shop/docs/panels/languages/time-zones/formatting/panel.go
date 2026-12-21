// Package admin holds the panel that writes numbers and dates in each member's
// locale for docs/panels/languages.md.
package admin

//#region panels/languages/time-zones-6
import (
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which writes numbers and dates in each
// member's locale, or else as Spain does.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		FormattingLocale("es-ES").
		FormattingLocaleFunc(func(_ *web.Request, user *models.User) (string, error) {
			if user == nil || user.Locale == nil {
				return "", nil
			}
			return *user.Locale, nil
		})
}

//#endregion panels/languages/time-zones-6
