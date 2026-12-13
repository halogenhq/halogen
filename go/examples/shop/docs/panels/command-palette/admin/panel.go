// Package admin holds the panel whose palette opens with Cmd+K or a slash,
// of the Go edition's page "Configure the command palette"
// (docs/go/panels/command-palette.md).
package admin

//#region panels/command-palette/1
import (
	"time"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// Panel opens the palette with mod+k or a bare slash, and searches 300
// milliseconds after the last keystroke.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		GlobalSearchKeyBindings("mod+k", "/").
		GlobalSearchDebounce(300 * time.Millisecond)
}

//#endregion panels/command-palette/1
