// Package admin holds the samples for docs/users/login.md.
package admin

import (
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel allows ten failed logins a minute from one network.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/login/1
		LoginRateLimit(rate.PerMinute(10))
	//#endregion users-and-access/login/1
}
