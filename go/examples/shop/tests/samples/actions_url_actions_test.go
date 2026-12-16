package samples

import (
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	urlactions "shop/docs/actions/url-actions/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheLinksOpenWhatEachUserMayReach(t *testing.T) {
	orders := shop.Orders()
	products := urlactions.WithDrafts(shop.Products())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).
			Renderer(react.New()).
			DatabaseNotifications(shop.Notifications).
			Resources(orders, urlactions.Customers(orders), products, shop.Categories().RecordActions(urlactions.AddProduct(products)), shop.OrderItems(), shop.Tags())
		options.Packages = []laravel.Package{react.New(), shop.Notifications, panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	customer, err := model.Query[models.Customer]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	key := strconv.FormatInt(customer.ID, 10)
	list := client.ActingAs(&staff).Get("/admin/customers").AssertOK()
	halogentest.ReadList(t, list).AssertRecordActionHasURL(key, "email", "mailto:"+customer.Email)
	order := halogentest.ReadList(t, list).RecordActionState(key, "new-order")
	if order.URL == nil || !strings.Contains(*order.URL, "/admin/orders/create?fill%5Bcustomer_id%5D="+key+"&fill%5Bshipping_country%5D=") {
		t.Fatalf("the new order opens %v", order.URL)
	}

	categories := client.ActingAs(&admin).Get("/admin/categories").AssertOK()
	halogentest.ReadList(t, categories).AssertRecordActionVisible("1", "add-product")
	halogentest.ReadList(t, client.ActingAs(&staff).Get("/admin/categories").AssertOK()).AssertRecordActionHidden("1", "add-product")

	catalog := client.ActingAs(&admin).Get("/admin/products").AssertOK()
	halogentest.AssertHeaderActionVisible(t, catalog, "drafts")
	catalog.AssertPropMissing("actionBadges").ReloadOnly("actionBadges").AssertProp("actionBadges.drafts.label", "2")
	if url := catalog.Prop[string]("actionStates.drafts.url"); !strings.HasSuffix(url, "/admin/products?filter%5Bstatus%5D=draft") {
		t.Fatalf("the drafts open %s", url)
	}
	halogentest.AssertHeaderActionHidden(t, client.ActingAs(&staff).Get("/admin/products").AssertOK(), "drafts")
	halogentest.CallResourceAction(client.ActingAs(&admin).Client.From("/admin/products"), "/admin/products", "drafts", nil).AssertNotFound()
}
