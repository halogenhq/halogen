// Package admin holds the panel in Spanish of the Go edition's page
// "Translate a panel" (docs/go/panels/languages.md).
package admin

//#region panels/languages/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// spanish is the team's Spanish messages of Halogen's catalog, in the order
// that they meet them.
var spanish = []byte(`{
	"resources.created": "Creado.",
	"auth.throttled.one": "Reinténtalo en :count segundo.",
	"auth.throttled.other": "Reinténtalo en :count segundos."
}`)

// Panel shows the panel in Spanish.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Translations("es", spanish).
		Locale("es")
}

//#endregion panels/languages/1
