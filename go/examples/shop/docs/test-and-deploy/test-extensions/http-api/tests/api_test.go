// Package tests holds the examples for docs/test-and-deploy/test-extensions.md.
package tests

//#region test-and-deploy/test-extensions/http-api-1
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAScriptCorrectsTheNotesOfTheOrderItRead(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAPI))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87263" })
	api := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Scopes(ai.ScopeRead, ai.ScopeWrite)

	etag := api.Get("orders", "87263").AssertOK().Header.Get("ETag")
	api.WithHeader("If-Match", etag).
		Patch("orders", "87263", map[string]any{"notes": "Leave at the door"}).
		AssertOK()
	if notes := client.Find[models.Order](order.ID).Notes; notes == nil || *notes != "Leave at the door" {
		t.Errorf("the order's notes are %v", notes)
	}
}

//#endregion test-and-deploy/test-extensions/http-api-1
