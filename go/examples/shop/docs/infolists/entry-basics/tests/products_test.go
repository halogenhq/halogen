// Package tests holds the test of the Go edition's page "Entry basics"
// (docs/go/infolists/entry-basics.md).
package tests

//#region infolists/entry-basics/22
import (
	"testing"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOnlyAnAdminReceivesAProductsCost(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product := client.Create(factories.Product, func(p *models.Product) {
		p.Name = "Aria Wireless Headphones"
		p.Cost = new(numeric.MustParse("118.75"))
	})

	halogentest.ReadInfolist(t, client.ActingAs(&admin).Get("/admin/products/"+product.Slug)).
		AssertInfolistEntryState("name", "Aria Wireless Headphones").
		AssertInfolistEntryState("cost", "118.75")

	halogentest.ReadInfolist(t, client.ActingAs(&staff).Get("/admin/products/"+product.Slug)).
		AssertInfolistEntryExists("price").
		AssertInfolistEntryHidden("cost")
}

//#endregion infolists/entry-basics/22
