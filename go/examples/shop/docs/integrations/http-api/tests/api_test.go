// Package tests checks the samples of "HTTP API".
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	httpapi "shop/docs/integrations/http-api/admin"
	"shop/tests"
)

//#region integrations/http-api/9

// Omit withAPI if the application's own panel serves the API.
func withAPI(_ testing.TB, options *laravel.Options) {
	options.Packages[len(options.Packages)-1] = admin.ForProducts(httpapi.Panel())
}

func TestTheWarehouseReadsAnOrder(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAPI))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)

	halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).
		Scopes(ai.ScopeRead).
		Get("orders", order.Number).
		AssertOK()
}

//#endregion integrations/http-api/9
