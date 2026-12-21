// Package admin holds the samples for docs/users-and-access/tenancy.md.
package admin

//#region users-and-access/tenancy/ownership-3
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Categories shares the shelves between every store.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		WithoutTenantScope() // [!code ++]
}

//#endregion users-and-access/tenancy/ownership-3
