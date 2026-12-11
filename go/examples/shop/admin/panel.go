// Package admin is Shop's admin panel, where its team takes and ships the
// orders, looks after the customers and keeps the catalog.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel at /admin, which the whole team enters, with
// the orders, the customers, the catalog's products, categories and tags,
// and the orders' lines. Its pickers leave out the seconds, since orders are
// placed and shipped to the minute.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		BrandName("Shop").
		Renderer(react.New()).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		Resources(Orders(), Customers(), Products(), Categories(), OrderItems(), Tags())
}
