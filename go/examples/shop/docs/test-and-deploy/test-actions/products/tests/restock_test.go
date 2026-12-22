package tests

//#region testing/actions-and-accounts/modal
import (
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestADeliveryAddsToTheStock(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withProductActions))
	admin := client.Create(factories.User)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&admin).Client.WithoutRedirects().From("/admin/products")
	record := "/admin/products/" + product.Slug

	modal := halogentest.ActionModal(t, browser, "/admin/products", "restock", product.Slug)
	if _, filled := modal.Fill["quantity"]; filled {
		t.Errorf("the modal starts with %s units", modal.Fill["quantity"])
	}

	halogentest.CallAction(browser, record, "restock", map[string]any{"quantity": 0}).
		AssertInvalid("quantity")
	halogentest.CallAction(browser, record, "restock", map[string]any{"quantity": 12}).
		AssertRedirect("/admin/products")
	if stock := client.Find[models.Product](product.ID).Stock; stock != product.Stock+12 {
		t.Errorf("the product has %d units", stock)
	}
}

//#endregion testing/actions-and-accounts/modal
