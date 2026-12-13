// Package admin holds the panel whose sub-navigation shows above the
// content, of the Go edition's page "Group resources in a cluster"
// (docs/go/panels/clusters.md).
package admin

//#region panels/clusters/5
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
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		SubNavigationPosition(schema.SubNavigationPositionTop)
}

//#endregion panels/clusters/5
