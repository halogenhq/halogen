package samples

import (
	"fmt"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	replacing "shop/docs/resources/lifecycle-hooks/replacing-writes/admin"
	erasing "shop/docs/resources/lifecycle-hooks/replacing-writes/erase"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestAReplacedWriteNumbersAnOrderAndErasesACustomer(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(replacing.Orders(), replacing.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	manager := client.Create(factories.User)
	browser := client.ActingAs(&manager).Client.WithoutRedirects()
	customer := client.Create(factories.Customer)

	last, err := model.Query[models.Order]().OrderByDesc("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	previous, err := strconv.Atoi(last.Number)
	if err != nil {
		t.Fatalf("the last order's number is %q", last.Number)
	}
	next := strconv.Itoa(previous + 1)
	halogentest.ResourceAt("/admin/orders").Store(t, browser.From("/admin/orders/create"), map[string]any{
		"customer_id":      customer.ID,
		"total":            "42.50",
		"shipping_country": "France",
		"placed_at":        "2026-12-15T10:30:00Z",
	}).AssertRedirect("/admin/orders/" + next + "/edit")

	record := "/admin/customers/" + strconv.FormatInt(customer.ID, 10)
	halogentest.CallAction(browser.From("/admin/customers"), record, "delete", nil).AssertRedirect("/admin/customers")
	erased := client.Find[models.Customer](customer.ID)
	if erased.Name != "Erased customer" || erased.Email != fmt.Sprintf("erased-%d@shop.invalid", customer.ID) || erased.Phone != nil {
		t.Errorf("the customer is left as %q, %q, %v", erased.Name, erased.Email, erased.Phone)
	}
}

func TestTheRowMenusDeleteErasesACustomer(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(admin.Orders(), erasing.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	manager := client.Create(factories.User)
	customer := client.Create(factories.Customer)

	record := "/admin/customers/" + strconv.FormatInt(customer.ID, 10)
	halogentest.CallAction(client.ActingAs(&manager).Client.WithoutRedirects().From("/admin/customers"), record, "delete", nil).
		AssertRedirect("/admin/customers")
	if erased := client.Find[models.Customer](customer.ID); erased.Name != "Erased customer" {
		t.Errorf("the customer is %q", erased.Name)
	}
}
