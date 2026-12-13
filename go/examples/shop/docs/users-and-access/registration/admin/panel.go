package admin

//#region users-and-access/registration/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets colleagues sign up, then verify their address.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Registration(RegisterPage()).
		EmailVerification()
}

//#endregion users-and-access/registration/3
