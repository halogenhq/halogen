// Package admin holds the panel that offers a choice of languages, of the Go
// edition's page "Translate a panel" (docs/go/panels/languages.md).
package admin

//#region panels/languages/7
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel offers English and Spanish in the user menu, and keeps a member's
// choice with their settings.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Translations("es", []byte(`{"resources.created": "Creado."}`)).
		Locales("en", "es").
		// The member's saved choice, or else the one this browser keeps.
		LocaleFunc(func(r *web.Request, user *models.User) (string, error) {
			if user != nil && user.Locale != nil {
				return *user.Locale, nil
			}
			return i18n.ChosenLocale(r), nil
		}).
		OnLocaleChanged(func(ctx context.Context, user *models.User, locale string) error {
			return model.Update(ctx, user, db.Values{"locale": locale})
		})
}

//#endregion panels/languages/7
