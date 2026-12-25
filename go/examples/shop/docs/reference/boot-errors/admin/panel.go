// Package admin is Shop's panel with two mistakes, whose report
// docs/reference/error-messages.go.md quotes.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"

	shop "shop/admin"
	"shop/models"
)

// Panel has a second tags resource, at a slug that isn't kebab case, and a
// link that leads nowhere.
func Panel() *halogen.Panel[models.User] {
	return shop.Panel().
		Resources(shop.Tags().Slug("Labels")).
		NavigationItems(navigation.NewItem("Storefront"))
}
