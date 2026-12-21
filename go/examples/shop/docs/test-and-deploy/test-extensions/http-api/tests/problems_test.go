package tests

import (
	"net/http"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAScriptWritesOverTheVersionThatItReadAlone(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAPI))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87263" })
	api := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Scopes(ai.ScopeRead, ai.ScopeWrite)
	etag := api.Get("orders", "87263").AssertOK().Header.Get("ETag")

	//#region test-and-deploy/test-extensions/http-api-2
	halogentest.AssertPreconditionRequired(t,
		api.Patch("orders", "87263", map[string]any{"notes": "Leave at the door"}))

	read := api.WithHeader("If-Match", etag)
	halogentest.AssertProblem(t,
		read.Patch("orders", "87263", map[string]any{"shipping_country": ""}),
		http.StatusUnprocessableEntity, "/shipping_country")

	read.Patch("orders", "87263", map[string]any{"notes": "Leave at the door"}).AssertOK()
	halogentest.AssertPreconditionFailed(t,
		read.Patch("orders", "87263", map[string]any{"notes": "Call first"}))
	//#endregion test-and-deploy/test-extensions/http-api-2

	if notes := client.Find[models.Order](order.ID).Notes; notes == nil || *notes != "Leave at the door" {
		t.Errorf("the order's notes are %v", notes)
	}
}

func TestTheWarehouseShipsTheProcessingOrdersButOne(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAPI))
	staff := client.Create(factories.User.State(factories.Staff))
	processing := map[string]models.Order{}
	for _, number := range []string{"87270", "87271"} {
		processing[number] = client.Create(factories.Order, func(o *models.Order) { o.Number, o.Status = number, models.OrderStatusProcessing })
	}
	api := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Scopes(ai.ScopeRead, ai.ScopeActions)

	//#region test-and-deploy/test-extensions/http-api-3
	response := api.Action[admin.MarkSelectedAsShipped](map[string]any{
		"selection": map[string]any{"all": true, "read": "processing", "search": "8727", "except": []string{"87270"}},
	}).AssertOK()
	shipped := response.JSON[struct {
		Records []struct {
			Key     string `json:"key"`
			Outcome string `json:"outcome"`
		} `json:"records"`
	}]().Records
	if len(shipped) != 1 || shipped[0].Key != "87271" || shipped[0].Outcome != "succeeded" {
		t.Errorf("the run ships %+v", shipped)
	}
	//#endregion test-and-deploy/test-extensions/http-api-3

	// The order left out stays, and a token without the actions scope runs nothing.
	if status := client.Find[models.Order](processing["87270"].ID).Status; status != models.OrderStatusProcessing {
		t.Errorf("the order left out is %s", status)
	}
	unscoped := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Action[admin.MarkSelectedAsShipped](map[string]any{
		"selection": map[string]any{"keys": []string{"87270"}},
	})
	halogentest.AssertProblemStatus(t, unscoped, http.StatusForbidden)
}
