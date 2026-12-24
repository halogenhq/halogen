package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// PrefixedPanel serves each store under /shops/store.
func PrefixedPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenancy/set-up-3
		Tenant[models.Store]().
		TenantSlugAttribute(func(s *models.Store) *string { return &s.Slug }).
		TenantRoutePrefix("store")
	//#endregion users-and-access/tenancy/set-up-3
}
