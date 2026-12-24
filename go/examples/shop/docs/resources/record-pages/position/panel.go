// Package admin holds the panel of the page "Record Pages"
// (docs/resources/record-pages.md), which puts each record's sub-navigation
// above its content.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel shows a record's pages as tabs above the page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/record-pages/5
		SubNavigationPosition(schema.SubNavigationPositionTop)
	//#endregion resources/record-pages/5
}
