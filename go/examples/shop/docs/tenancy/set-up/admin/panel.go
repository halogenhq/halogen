// Package admin configures the stores in Set up a tenant-aware panel.
package admin

//#region tenancy/set-up/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves each shop under its slug.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel()).Renderer(react.New()).Tenant[models.Store]()
}

//#endregion tenancy/set-up/2

//#region tenancy/set-up/3

// PrefixedPanel keeps store addresses under /shops/store.
func PrefixedPanel() *halogen.Panel[models.User] {
	return Panel().TenantSlugAttribute(func(s *models.Store) *string { return &s.Slug }).TenantRoutePrefix("store")
}

//#endregion tenancy/set-up/3
