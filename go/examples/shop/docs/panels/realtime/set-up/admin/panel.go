// Package admin holds the broadcasting panel and the shipping notice for
// docs/panels/realtime.md.
package admin

//#region panels/realtime/1
//#region panels/realtime/set-up-1
//#region panels/realtime/realtime-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose open pages follow the team's
// writes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Broadcasting()
}

//#endregion panels/realtime/realtime-1
//#endregion panels/realtime/set-up-1
//#endregion panels/realtime/1
