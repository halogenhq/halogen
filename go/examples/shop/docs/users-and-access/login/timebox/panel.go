// Package admin holds the samples for docs/users/login.md.
package admin

//#region users-and-access/login/2
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel holds every login and reset request for 800 milliseconds.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Timebox(800 * time.Millisecond)
}

//#endregion users-and-access/login/2
