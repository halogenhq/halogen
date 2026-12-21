// Package tests holds the examples for docs/test-and-deploy/test-resources.md.
package tests

//#region test-and-deploy/test-resources/forms-1
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestASKUIsRequiredAndShort(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)

	page := halogentest.ReadFormPage(t, client.ActingAs(&admin).Get("/admin/products/create")).
		AssertFormFieldExists("sku").
		AssertFormFieldExists("category_id").
		AssertFormFieldVisible("featured")
	sku := page.Field("sku")
	if sku["required"] != true || sku["maxLength"] != 32.0 {
		t.Errorf("the SKU is %v", sku)
	}
}

//#endregion test-and-deploy/test-resources/forms-1
