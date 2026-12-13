// Package tests holds the tests of the Go edition's page "SelectFilter"
// (docs/go/tables/select-filter.md).
package tests

//#region tables/select-filter/10
import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheCatalogListsOneShelfsDrafts(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	audio := client.Create(factories.Category)
	draft := client.Create(factories.Product, func(p *models.Product) {
		p.CategoryID, p.Status = audio.ID, models.ProductStatusDraft
	})
	active := client.Create(factories.Product, func(p *models.Product) {
		p.CategoryID, p.Status = audio.ID, models.ProductStatusActive
	})

	list := client.ActingAs(&staff).
		Get("/admin/products?filter[status]=draft&filter[category]=" + strconv.FormatInt(audio.ID, 10)).
		AssertOK()
	halogentest.AssertCountTableRecords(t, list, 1)
	halogentest.AssertCanSeeTableRecords(t, list, draft.Slug)
	halogentest.AssertCanNotSeeTableRecords(t, list, active.Slug)
}

//#endregion tables/select-filter/10
