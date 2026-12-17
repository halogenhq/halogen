package samples

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	modals "shop/docs/actions/modals/admin"
	footer "shop/docs/actions/modals/footer"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheModalsValidateFillAndStepThroughTheirInput(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		orders := ownActions(admin.Orders().RecordActions(action.NewRecordAction(modals.ChangeCustomer{})))
		customers := admin.Customers().RecordActions(action.NewRecordAction(modals.TakePhoneOrder{Orders: orders}))
		products := admin.Products().RecordActions(action.NewRecordAction(modals.Restock{}), action.NewRecordAction(modals.AddPhotos{}))
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(orders, customers, admin.OrderItems(), products, admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	manager := client.Create(factories.User)
	browser := client.ActingAs(&manager).Client.WithoutRedirects()

	product := client.Create(factories.Product)
	restock := browser.From("/admin/products")
	halogentest.CallAction(restock, "/admin/products/"+product.Slug, "restock", map[string]any{"quantity": 0}).AssertInvalid("quantity")
	halogentest.CallAction(restock, "/admin/products/"+product.Slug, "restock", map[string]any{"quantity": 12}).AssertFound()
	if stock := client.Find[models.Product](product.ID).Stock; stock != 12 {
		t.Fatalf("the restock left %d units", stock)
	}

	order := client.Create(factories.Order)
	modal := halogentest.ActionModal(t, browser, "/admin/orders", "change-customer", order.Number)
	if modal.Heading == nil || *modal.Heading != "Move order #"+order.Number || string(modal.Fill["customer_id"]) != strconv.FormatInt(order.CustomerID, 10) {
		t.Fatalf("the modal opens with %+v", modal)
	}
	other := client.Create(factories.Customer)
	halogentest.CallAction(browser.From("/admin/orders"), "/admin/orders/"+order.Number, "change-customer", map[string]any{"customer_id": other.ID}).AssertFound()
	if moved := client.Find[models.Order](order.ID); moved.CustomerID != other.ID {
		t.Fatalf("the order belongs to customer %d", moved.CustomerID)
	}

	caller := "/admin/customers/" + strconv.FormatInt(other.ID, 10)
	halogentest.CallAction(browser.From("/admin/customers"), caller, "take-phone-order", map[string]any{"number": "PH-1001", "total": "42.50"}).
		AssertInvalid("shipping_country", "placed_at")
	halogentest.CallAction(browser.From("/admin/customers"), caller, "take-phone-order", map[string]any{
		"number":           "PH-1001",
		"total":            "42.50",
		"shipping_country": "France",
		"placed_at":        "2026-12-15T10:30:00Z",
	}).AssertRedirect("/admin/orders/PH-1001/edit")
}

func TestRestockOffersToActivateTheProductWithTheSameUnits(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		products := admin.Products().RecordActions(footer.RestockOrActivate())
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
			Resources(admin.Orders(), admin.Customers(), admin.OrderItems(), products, admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	manager := client.Create(factories.User)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&manager).Client.WithoutRedirects()

	halogentest.FooterActionModal(t, browser, "/admin/products", "restock", "restock-and-activate", product.Slug, map[string]any{"quantity": 0}).
		AssertInvalid("quantity")
	halogentest.FooterActionModal(t, browser, "/admin/products", "restock", "restock-and-activate", product.Slug, map[string]any{"quantity": 6}).
		AssertOK().AssertJSONPath("fill.quantity", 6)
	halogentest.CallFooterAction(browser.From("/admin/products"), "/admin/products/"+product.Slug, "restock", "restock-and-activate", map[string]any{"quantity": 6}).
		AssertFound()
	if saved := client.Find[models.Product](product.ID); saved.Stock != 6 || saved.Status != models.ProductStatusActive {
		t.Fatalf("the product has %d units and is %s", saved.Stock, saved.Status)
	}
}
