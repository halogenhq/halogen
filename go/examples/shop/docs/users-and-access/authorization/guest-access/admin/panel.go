package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel opens the catalog to guests.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/authorization/guest-access-panel
		GuestAccess().
		Resources(Catalog())
	//#endregion users-and-access/authorization/guest-access-panel
}
