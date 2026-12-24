// Package admin holds the samples for docs/users/login.md.
package admin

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
		//#region users-and-access/login/2
		Timebox(800 * time.Millisecond)
	//#endregion users-and-access/login/2
}
