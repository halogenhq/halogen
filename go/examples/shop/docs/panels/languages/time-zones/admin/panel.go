// Package admin holds the panel on New York time for docs/panels/languages.md.
package admin

//#region panels/languages/time-zones-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which shows and reads dates on New York
// time.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Timezone("America/New_York")
}

//#endregion panels/languages/time-zones-1
