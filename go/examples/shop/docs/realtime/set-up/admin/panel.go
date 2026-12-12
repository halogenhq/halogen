// Package admin holds the broadcasting panel and the shipping notice of the
// Go edition's page "Set up broadcasting" (docs/go/realtime/set-up.md),
// whose panel the pages "Realtime and collaboration"
// (docs/go/realtime/index.md) and "Run realtime in production"
// (docs/go/deployment/realtime.md) show too.
package admin

//#region realtime/index/1
//#region realtime/set-up/1
//#region deployment/realtime/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose open pages follow the team's
// writes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Broadcasting()
}

//#endregion deployment/realtime/1
//#endregion realtime/set-up/1
//#endregion realtime/index/1
