package admin

//#region production/deployment/domain
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// PanelOnItsDomain answers admin.shop.example.com alone.
func PanelOnItsDomain() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Domain("admin.shop.example.com").
		Path("/")
}

//#endregion production/deployment/domain
