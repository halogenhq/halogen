package tests

//#region testing/resources/relation-manager
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffAddAProductToAnOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&staff).Client
	items := halogentest.NewRelationManager("/admin/orders/"+order.Number, "items")

	items.Store(browser, map[string]any{
		"product_id": product.ID, "quantity": 2, "unit_price": product.Price,
	}).AssertOK()

	page := items.Page(browser).AssertOK()
	halogentest.ReadRelationManager(t, page, "items").AssertCountTableRecords(1)
	page.AssertProp("relationManager:items.records.data.0.quantity", 2)
}

//#endregion testing/resources/relation-manager
