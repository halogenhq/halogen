// Package admin holds the panel on New York time of the Go edition's page
// "Configure time zones and formatting" (docs/go/panels/time-zones.md).
package admin

//#region panels/time-zones/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which shows and reads dates on New York
// time.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Timezone("America/New_York")
}

//#endregion panels/time-zones/1
