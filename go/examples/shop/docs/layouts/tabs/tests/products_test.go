// Package tests holds the test of the Go edition's page "Tabs"
// (docs/go/layouts/tabs.md).
package tests

//#region layouts/tabs/10
import (
	"testing"

	"shop/database/factories"
	"shop/tests"
)

func TestAProductNeedsAName(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	product := client.Create(factories.Product)

	client.ActingAs(&admin).
		PatchJSON("/admin/products/"+product.Slug, map[string]any{"name": ""}).
		AssertUnprocessable().
		AssertInvalid("name")
}

//#endregion layouts/tabs/10
