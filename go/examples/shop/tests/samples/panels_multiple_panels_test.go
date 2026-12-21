package samples

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	linking "shop/docs/panels/index/multiple-panels/admin"
	domain "shop/docs/panels/index/multiple-panels/domain"
	rates "shop/docs/panels/index/multiple-panels/rates"
	"shop/docs/panels/index/multiple-panels/warehouse"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// Shop's orders need them beside the example's resources.
func completeOrders(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return shop.ForProducts(panel).DatabaseNotifications(shop.Notifications).Resources(shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}

func TestTheAdminsLinkToThePackingTable(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = completeOrders(linking.Panel().Resources(shop.Customers()))
		o.Packages = append(o.Packages, completeOrders(warehouse.Panel()))
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	page := browser.Get("/admin").AssertOK()
	if !strings.Contains(page.Body, `"label":"Packing table"`) || !strings.Contains(page.Body, "/warehouse/orders") {
		t.Errorf("the admin panel doesn't link to the packing table:\n%.2000s", page.Body)
	}
	browser.Client.WithoutRedirects().Get("/warehouse").AssertRedirect("http://example.com/warehouse/orders")
	browser.Get("/warehouse/orders").AssertOK()
}

func TestTheDomainAndRatesPanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, domain.Panel())
	halogentest.AssertPanelBoots(t, rates.Panel())
}

func TestTheBootRefusesADomainThatIsntAHost(t *testing.T) {
	err := halogen.NewPanel("warehouse", policies.ViewPanel).Renderer(react.New()).Domain("https://warehouse.example.com").Check()
	const want = `its domain "https://warehouse.example.com" isn't a host, such as write.example.com`
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Fatalf("the boot error %v doesn't say %s", err, want)
	}
	t.Log(err)
}
