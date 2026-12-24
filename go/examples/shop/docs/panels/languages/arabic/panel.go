// Package admin holds the panel that reads right to left for
// docs/panels/languages.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel reads right to left, its other messages in English.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/languages/3
		Translations("ar", []byte(`{"layout.direction": "rtl"}`)).
		Locale("ar")
	//#endregion panels/languages/3
}
