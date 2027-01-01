// Package admin holds the samples for docs/users/login.md.
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel ends each login after eight hours.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/login/login-lifetime
		LoginLifetime(8 * time.Hour)
	//#endregion users-and-access/login/login-lifetime
}
