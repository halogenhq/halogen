package tests

import (
	"net/http"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheWarehouseNeverReadsWhoTookAnOrder(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAPI))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.UserID = &staff.ID })
	warehouse := halogentest.NewAPI(t, client, "admin", "/admin/api", &staff).Scopes(ai.ScopeRead, ai.ScopeWrite)

	read := warehouse.Get("orders", order.Number).AssertOK()
	if _, ok := read.JSON[map[string]any]()["user_id"]; ok {
		t.Error("the warehouse reads who took the order")
	}
	halogentest.AssertProblemStatus(t, warehouse.Request(http.MethodGet, "/orders?sort=user_id", nil), http.StatusUnprocessableEntity)
	edited := warehouse.WithHeader("If-Match", read.Header.Get("ETag"))
	halogentest.AssertProblem(t, edited.Patch("orders", order.Number, map[string]any{"user_id": 1}), http.StatusUnprocessableEntity, "/user_id")
	halogentest.AssertProblemStatus(t, warehouse.Delete("orders", order.Number), http.StatusNotFound)
}

func TestTheMarketplaceFeedReadsItsShapeAndWritesThePriceAlone(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withFeed))
	admin := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) { p.Stock = 3 })
	feed := halogentest.NewAPI(t, client, "integrations", "/integrations/api", &admin).Scopes(ai.ScopeRead, ai.ScopeWrite)

	read := feed.Get("products", product.Slug).AssertOK()
	item := read.JSON[map[string]any]()
	if len(item) != 4 || item["sku"] != product.SKU || item["name"] != product.Name || item["price"] != product.Price.String() || item["in_stock"] != true {
		t.Errorf("the feed reads %v", item)
	}
	priced := feed.WithHeader("If-Match", read.Header.Get("ETag"))
	halogentest.AssertProblemStatus(t, priced.Patch("products", product.Slug, map[string]any{"name": "Free"}), http.StatusUnprocessableEntity)
	priced.Patch("products", product.Slug, map[string]any{"price": "19.99"}).AssertOK()
	stored := client.Find[models.Product](product.ID)
	if stored.Price.String() != "19.99" || stored.Name != product.Name {
		t.Errorf("the feed left the product at %s, named %q", stored.Price, stored.Name)
	}

	// The panel of the API alone has no page.
	client.Client.NewBrowser().Get("/integrations/login").AssertNotFound()
}
