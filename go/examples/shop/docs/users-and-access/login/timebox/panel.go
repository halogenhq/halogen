// Package admin holds the panel whose logins take 800 milliseconds, of the
// Go edition's page "Configure login" (docs/go/users-and-access/login.md).
package admin

//#region users-and-access/login/2
import (
	"time"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// Panel holds every login and reset request for 800 milliseconds.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Timebox(800 * time.Millisecond)
}

//#endregion users-and-access/login/2
