// Package admin is Shop's admin panel, where its team keeps the customers
// and the catalog.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel at /admin, which the whole team enters, with
// the customers and the catalog's products, categories and tags.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		BrandName("Shop").
		Renderer(react.New()).
		Resources(Customers(), Products(), Categories(), Tags())
}
