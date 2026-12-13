// Package admin holds the panel that picks each request's language, of the
// Go edition's page "Translate a panel" (docs/go/panels/languages.md).
package admin

//#region panels/languages/6
import (
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel speaks the member's language, or else the browser's first.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Translations("es", []byte(`{"resources.created": "Creado."}`)).
		LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
			if user != nil && user.Locale != nil {
				return *user.Locale, nil
			}
			language, _, _ := strings.Cut(r.Header.Get("Accept-Language"), ",")
			language, _, _ = strings.Cut(language, ";")

			return strings.TrimSpace(language), nil
		})
}

//#endregion panels/languages/6
