// Package samples runs the samples of the Go implementation's pages whose tests no
// page shows, one file for each page, on Shop's seed. On PostgreSQL and MySQL
// its tests share one test database, migrated once, so a sample that migrates
// tables of its own runs in a package beside its page.
package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// ownActions keeps a sample's orders, which run the sample's actions in place of Shop's, to the reads that every
// resource opens to AI: Shop's access opens its own actions.
func ownActions(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Order, models.User] {
	return orders.AI(func(*models.Order) *ai.Access { return ai.NewReadAccess() })
}

func client(t *testing.T, panel *halogen.Panel[models.User]) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	}))
}

func serve(t *testing.T, resources ...halogen.PanelResource[models.User]) *laraveltest.Client {
	t.Helper()

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).Resources(resources...)
		options.Packages = []laravel.Package{panel}
	}))
}
