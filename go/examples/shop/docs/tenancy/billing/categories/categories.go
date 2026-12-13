// Package admin holds the categories that stay open to a store without a
// subscription, of the Go edition's page "Require a tenant subscription"
// (docs/go/tenancy/billing.md).
package admin

//#region tenancy/billing/3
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

//#endregion tenancy/billing/3
