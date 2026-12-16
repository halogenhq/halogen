// Package tests holds the test of the Go edition's page "TextEntry"
// (docs/go/infolists/text-entry.md).
package tests

//#region infolists/text-entry/38
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAProductShowsItsName(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) {
		p.Name = "Aria Wireless Headphones"
	})

	halogentest.ReadInfolist(t, client.ActingAs(&admin).Get("/admin/products/"+product.Slug).AssertOK()).
		AssertInfolistEntryState("name", "Aria Wireless Headphones")
}

//#endregion infolists/text-entry/38
