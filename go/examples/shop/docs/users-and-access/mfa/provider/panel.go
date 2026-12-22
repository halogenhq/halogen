package admin

//#region users-and-access/mfa/panel-provider
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel asks the staff for the code on their key fob.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Profile(admin.ProfilePage()).
		MultiFactorAuthenticationProvider(KeyFobs{})
}

//#endregion users-and-access/mfa/panel-provider
