// Package samples runs the samples of the Go edition's pages whose tests no
// page shows, one file for each page, on Shop's seed. On PostgreSQL and MySQL
// its tests share one test database, migrated once, so a sample that migrates
// tables of its own runs in a package beside its page.
package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
	"shop/tests"
)

// client returns a client of Shop whose panel is panel.
func client(t *testing.T, panel *halogen.Panel[models.User]) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	}))
}

// serve returns a client of Shop whose panel holds resources alone.
func serve(t *testing.T, resources ...halogen.PanelResource[models.User]) *laraveltest.Client {
	t.Helper()

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(resources...)
		options.Packages = []laravel.Package{react.New(), panel}
	}))
}
