// Package admin holds the panel whose sub-navigation shows above the content
// for docs/panels/navigation.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel draws the clusters' and the records' sub-navigation above the
// content.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/clusters-5
		SubNavigationPosition(schema.SubNavigationPositionTop)
	//#endregion panels/navigation/clusters-5
}
