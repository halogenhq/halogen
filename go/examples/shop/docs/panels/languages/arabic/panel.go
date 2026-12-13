// Package admin holds the panel that reads right to left, of the Go edition's
// page "Translate a panel" (docs/go/panels/languages.md).
package admin

//#region panels/languages/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel reads right to left, its other messages in English.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Translations("ar", []byte(`{"layout.direction": "rtl"}`)).
		Locale("ar")
}

//#endregion panels/languages/3
