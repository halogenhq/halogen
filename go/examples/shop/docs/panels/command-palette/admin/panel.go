// Package admin holds the panel whose palette opens with Cmd+K or a slash for
// docs/panels/command-palette.md.
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel opens the palette with mod+k or a bare slash, and searches 300
// milliseconds after the last keystroke.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/command-palette/1
		Resources(Orders()).
		GlobalSearchKeyBindings("mod+k", "/").
		GlobalSearchDebounce(300 * time.Millisecond)
	//#endregion panels/command-palette/1
}
