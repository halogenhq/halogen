// Package admin holds the panel that names Shop's columns in Spanish, of the
// Go edition's page "Translate a panel" (docs/go/panels/languages.md).
package admin

//#region panels/languages/12
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// columns is what the team calls the products' columns in Spanish, which
// their fields, columns, filters and validation messages read.
var columns = []byte(`{
	"validation.attributes.name": "nombre",
	"validation.attributes.price": "precio",
	"validation.attributes.stock": "existencias"
}`)

// Panel shows the panel in Spanish, the products' columns named in it.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Translations("es", columns).
		Locale("es")
}

//#endregion panels/languages/12
