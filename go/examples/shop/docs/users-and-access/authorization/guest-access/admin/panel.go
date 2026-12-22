package admin

//#region users-and-access/authorization/guest-access-panel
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
		GuestAccess().
		Resources(Catalog())
}

//#endregion users-and-access/authorization/guest-access-panel
