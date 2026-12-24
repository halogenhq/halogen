// Package admin holds the panels that write numbers and dates apart from their
// language for docs/panels/languages.md.
package admin

import (
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel writes numbers and dates as Spain does.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/languages/time-zones-6
		FormattingLocale("es-ES")
	//#endregion panels/languages/time-zones-6
}

// FollowingBrowser writes them as each member's browser asks.
func FollowingBrowser() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/languages/browser-format
		FormattingLocaleFunc(func(r *web.Request, _ *models.User) (string, error) {
			format, _, _ := strings.Cut(r.Header.Get("Accept-Language"), ",")
			format, _, _ = strings.Cut(format, ";")

			return strings.TrimSpace(format), nil
		})
	//#endregion panels/languages/browser-format
}
