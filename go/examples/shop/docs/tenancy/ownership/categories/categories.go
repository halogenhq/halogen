// Package admin holds the categories that every store shares, of the Go
// edition's page "Assign tenant ownership to records"
// (docs/go/tenancy/ownership.md).
package admin

//#region tenancy/ownership/3
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Categories shares the shelves between every store.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		WithoutTenantScope() // [!code ++]
}

//#endregion tenancy/ownership/3
