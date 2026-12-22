// Package tests holds the examples for docs/testing/actions-and-accounts.md.
package tests

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	modals "shop/docs/actions/modals/admin"
	queued "shop/docs/actions/queued-actions/admin"
	"shop/policies"
)

// withProductActions serves the products of "Modals" and "Queued Actions" in
// place of Shop's, whose own actions ask for no input and never wait for the
// queue.
func withProductActions(_ testing.TB, options *laravel.Options) {
	products := shop.Products().
		RecordActions(action.NewRecordAction(modals.Restock{})).
		ToolbarActions(action.NewBulkAction(queued.ArchiveSelected{}))
	options.Packages[len(options.Packages)-1] = shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(products, shop.Categories(), shop.Tags())
}
