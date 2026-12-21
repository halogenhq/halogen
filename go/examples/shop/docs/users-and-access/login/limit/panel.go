// Package admin holds the samples for docs/users-and-access/login.md.
package admin

//#region users-and-access/login/1
import (
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// Panel allows ten failed logins a minute from one network.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).LoginRateLimit(rate.PerMinute(10))
}

//#endregion users-and-access/login/1
