package admin

//#region users-and-access/profile/password-confirmation-2
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel accepts a confirmation for fifteen minutes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		PasswordConfirmation(15 * time.Minute)
}

//#endregion users-and-access/profile/password-confirmation-2
