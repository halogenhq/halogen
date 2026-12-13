package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel shows Shop's labels in English and Spanish.
func Panel() *halogen.Panel[models.User] {
	//#region panels/languages/11
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Translations("es", []byte(`{"resources.created": "Creado."}`)).
		Locales("en", "es").
		Catalog(Text)
	//#endregion panels/languages/11
}
