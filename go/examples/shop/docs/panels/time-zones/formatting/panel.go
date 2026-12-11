// Package admin holds the panel that writes numbers and dates in each
// member's locale of the Go edition's page "Configure time zones and
// formatting" (docs/go/panels/time-zones.md).
package admin

//#region panels/time-zones/6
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
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		FormattingLocale("es-ES").
		FormattingLocaleFunc(func(_ *web.Request, user *models.User) (string, error) {
			if user == nil || user.Locale == nil {
				return "", nil
			}
			return *user.Locale, nil
		})
}

//#endregion panels/time-zones/6
