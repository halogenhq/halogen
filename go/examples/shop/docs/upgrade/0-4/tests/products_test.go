// Package tests holds the test of "Upgrade to 0.4 from 0.3" (docs/go/upgrade/0-4.md).
package tests

//#region upgrade/0-4/list-test
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffFindTheHeadphones(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	aria := client.Create(factories.Product, func(p *models.Product) { p.Name = "Aria headphones" })
	cable := client.Create(factories.Product, func(p *models.Product) { p.Name = "Studio cable" })

	page := client.ActingAs(&staff).Get("/admin/products?search=aria").AssertOK()
	halogentest.ReadList(t, page).
		AssertCanSeeTableRecords(aria.Slug).
		AssertCanNotSeeTableRecords(cable.Slug)
}

//#endregion upgrade/0-4/list-test
