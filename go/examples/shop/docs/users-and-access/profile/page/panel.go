package admin

//#region users-and-access/profile/profile
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel links the profile from the user menu.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Profile(ProfilePage())
}

//#endregion users-and-access/profile/profile
