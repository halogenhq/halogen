// Package admin holds the panel's options for docs/panels/languages.md, one in
// each function.
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Vietnamese is the panel of the vietnamese sample.
func Vietnamese() *halogen.Panel[models.User] {
	//#region panels/languages/vietnamese
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Locale("vi")
	//#endregion panels/languages/vietnamese
}

// Preferring is the panel of the preferred-locale sample.
func Preferring() *halogen.Panel[models.User] {
	//#region panels/languages/preferred-locale
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		PreferredLocaleFunc(func(_ context.Context, user *models.User) string {
			if user.Locale == nil {
				return ""
			}

			return *user.Locale
		})
	//#endregion panels/languages/preferred-locale
}
