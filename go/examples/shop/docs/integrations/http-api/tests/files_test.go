package tests

import (
	"fmt"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/integrations/http-api/routes"
	"shop/models"
	"shop/tests"
)

func TestAScriptDownloadsTheManualOfAProductThatItsUserMayView(t *testing.T) {
	client := tests.New(t, laraveltest.FakeDisk("local"), laraveltest.OptionFunc(func(t testing.TB, options *laravel.Options) {
		withAPI(t, options)
		options.Routes.API = routes.API
	}))
	if err := client.Disk("local").Put(client.Context(), "manuals/aria.pdf", []byte("%PDF-1.7")); err != nil {
		t.Fatal(err)
	}
	draft := client.Create(factories.Product, func(p *models.Product) {
		p.Status, p.Manual = models.ProductStatusDraft, new("manuals/aria.pdf")
	})
	bare := client.Create(factories.Product, func(p *models.Product) { p.Manual = nil })
	admin, staff := client.Create(factories.User), client.Create(factories.User.State(factories.Staff))
	read := func(user *models.User, grant ai.Grant, product models.Product) *webtest.Response {
		plain := halogentest.CreateAccessToken(t, client, "admin", user, ai.TokenOptions{Grant: grant})
		return client.WithToken(plain).Get(manualOf(product))
	}
	products := ai.NewGrant(ai.ScopeRead).Only("products")

	if body := read(&admin, products, draft).AssertOK().Body.String(); body != "%PDF-1.7" {
		t.Errorf("the admin downloads %q", body)
	}
	read(&staff, products, draft).AssertForbidden()
	read(&admin, ai.NewGrant(ai.ScopeRead).Only("orders"), draft).AssertForbidden()
	read(&admin, products, bare).AssertNotFound()
	client.Get(manualOf(draft)).AssertStatus(http.StatusUnauthorized)
}

func manualOf(product models.Product) string {
	return fmt.Sprintf("/api/products/%d/manual", product.ID)
}
