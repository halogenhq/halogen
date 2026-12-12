// Package admin holds the count of a product's order lines on its edit page
// of the Go edition's page "Insert content with render hooks"
// (docs/go/extending/render-hooks.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ProductSalesProps is what the count of a product's order lines receives.
type ProductSalesProps struct {
	OrderLines int `json:"orderLines"`
}

// ProductSales returns the render hook in which the ProductSales component
// of the asset module renders.
func ProductSales(hook schema.RenderHook) *halogen.RenderHook[models.User] {
	return halogen.NewRenderHook[models.User](hook, "ProductSales")
}
