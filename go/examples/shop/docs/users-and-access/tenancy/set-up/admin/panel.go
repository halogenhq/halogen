// Package admin holds the samples for docs/users-and-access/tenancy.md.
package admin

//#region users-and-access/tenancy/set-up-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves each shop under its slug.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).Renderer(react.New()).Tenant[models.Store]()
}

//#endregion users-and-access/tenancy/set-up-2

//#region users-and-access/tenancy/set-up-3

// PrefixedPanel keeps store addresses under /shops/store.
func PrefixedPanel() *halogen.Panel[models.User] {
	return Panel().TenantSlugAttribute(func(s *models.Store) *string { return &s.Slug }).TenantRoutePrefix("store")
}

//#endregion users-and-access/tenancy/set-up-3
