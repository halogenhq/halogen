// Package admin holds the panel with its own limit on failed logins, of the
// Go edition's page "Configure login" (docs/go/users-and-access/login.md).
package admin

//#region users-and-access/login/1
import (
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// Panel allows ten failed logins per minute across all accounts on one network.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).LoginRateLimit(rate.PerMinute(10))
}

//#endregion users-and-access/login/1
