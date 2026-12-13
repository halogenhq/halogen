// Package panels runs the panels of the Go edition's page "Run several
// panels".
package panels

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
	linking "shop/docs/panels/multiple-panels/admin"
	domain "shop/docs/panels/multiple-panels/domain"
	rates "shop/docs/panels/multiple-panels/rates"
	"shop/docs/panels/multiple-panels/warehouse"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// complete adds what Shop's orders need beside the example's resources.
func complete(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.DatabaseNotifications(shop.Notifications).Resources(shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}

func TestTheAdminsLinkToThePackingTable(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = complete(linking.Panel().Resources(shop.Customers()))
		o.Packages = append(o.Packages, complete(warehouse.Panel()))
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

func TestTheOtherPanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, domain.Panel())
	halogentest.AssertPanelBoots(t, rates.Panel())
}

func TestTheBootRefusesADomainThatIsntAHost(t *testing.T) {
	err := halogen.NewPanel("warehouse", policies.ViewPanel()).Renderer(react.New()).Domain("https://warehouse.example.com").Check()
	const want = `its domain "https://warehouse.example.com" isn't a host, such as write.example.com`
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Fatalf("the boot error %v doesn't say %s", err, want)
	}
	t.Log(err)
}
