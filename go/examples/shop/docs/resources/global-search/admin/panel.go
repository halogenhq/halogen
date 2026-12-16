package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/resources/global-search/search"
	"shop/models"
	"shop/policies"
)

//#region resources/global-search/10

// Panel searches the team's handbook beside the records.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		GlobalSearchProviders(search.Handbook{})
}

//#endregion resources/global-search/10
