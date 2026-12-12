// Package admin holds the panel with its own toast for a body over the
// server's limit of the Go edition's page "Customize failed-request
// feedback" (docs/go/panels/errors.md).
package admin

//#region panels/errors/1
import (
	"net/http"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose toast for a save too large for the
// server tells the team how large a product photo may be.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		ErrorNotification(
			http.StatusRequestEntityTooLarge,
			"Too large to save",
			"Each product photo must be under 8 MB. Resize it and try again.",
		)
}

//#endregion panels/errors/1
