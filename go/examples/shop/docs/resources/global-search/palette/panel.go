// Package admin holds the panel whose palette waits 300 milliseconds, of the
// page "Global Search" (docs/resources/global-search.md).
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel searches 300 milliseconds after the last keystroke, and opens the
// palette with mod+k or mod+/.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/global-search/11
		GlobalSearchDebounce(300*time.Millisecond).
		GlobalSearchKeyBindings("mod+k", "mod+/")
	//#endregion resources/global-search/11
}

// PanelWithoutSearch leaves the records out of the palette.
func PanelWithoutSearch() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/global-search/off
		WithoutGlobalSearch()
	//#endregion resources/global-search/off
}
