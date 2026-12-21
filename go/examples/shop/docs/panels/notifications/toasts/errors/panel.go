// Package admin holds the panel that words its toast of a body over the request
// limit for docs/panels/notifications.md.
package admin

//#region panels/notifications/toasts-4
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
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		ErrorNotification(http.StatusRequestEntityTooLarge, "Too large to save", "Attach product photos under 5 MB.")
}

//#endregion panels/notifications/toasts-4
