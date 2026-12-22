// Package admin holds the panel's options for docs/panels/command-palette.md, one in
// each function.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// WithoutSearch is the panel of the without-search sample.
func WithoutSearch() *halogen.Panel[models.User] {
	//#region panels/command-palette/without-search
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		WithoutGlobalSearch()
	//#endregion panels/command-palette/without-search
}
