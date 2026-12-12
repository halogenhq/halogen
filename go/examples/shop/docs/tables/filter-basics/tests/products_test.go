// Package tests holds the test of the Go edition's page "Filter basics"
// (docs/go/tables/filter-basics.md).
package tests

//#region tables/filter-basics/3
import (
	"strconv"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	"shop/models"
	"shop/tests"
)

func TestTheCatalogFiltersByStatusAndCategory(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	shelf, err := model.Query[models.Category]().OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	audio := models.Category{Name: "Studio audio", Slug: "studio-audio"}
	if err := model.Create(ctx, &audio); err != nil {
		t.Fatal(err)
	}
	aria := models.Product{CategoryID: audio.ID, Name: "Aria monitor", Slug: "aria-monitor", SKU: "ARIA-1", Price: numeric.MustParse("199.00"), Status: models.ProductStatusActive}
	draft := models.Product{CategoryID: audio.ID, Name: "Aria sub", Slug: "aria-sub", SKU: "ARIA-2", Price: numeric.MustParse("299.00"), Status: models.ProductStatusDraft}
	elsewhere := models.Product{CategoryID: shelf.ID, Name: "Aria cable", Slug: "aria-cable", SKU: "ARIA-3", Price: numeric.MustParse("9.00"), Status: models.ProductStatusActive}
	for _, product := range []*models.Product{&aria, &draft, &elsewhere} {
		if err := model.Create(ctx, product); err != nil {
			t.Fatal(err)
		}
	}

	response := client.ActingAs(&staff).
		Get("/admin/products?filter[status]=active&filter[category]=" + strconv.FormatInt(audio.ID, 10))

	halogentest.AssertTableFilterExists(t, response, "status")
	halogentest.AssertCanSeeTableRecords(t, response, aria.Slug)
	halogentest.AssertCanNotSeeTableRecords(t, response, draft.Slug, elsewhere.Slug)
}

//#endregion tables/filter-basics/3
