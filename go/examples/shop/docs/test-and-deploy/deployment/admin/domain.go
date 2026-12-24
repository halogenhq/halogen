package admin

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
		//#region production/deployment/domain
		Domain("admin.shop.example.com").
		Path("/")
	//#endregion production/deployment/domain
}
