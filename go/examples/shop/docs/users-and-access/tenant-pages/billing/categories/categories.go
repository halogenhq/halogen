// Package admin holds the samples for docs/users/tenant-domains-and-billing.md.
package admin

//#region users-and-access/tenant-pages/billing-3
import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// Categories shares the shelves between every store, and stays open to a
// store that hasn't subscribed.
func Categories() *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		WithoutTenantScope().
		WithoutTenantSubscription() // [!code ++]
}

//#endregion users-and-access/tenant-pages/billing-3
