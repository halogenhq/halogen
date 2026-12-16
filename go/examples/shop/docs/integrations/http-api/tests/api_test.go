// Package tests checks the samples of "Serve an HTTP API".
package tests

//#region integrations/http-api/9
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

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
