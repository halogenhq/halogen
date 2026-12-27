// Package admin holds the samples for docs/users/login.md.
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel logs out a user who did nothing for fifteen minutes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/login/idle-timeout
		IdleTimeout(15 * time.Minute)
	//#endregion users-and-access/login/idle-timeout
}
