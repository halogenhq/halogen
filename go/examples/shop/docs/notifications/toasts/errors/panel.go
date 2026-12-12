// Package admin holds the panel that words its toast of a body over the
// request limit, of the Go edition's page "Show a toast"
// (docs/go/notifications/toasts.md).
package admin

//#region notifications/toasts/4
import (
	"net/http"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose toast of a request too large to
// save tells the team the photos' limit.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		ErrorNotification(http.StatusRequestEntityTooLarge, "Too large to save", "Attach product photos under 5 MB.")
}

//#endregion notifications/toasts/4
